---
name: run-e2e-tests
description: Run or troubleshoot Wealthfolio Playwright E2E tests, including one spec or the full suite. Use before starting any app E2E test because its fresh-database and server setup is mandatory.
---

# Run Wealthfolio E2E Tests

Before issuing an E2E command, read
[`e2e/README.md`](../../../e2e/README.md) completely and follow its current
instructions. That file is the source of truth if commands or prerequisites
change.

## Required invariants

- Run the application E2E tests against the web app, not Tauri.
- Use a fresh database prepared before the server starts.
- Stop an already-running web app before preparing that database, then restart
  it so it does not retain the stale database connection.
- Do not run the Tauri development server on conflicting ports.
- Keep the configured serial execution; do not parallelize the suite.
- For the full suite, prefer the repository wrapper that prepares, starts,
  waits, tests, and shuts down automatically.
- For a specific spec or debugging session, follow the manual sequence in the
  README exactly.

## Verification

Report the test command, whether the database was freshly prepared, and the
passing/failing spec summary. For failures, preserve the useful Playwright
report or trace location and distinguish test failure from environment setup
failure.
