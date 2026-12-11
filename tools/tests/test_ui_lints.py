# SPDX-License-Identifier: GPL-3.0-only

import json
import unittest

from check_ui_lints import count, regressions


def diagnostic(package: str, lint: str, line: int) -> str:
    return json.dumps({
        "reason": "compiler-message",
        "package_id": f"path+file:///repo/crates/{package}#0.0.1",
        "message": {"code": {"code": f"clippy::{lint}"}, "spans": [
            {"is_primary": True, "file_name": "src/lib.rs", "line_start": line, "column_start": 1}]},
    })


class UiLintTests(unittest.TestCase):
    def test_counts_each_hit_once_per_crate(self):
        messages = "\n".join([
            diagnostic("antheos-ui-core", "unwrap_used", 3),
            diagnostic("antheos-ui-core", "unwrap_used", 3),
            diagnostic("antheos-ui-core", "expect_used", 9),
            diagnostic("antheos-ui-core", "needless_return", 1),
            "not json",
        ])
        self.assertEqual(count(messages, ["antheos-ui-core", "antheos-ui-gpu"]),
                         {"antheos-ui-core": {"unwrap_used": 1, "expect_used": 1}, "antheos-ui-gpu": {}})

    def test_only_a_rise_over_the_baseline_fails(self):
        baseline = {"antheos-ui-core": {"unwrap_used": 2}}
        self.assertEqual(regressions(baseline, {"antheos-ui-core": {"unwrap_used": 2}}), [])
        self.assertEqual(regressions(baseline, {"antheos-ui-core": {"unwrap_used": 1}}), [])
        self.assertEqual(regressions(baseline, {"antheos-ui-core": {"unwrap_used": 3}}), ["antheos-ui-core: unwrap_used 3 > 2"])
        self.assertEqual(regressions(baseline, {"antheos-ui-gpu": {"todo": 1}}), ["antheos-ui-gpu: todo 1 > 0"])


if __name__ == "__main__":
    unittest.main()
