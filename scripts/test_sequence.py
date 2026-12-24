from unittest import TestCase
from unittest.mock import patch
import release_policy as policy
import release_sequence as seq


class Transition(TestCase):
    def select(self, base):
        self.enterContext(patch.object(seq, 'BASE', base))
        self.enterContext(patch.object(seq, 'PREFIX', f'v{base}-rust.'))
        self.enterContext(patch.object(policy, 'BASE', base))

    def test_next_series(self):
        tags = dict(policy.ANCHORS)
        for base in ['1.7.32', '1.7.33', '1.10.0', '2.0.0']:
            self.select(base)
            for n in range(8 if base == '1.7.32' else 1, 12):
                sha = f'{base}:{n}'
                expected = f'v{base}-rust.{n}'
                self.assertEqual(seq.plan(tags, sha), expected)
                policy.allowed(expected[1:])
                tags[expected] = sha
                seq.validate(tags)
                self.assertEqual(seq.plan(tags, sha), expected)
            for old in ('1.7.31-rust.2', '1.7.31-rust.3'):
                with self.assertRaises(ValueError):
                    policy.allowed(old)

    def test_fail_closed(self):
        self.select('1.7.32')
        for tag in ['v1.7.32-rust.9', 'v1.7.32-rust.01', 'v1.7.32-rust.1^{}',
                    'v1.7.33-rust.1', 'v1.07.32-rust.1', 'v1.7.32+rust.1']:
            with self.assertRaises(ValueError):
                seq.validate(policy.ANCHORS | {tag: 'x'})
        for sha in policy.ANCHORS.values():
            with self.assertRaises(ValueError):
                policy.allowed(seq.plan(policy.ANCHORS, sha)[1:])
            with self.assertRaises(ValueError):
                seq.validate(policy.ANCHORS | {'v1.7.32-rust.8': sha})
