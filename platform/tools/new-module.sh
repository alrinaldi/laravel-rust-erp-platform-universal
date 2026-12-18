#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Create a module crate from tools/module-template (docs/REPOSITORY_STRUCTURE.md §3).
# Usage: tools/new-module.sh <context> <landlord|tenant>
#   <context>: lower-case letters and digits, as in docs/CONTEXT_MAP.md (e.g. organization)
set -euo pipefail
cd "$(dirname "$0")/.."

context="${1:-}"; database="${2:-}"
[[ "$context" =~ ^[a-z][a-z0-9]*$ ]] || { echo "context must match ^[a-z][a-z0-9]*$" >&2; exit 2; }
[[ "$database" == landlord || "$database" == tenant ]] || { echo "database must be landlord or tenant" >&2; exit 2; }
target="modules/$context"
[[ ! -e "$target" ]] || { echo "$target already exists" >&2; exit 1; }
grep -q "^\[modules.$context\]" module-deps.toml || { echo "add [modules.$context] to module-deps.toml first (from CONTEXT_MAP)" >&2; exit 1; }

pascal="$(echo "$context" | sed -E 's/(^|_)([a-z])/\U\2/g')"
if [[ "$database" == landlord ]]; then
    register='app.migrations().add(crate::migrations());'
    tenant_export=''
else
    register='// Tenant migrations are collected by the composition root and run per tenant DB (tenants:migrate).'
    tenant_export='\n\/\/\/ This module'"'"'s tenant migration set, run on every tenant database.\npub fn tenant_migrations() -> laravel::db::Migrations {\n    migrations()\n}'
fi

mkdir -p "$target/src" "$target/migrations"
render() { sed -e "s/__context__/$context/g" -e "s/__Context__/$pascal/g" -e "s/__database__/$database/g" -e "s|__register_migrations__|$register|g" -e "s|__tenant_export__|$tenant_export|g" "$1" > "$2"; }
render tools/module-template/Cargo.toml.tpl "$target/Cargo.toml"
render tools/module-template/build.rs.tpl "$target/build.rs"
for file in lib contracts provider console; do
    render "tools/module-template/src/$file.rs.tpl" "$target/src/$file.rs"
done
touch "$target/migrations/.gitkeep"

# The workspace glob may only be enabled once a module exists (Cargo rejects an empty glob).
if ! grep -qE '^members = \[[^]]*"modules/\*"' Cargo.toml; then
    sed -i.bak -E 's|^members = \["crates/\*"\].*$|members = ["crates/*", "modules/*"]|' Cargo.toml && rm -f Cargo.toml.bak
fi

cat <<NEXT
Created $target (crate erp-$context, $database database).
Next steps:
  1. Add the provider to src/app.rs:   providers.add(erp_$context::${pascal}ServiceProvider);
  2. Add the dependency to Cargo.toml:  erp-$context = { path = "modules/$context" }
  3. Run: cargo build && python3 tools/check_module_deps.py
NEXT
