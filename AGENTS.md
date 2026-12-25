# Workflow

- Understand the requirements before implementing.
- Clarify ambiguous requirements before proceeding.
- Create a dedicated branch for every implementation.
- Make small, logically cohesive commits.
- Verify correctness before opening a pull request.
- Push the implementation branch and open a pull request.
- Never push directly to main without explicit human approval.
- Never merge without explicit human approval.
- Never modify AGENTS.md.

# Engineering Principles

- Assignment requirements take precedence.
- Follow the engineering principles defined in this document.
- Prefer idiomatic language constructs.
- Prefer simplicity over speculative extensibility.
- Separate concerns by giving each module one coherent responsibility and a minimal interface.
- Minimize dependencies.
- Never replicate an existing anti-pattern for consistency.
- Keep changes scoped to the requested task.
- Do not refactor unrelated code.


# Code quality

- After implementation validate your work with:

```bash
cargo fmt --check
cargo clippy
cargo test
cargo build --release
```
