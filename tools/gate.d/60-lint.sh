# One lint script for the languages other than Rust and Python. A missing tool is an error.
step "lint script: all languages"
sh tools/lint.sh --all
