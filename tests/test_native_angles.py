"""Check public provenance bindings; these tests do not execute native AMOS."""
from __future__ import annotations

import hashlib
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CORPUS = ROOT / 'corpus/editions/angles'
ISSUE_PROBE = (
    'Print Sin(90)\nPrint Atan(1)\nDegree\nPrint Sin(90)\nPrint Atan(1)\n'
    'Radian\nPrint Sin(90)\nWait Key\n'
)


def check_hash(path: Path, expected: str) -> None:
    if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f'changed evidence: {path.name}')


class NativeAngleEvidence(unittest.TestCase):
    def test_both_editions_and_cases_have_bound_evidence(self) -> None:
        record = json.loads((CORPUS / 'cases.json').read_text())
        pairs = {(case['edition'], case['case']) for case in record['cases']}
        self.assertEqual(len(record['cases']), 4)
        self.assertEqual(pairs, {(e, c) for e in ('creator', 'pro') for c in ('angles', 'rnd-last')})
        for case in record['cases']:
            check_hash(CORPUS / case['source'], case['source_sha256'])
            self.assertIn('result', case['captures'])
            for capture in case['captures'].values():
                check_hash(CORPUS / capture['file'], capture['sha256'])
                self.assertTrue(capture['visually_inspected'])
        for environment in record['environments'].values():
            check_hash(ROOT / environment['identity_record'], environment['identity_record_sha256'])
            check_hash(CORPUS / environment['blank_editor_capture']['file'],
                       environment['blank_editor_capture']['sha256'])
            if environment['identity_capture'] is not None:
                check_hash(CORPUS / environment['identity_capture']['file'],
                           environment['identity_capture']['sha256'])

    def test_angle_probe_is_the_issue_source(self) -> None:
        self.assertEqual((CORPUS / 'angles.amos.txt').read_text(), ISSUE_PROBE)

    def test_every_published_capture_is_bound(self) -> None:
        record = (CORPUS / 'cases.json').read_text()
        for path in (CORPUS / 'captures').rglob('*.png'):
            self.assertIn(str(path.relative_to(CORPUS)), record)

    def test_changed_hash_fails(self) -> None:
        with self.assertRaises(ValueError):
            check_hash(CORPUS / 'angles.amos.txt', '0' * 64)


if __name__ == '__main__':
    unittest.main()
