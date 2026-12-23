# Rule: Coding Style

Enforced by `task check:all` (rustfmt, clippy, cargo-machete). Style is checked, not optional.

## Formatting & imports

- **rustfmt** with its defaults; **clippy** with the pedantic lints of `Cargo.toml`, no warnings.
- `use` groups: the standard library, external crates, this crate.
- `#[allow]` needs a `reason`.

## Types and errors

- Prefer precise types (value objects, enums) over bare `String`/integers where the domain has a real
  type. Make invalid states impossible to build.
- What can fail returns `Result<_, DomainError>`. No `unwrap`, and `expect` only for what cannot
  happen, saying why. `unsafe` is forbidden.
- Keep the fields of an aggregate private: its methods protect the invariants.

## Naming

- Standard Rust naming (`snake_case` modules and functions, `PascalCase` types).
- Use case structs are named for their intent: `CreateDummyCommand`, `ListDummiesQuery`.
- Port traits read as capabilities: `DummyRepository`, `EventPublisher`.

## Dead code

- The compiler and **cargo-machete** must not flag unused code or dependencies. The compiler cannot
  see an unused `pub` item, so look for those yourself. Delete dead code rather than commenting it out.

## Design principles

Every change is judged against these. Each one says what it means **in this codebase**.

| Principle | What it means here |
|---|---|
| **SOLID** | One reason to change per type (a use case does one thing); depend on ports, not adapters; small traits; a new behaviour is a new type, not a flag in an old one. |
| **DRY** | One source of truth for a rule or a value. Share through the `shared` kernel or a contract — but three similar lines are better than a wrong abstraction. |
| **KISS** | The simplest arrangement that meets today's requirement. If a function does the job of a type, write the function. |
| **YAGNI** | Nothing for a hypothetical future: no unused parameter, option, layer or extension point. |
| **Low coupling** | Contexts know each other only through `contexts/shared/contracts`; layers only point inward; dependencies arrive through `new`. |
| **High cohesion** | What changes together lives together: one bounded context per business capability, one file per kind of thing inside a layer. |
| **Modularity** | A bounded context is a self-contained vertical slice that can be added, moved or deleted without editing the others. |
| **Extensibility** | Extend by adding — a use case, an adapter behind an existing port, a context — not by modifying working code. The ports are the extension points; do not invent more. |
| **Legibility** | Code is read far more than written: intention-revealing names, short functions, no cleverness, comments only for the *why*. |
| **Design patterns** | Use the ones already here (ports & adapters, repository, unit of work, CQRS-style commands and queries, dependency injection, domain events) and add another only when it removes **real** coupling or duplication. |

### Without overengineering

Overengineering is a **defect**, not sophistication. When two principles pull apart, the simpler
code wins. Before adding an abstraction, an indirection or a pattern, check that:

- it removes duplication or coupling that exists **today**, in at least two places;
- the code is easier to read with it than without it;
- nothing already in the project does the job.

If any answer is no, do not add it.

## Practical guidance

- Inject dependencies (repositories, ports) through `new` — never instantiate an adapter inside a use
  case.
- Keep DTOs (application boundary) and serializers (HTTP boundary) as distinct types that map
  cleanly, not the same struct.
- Keep `domain` free of framework concerns; if you reach for the database driver or serde in `domain`,
  it belongs in `infrastructure/` or the serializer layer instead.
