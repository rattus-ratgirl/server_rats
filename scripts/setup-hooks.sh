#!/usr/bin/env sh
set -eu

git config --local core.hooksPath .githooks
chmod +x .githooks/pre-commit

echo "Git hooks installed from .githooks/"
