# forge configuration for this repository. Written by /forge-plan, read by the .forge/ scripts.
# shellcheck disable=SC2034  # sourced by check.sh, shots.sh and sync.sh
# It is bash: quote values, lists go in parentheses.

# GitHub repository (owner/name). gh uses it to open pull requests.
FORGE_REPO="arh3z/a-simple-snake-game"

# Main branch.
FORGE_BASE="main"

# Checks, in order. Every one must pass to close a task. Each line runs in bash from the repo root.
FORGE_CHECKS=(
  "cargo fmt --all --check"
  "cargo clippy --workspace --all-targets -- -D warnings"
  "cargo test --workspace"
)

# Command that writes one screenshot per screen into the folder it receives as its last argument.
FORGE_SHOTS_CMD="cargo run -- --gallery"

# Local files that are not in git but are needed to build (linker settings, toolchain pin).
# shots.sh copies them into the temporary copy of the base branch.
FORGE_LOCAL_FILES=(".cargo/config.toml" "rust-toolchain.toml")

# Paths that count as code for the pre-commit hook: a commit touching them must also touch context/.
FORGE_CODE_REGEX='^(src|core|web|build|tests|\.github)/|^(Cargo\.toml|build\.rs)$'
