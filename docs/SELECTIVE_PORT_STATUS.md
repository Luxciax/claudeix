# Selective port implementation status

Baseline: cfdb818, cloud-build/0.2.3.
Contract: [SELECTIVE_PORT_IMPLEMENTATION.md](SELECTIVE_PORT_IMPLEMENTATION.md).

## First implementation batch (historical, base 75053e1)

- B0: checked out the intended branch; retained both engines; added version notices to historical design documents and an upstream tracking table. Upstream SHA/license verification remains pending; no upstream code copied.
- B1: removed provider-config arguments from model moves; retained empty source providers; rejected duplicate model targets; added explicit load status, stale-load generations, mutation busy state, authoritative saves and revision checking. Windows writers share a persistent exclusive-open lock file; in-process writers are serialized. Temporary files are unique to an operation. Unknown catalog fields survive saves. Failed reads do not become writable empty state.
- B1 preview: added added/existing/not-returned categories and revision invalidation. This first increment only applies selected additions; not-returned models and existing metadata remain untouched. Full paginated discovery, explicit removals and metadata reconciliation are still pending. Authentication headers now follow discovery type, requests time out, redirects are refused and remote error bodies are not returned.
- B2 first integration: Provider/Model deletion uses ConfirmDialog; model-page dialogs trap focus, handle Escape, block closing/repeated actions during saves, preserve drafts and show errors. Focus behavior is implemented but not yet tested in a desktop EXE. Broader dangerous-action adoption remains pending.
- B4 preparation: the active Claude runtime and pi_settings call sites now use hide_console; added a Windows console probe test. Existing Pi runtime and terminal behavior retained.

## Validation

- Frontend: 8 unit tests pass (model move/identity, collision, read failure, concurrent save, stale load, persistence failure, extension preservation, stale settings versus explicit selection).
- pnpm exec tsc --noEmit: passes.
- cargo check --tests: passes on Windows.
- cargo test --lib --locked: 48 passed, 0 failed, including the catalog revision/extension regression and Windows no-console probe. Environment-gated real-CLI tests retain their existing opt-in behavior; this is not evidence of a real Pi/Claude CLI acceptance run.
- git diff --check: passes.
- Windows cloud build: run [39970544735](https://github.com/Luxciax/claudeix/actions/runs/39970544735) completed successfully for 75053e1; the uploaded EXE/installers are confirmed. Desktop UI smoke remains pending. No Release was created.

The baseline Rust lockfile needed additional dependency entries when resolving the existing reqwest default feature graph. No Cargo.toml dependency upgrade was made. The resulting lockfile is included so subsequent verification can use --locked. Vitest 3.2.4 is pinned as a development dependency and its unit command is included in the existing Windows CI.

## Remaining work / stopping boundary

The full B0–B6 program is not complete. B3 Credential Vault/schema migration, B5 session coverage audit and B6 release/updater remain unimplemented. Broader modal adoption and desktop smoke remain pending. B7 remains deferred.

Credentials remain in the existing v1 catalog until B3; this batch must not be advertised as write-only or Vault-backed. No production credentials, native sessions, backups or trash were modified. No release pipeline was triggered. Existing updater installation remains unavailable.

## 2026-10-29: verified remote baseline and completed sync behavior

Independent GitHub reads confirmed default main is still 77ed381, while cloud-build/0.2.3 is 75053e1 (11 commits ahead, none behind). Local checkout matched that development head and was clean before this work. This verification supersedes stale pending-build language in earlier records.

Implemented on top of that baseline:

- Model discovery follows Anthropic after_id/has_more pagination, keeps IDs unchanged, returns display names and an explicit completeness flag, and rejects repeated cursors, empty intermediate pages, invalid IDs and failed later pages without returning a partial successful result.
- A discovery operation has a 30-second total request budget and limits of 50 pages, 10,000 unique models and 4 MiB cumulative response body. HTTP redirects are refused. Authentication uses only the header for the selected scheme and errors omit remote response bodies.
- Sync preview shows name changes and explicit removal choices. Removal is opt-in, requires a complete nonempty discovery result, and is limited to models previously marked discovered. Manual/unknown-source models remain protected. Name updates are opt-in and preserve other local model fields.
- Applying additions, selected removals and name updates uses one revision-checked save. Removal confirmation lists affected model IDs and enabled-reference effects. Stale previews, invalid removals and failed persistence preserve authoritative state.

Validation of this working change: 13 frontend unit tests passed, TypeScript check passed, and all 8 focused Rust claude::models tests passed. Fixtures exercised local HTTP pagination/auth, failed second page, repeated cursors, empty intermediate page and rejected redirect, plus conservative sync/deletion/metadata rules and revision-safe atomic store updates. git diff --check passed. Existing project test/typecheck executables were used after pnpm's wrapper attempted a node_modules layout rebuild; no new dependency was added.

This change has not yet been pushed or cloud-built. The old successful run proves only 75053e1, not this new change. Desktop UI acceptance and real provider testing remain unverified.
