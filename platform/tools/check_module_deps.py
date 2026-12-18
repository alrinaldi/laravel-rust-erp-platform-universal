#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Check module crate dependencies against module-deps.toml (docs/REPOSITORY_STRUCTURE.md §4).

Usage: python3 tools/check_module_deps.py [--metadata FILE] [--rules FILE]
Without --metadata, runs `cargo metadata --format-version 1 --no-deps` in platform/.
Exit code 0 = ok, 1 = violations, 2 = usage/config error.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PREFIX = "erp-"
ALWAYS_ALLOWED = {"erp-kernel"}
DEV_ONLY_ALLOWED = {"erp-testing"}


def load_rules(path: Path) -> dict[str, dict]:
    data = tomllib.loads(path.read_text())
    modules = data.get("modules", {})
    for name, rule in modules.items():
        if rule.get("database") not in {"landlord", "tenant"}:
            raise ValueError(f"[modules.{name}] needs database = \"landlord\" or \"tenant\"")
        unknown = [dep for dep in rule.get("allowed", []) if dep not in modules]
        if unknown:
            raise ValueError(f"[modules.{name}] allows unknown modules: {unknown}")
    return modules


def load_metadata(path: Path | None) -> dict:
    if path:
        return json.loads(path.read_text())
    output = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    return json.loads(output)


def check(metadata: dict, rules: dict[str, dict]) -> list[str]:
    errors: list[str] = []
    workspace = {pkg["name"]: pkg for pkg in metadata["packages"]}
    for name, pkg in sorted(workspace.items()):
        manifest = Path(pkg["manifest_path"]).as_posix()
        if "/modules/" not in manifest:
            continue
        module = name.removeprefix(PREFIX)
        rule = rules.get(module)
        if not name.startswith(PREFIX) or rule is None:
            errors.append(f"{name}: module crate is not listed in module-deps.toml")
            continue
        allowed = {PREFIX + dep for dep in rule["allowed"]} | ALWAYS_ALLOWED
        if module in {"audit", "platform-audit"}:
            allowed.add("erp-audit-store")
        for dep in pkg["dependencies"]:
            dep_name = dep["name"]
            if dep_name not in workspace:
                continue  # external crates are governed by cargo-deny
            if dep.get("kind") == "dev" and dep_name in DEV_ONLY_ALLOWED:
                continue
            if dep_name not in allowed:
                errors.append(f"{name} -> {dep_name}: not allowed by module-deps.toml [modules.{module}]")
                continue
            target = rules.get(dep_name.removeprefix(PREFIX))
            if target and rule["database"] == "landlord" and target["database"] == "tenant":
                errors.append(f"{name} -> {dep_name}: landlord modules must not depend on tenant modules")
    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--metadata", type=Path)
    parser.add_argument("--rules", type=Path, default=ROOT / "module-deps.toml")
    args = parser.parse_args(argv)
    try:
        rules = load_rules(args.rules)
        metadata = load_metadata(args.metadata)
    except (ValueError, subprocess.CalledProcessError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    errors = check(metadata, rules)
    for error in errors:
        print(f"violation: {error}", file=sys.stderr)
    if not errors:
        print("module dependencies ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
