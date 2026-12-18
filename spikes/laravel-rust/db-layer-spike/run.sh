#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Runs the Laravel Rust database-layer spike against a local PostgreSQL.
# Requires: Rust (>= 1.99 officially; 1.97 works with --ignore-rust-version), PostgreSQL 16+.
set -euo pipefail
: "${PG_BASE:=postgres://postgres:secret@127.0.0.1:5432}"
for db in erp_landlord erp_t_alpha erp_t_beta; do
  psql "$PG_BASE/postgres" -tAc "select 1 from pg_database where datname='$db'" | grep -q 1 || psql "$PG_BASE/postgres" -c "create database $db"
done
cd "$(dirname "$0")"
PG_BASE="$PG_BASE" cargo run --quiet
