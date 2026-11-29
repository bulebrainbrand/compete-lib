#!/bin/bash
echo "===== generate verify_files.json ====="
competitive-verifier oj-resolve --include examples --config .verify-helper/config.toml > verify_files.json
echo "=====          verify            ====="
competitive-verifier verify --verify-json verify_files.json > result.json
echo "=====          check             ====="
competitive-verifier check result.json