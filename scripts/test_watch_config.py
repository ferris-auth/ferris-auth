from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import Mock, patch

import watch_config
from depwatch.collect import Watch
from depwatch.versions import marker


class WatchConfig(TestCase):
    def test_checked_workflows_include_publisher_not_msrv(self):
        watch = Mock()
        with patch.object(watch_config, 'github') as lookup:
            watch_config.collect(watch)
        watch.note.assert_not_called()
        observed = {call.args[1] for call in lookup.call_args_list}
        self.assertEqual(observed, set(watch_config.ACTIONS) | {'rust-lang/rust'})
        rust = [call.args for call in lookup.call_args_list if call.args[1] == 'rust-lang/rust']
        self.assertEqual(len(rust), 1)
        publisher = Path('.github/workflows/release.yml').read_text()
        self.assertIn(f"RUSTUP_TOOLCHAIN: '{rust[0][2]}'", publisher)
        self.assertEqual(rust[0][3:], ('.github/workflows/release.yml', 'rust-publisher'))

    def test_publisher_alert_does_not_reuse_misleading_msrv_marker(self):
        latest = "1.101.0"
        self.assertNotEqual(marker("tool:rust", latest),
                            marker("tool:rust-publisher", latest))

    def test_unknown_and_changed_action_pins_fail_closed(self):
        with TemporaryDirectory() as temp:
            path = Path(temp, 'workflow.yml')
            path.write_text('    uses: ./.github/workflows/local.yml\n'
                            '    - uses: actions/checkout@unapproved\n'
                            '    - uses: Unknown/unapproved@pin\n')
            watch = Mock()
            with patch.object(watch_config, 'github') as lookup:
                watch_config.workflow_actions(watch, path)
        lookup.assert_not_called()
        self.assertEqual(watch.note.call_count, 2)

    def test_action_scan_handles_spaces_and_ignores_other_keys(self):
        with TemporaryDirectory() as temp:
            path = Path(temp, 'workflow.yml')
            sha, tag = watch_config.ACTIONS['actions/checkout']
            path.write_text(' ' * 20_000 + '- ' + ' ' * 20_000 + 'name: no lookup\n'
                            f' \t- \tuses: \tactions/checkout@{sha} # commit\n'
                            f'  not-uses: actions/checkout@{sha}\n')
            watch = Mock()
            with patch.object(watch_config, 'github') as lookup:
                watch_config.workflow_actions(watch, path)
        watch.note.assert_not_called()
        lookup.assert_called_once_with(watch, 'actions/checkout', tag, str(path))

    def test_cargo_scan_uses_workspace_lock_and_skips_local_dependencies(self):
        watch = Watch()
        with TemporaryDirectory() as temp:
            root = Path(temp)
            workspace = root / "Cargo.toml"
            workspace.write_text('[workspace.dependencies]\ntool = { package = "public-tool", version = "1" }\n')
            member = root / "member"
            member.mkdir()
            manifest = member / "Cargo.toml"
            manifest.write_text(
                '[package]\nname = "fixture"\n[dependencies]\ntool.workspace = true\n'
                'local-tool = { path = "../local" }\n')
            (root / "Cargo.lock").write_text(
                '[[package]]\nname = "public-tool"\nversion = "1.2.3"\n'
                'source = "registry+https://github.com/rust-lang/crates.io-index"\n')
            url = "https://crates.io/crates/public-tool"
            with patch("depwatch.collect.feeds.cargo", return_value=(["1.3.0"], url)) as fetch:
                watch.cargo(manifest, workspace=workspace)
            fetch.assert_called_once_with("public-tool")
        update = marker("cargo:public-tool", "1.3.0")
        self.assertEqual(watch.items, {update: ("cargo:public-tool", {"1.2.3"}, "1.3.0", url)})
        self.assertEqual(watch.skips, {"non-public, unsupported or unapproved dependency"})
        self.assertFalse(watch.notes)
