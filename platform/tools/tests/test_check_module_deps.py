# SPDX-License-Identifier: AGPL-3.0-or-later
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import check_module_deps as checker  # noqa: E402

RULES = {
    "tenancy": {"database": "landlord", "allowed": []},
    "identity": {"database": "landlord", "allowed": ["tenancy"]},
    "organization": {"database": "tenant", "allowed": []},
    "ledger": {"database": "tenant", "allowed": ["organization"]},
}


def pkg(name, deps, folder="modules"):
    return {
        "name": name,
        "manifest_path": f"/repo/platform/{folder}/{name.removeprefix('erp-')}/Cargo.toml",
        "dependencies": [{"name": d, "kind": k} for d, k in deps],
    }


def metadata(*packages):
    base = [pkg("erp-kernel", [], folder="crates"), pkg("erp-testing", [], folder="crates")]
    return {"packages": base + list(packages)}


class CheckModuleDeps(unittest.TestCase):
    def test_allowed_edges_pass(self):
        md = metadata(pkg("erp-organization", [("erp-kernel", None)]),
                      pkg("erp-ledger", [("erp-organization", None), ("erp-kernel", None), ("serde", None)]))
        self.assertEqual(checker.check(md, RULES), [])

    def test_forbidden_edge_fails(self):
        md = metadata(pkg("erp-organization", [("erp-ledger", None)]), pkg("erp-ledger", []))
        errors = checker.check(md, RULES)
        self.assertEqual(len(errors), 1)
        self.assertIn("erp-organization -> erp-ledger", errors[0])

    def test_landlord_must_not_depend_on_tenant(self):
        rules = dict(RULES, identity={"database": "landlord", "allowed": ["tenancy", "organization"]})
        md = metadata(pkg("erp-identity", [("erp-organization", None)]), pkg("erp-organization", []))
        errors = checker.check(md, rules)
        self.assertTrue(any("landlord modules must not depend on tenant modules" in e for e in errors))

    def test_unlisted_module_fails(self):
        errors = checker.check(metadata(pkg("erp-mystery", [])), RULES)
        self.assertIn("not listed", errors[0])

    def test_testing_crate_allowed_as_dev_dependency_only(self):
        ok = metadata(pkg("erp-ledger", [("erp-testing", "dev")]))
        bad = metadata(pkg("erp-ledger", [("erp-testing", None)]))
        self.assertEqual(checker.check(ok, RULES), [])
        self.assertEqual(len(checker.check(bad, RULES)), 1)

    def test_real_rules_file_is_valid(self):
        rules = checker.load_rules(checker.ROOT / "module-deps.toml")
        self.assertIn("ledger", rules)


if __name__ == "__main__":
    unittest.main()
