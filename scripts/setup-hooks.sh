#!/usr/bin/env sh
set -eu

git config --local core.hooksPath .githooks
chmod +x .githooks/pre-commit
chmod +x .githooks/pre-push

echo "Git hooks installed from .githooks/"
