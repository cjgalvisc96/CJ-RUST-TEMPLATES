# Command: quality-gate

Run the full pre-merge gate. This mirrors CI and must pass before any change is merged.

## Run

```bash
task check:all
```

## What it checks

| Step | Checks |
|------|--------|
| `task check:linter` | rustfmt; clippy with pedantic lints, warnings are errors (this is the type check too) |
| `task check:deadcode` | cargo-machete: unused dependencies |
| `task check:security` | cargo-deny: vulnerabilities, licences, sources |
| `task test:coverage` | the test suite and the 95 % coverage gate |
| `task check:architecture` | `tests/architecture`: layered dependency direction, context isolation, presentation purity |

## If it fails

- **Lint/type/dead-code** → fix the code; do not relax `[lints]` or add `#[allow]` to pass.
- **Security** → update the crate (`cargo update -p <crate>`). An exception in `deny.toml` needs a
  written reason.
- **Architecture** → the violation is a real boundary break. Fix the dependencies/structure
  rather than the rule.
- **Coverage** → add the missing tests; do not lower the threshold.

Do not merge on a red gate.
