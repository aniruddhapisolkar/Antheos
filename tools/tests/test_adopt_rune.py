# SPDX-License-Identifier: GPL-3.0-only

import unittest

from antheos_cli.adopt_rune import map_path, rewrite_patch, rewrite_text

PATCH = """From abc Mon Sep 17 00:00:00 2001
From: Someone <s@example.com>
Subject: [PATCH] fix(rune): handle empty input

Body.
---
 crates/rune/src/a.rs | 2 +-
 www/app/b.ts | 1 +

diff --git a/crates/rune/src/a.rs b/crates/rune/src/a.rs
index 111..222 100644
--- a/crates/rune/src/a.rs
+++ b/crates/rune/src/a.rs
@@ -1,2 +1,2 @@
 use rune_core::Thing;
-let x = rune::old();
+let x = rune::new(RUNE_ENV, rune_compositor);
diff --git a/www/app/b.ts b/www/app/b.ts
index 333..444 100644
--- a/www/app/b.ts
+++ b/www/app/b.ts
@@ -1 +1,2 @@
 x
+y
diff --git a/crates/rune-kit/Cargo.toml b/crates/rune-kit/Cargo.toml
--- a/crates/rune-kit/Cargo.toml
+++ b/crates/rune-kit/Cargo.toml
@@ -1 +1 @@
-rune-motion = { workspace = true }
+rune-text = { workspace = true }
-- 
2.43.0

"""


class AdoptRuneTests(unittest.TestCase):
    def test_paths_map_to_antheos_ui(self):
        self.assertEqual(map_path("crates/rune/src/a.rs"), "crates/antheos-ui/src/a.rs")
        self.assertEqual(map_path("crates/rune-gpu/src/b.rs"), "crates/antheos-ui-gpu/src/b.rs")
        self.assertEqual(map_path("themes/opencode/Cargo.toml"), "crates/antheos-ui-theme-opencode/Cargo.toml")
        self.assertEqual(map_path("vendor/winit.patch"), "vendor/winit.patch")

    def test_uncarried_paths_are_dropped(self):
        for path in ("www/app/b.ts", "site/index.html", "examples/todo/main.rs", "research/x.md"):
            self.assertEqual(map_path(path), "")

    def test_identifiers_are_renamed_but_data_names_are_kept(self):
        self.assertEqual(rewrite_text("use rune_core::X; rune::go(); rune-kit"), "use antheos_ui_core::X; antheos_ui::go(); antheos-ui-kit")
        self.assertEqual(rewrite_text("RUNE_ENV rune_compositor"), "RUNE_ENV rune_compositor")

    def test_patch_is_rewritten_and_uncarried_files_removed(self):
        result = rewrite_patch(PATCH)
        self.assertIn("diff --git a/crates/antheos-ui/src/a.rs b/crates/antheos-ui/src/a.rs", result)
        self.assertIn("+++ b/crates/antheos-ui-kit/Cargo.toml", result)
        self.assertIn("-antheos-ui-motion = { workspace = true }", result)
        self.assertIn("+let x = antheos_ui::new(RUNE_ENV, rune_compositor);", result)
        self.assertIn("index 111..222 100644", result)
        self.assertNotIn("diff --git a/www/app", result)
        self.assertTrue(result.endswith("-- \n2.43.0\n\n"))
        self.assertTrue(result.startswith("From abc"))

    def test_patch_without_carried_files_is_empty(self):
        self.assertEqual(rewrite_patch("Subject: x\n\ndiff --git a/www/a b/www/a\n--- a/www/a\n+++ b/www/a\n"), "")


if __name__ == "__main__":
    unittest.main()
