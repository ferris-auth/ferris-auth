from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import Mock, patch

import watch_config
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
