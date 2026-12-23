# Launcher improvements

## Objective

Reduce cold-start latency of the Rust shell application launcher. Reported launches after inactivity can take up to three seconds, while subsequent launches are nearly instantaneous. Preserve the standalone launcher architecture, existing functionality and appearance, with no additional idle CPU, RAM, GPU allocations, polling or resident processes.

Git is the source of truth. Review the current implementation before making changes; the paths and findings below reflect the earlier Rev 0.2-dev16 investigation and may have changed.

## Current findings

- `run.sh` normally executes the compiled binary without rebuilding.
- `src/app/runtime.rs` opens the application catalog before connecting to Wayland and initializing EGL.
- `src/desktop.rs`: `Catalog::open()` discovers applications, loads optional bookmarks, sorts entries, resolves icons and loads preferences synchronously.
- `src/desktop/icons.rs`: icon resolution searches candidate theme directories and file extensions for every catalog entry, including entries not initially visible. Missing icons may require exhaustive searches.
- `src/desktop/state.rs`: external SQLite invocations may add startup latency; the previously observed busy timeout was 2 seconds.

Exhaustive icon resolution is the leading hypothesis, not a measured root cause. Filesystem caching, database contention, font discovery and graphics initialization must also be considered.

## Phase 1 — Measure before changing behavior

Add opt-in startup profiling using `std::time::Instant`, disabled by default. Record individual and cumulative timings for:

- Argument parsing and configuration loading.
- GIO application enumeration, internal entries and optional bookmark loading.
- Icon theme discovery, icon resolution and filesystem probe counts.
- Each SQLite invocation and catalog sorting.
- Wayland connection, registry roundtrip and surface configuration.
- EGL, renderer and font initialization, glyph preparation and first successful buffer swap/commit.

Compare first launch after login, launch after extended inactivity and at least ten consecutive warm launches. Record median and worst-case timings; compare against the mock launcher and window switcher where available. Distinguish first visible frame from catalog readiness and, if measurable, actual compositor presentation. Do not flush system caches or log private bookmark/history contents.

## Phase 2 — Persistent incremental catalog cache

Store a disposable, versioned cache under `$XDG_CACHE_HOME` (fallback `~/.cache`), using the project's existing application namespace. A suggested filename is `application-catalog.cache`.

| Data | Policy |
| --- | --- |
| Desktop application IDs, names, descriptions, keywords and launch metadata | Cache; invalidate on source or relevant environment changes |
| Resolved icon paths and missing-icon results | Cache; invalidate on relevant icon theme changes |
| Internal application entries | Regenerate cheaply or invalidate on build/configuration changes |
| Optional Firefox bookmarks | Cache only if enabled and privacy/invalidation requirements can be met |
| Favorites, hidden applications, usage statistics and website history | Existing SQLite database remains authoritative |
| Decoded icons and font data | Optional later optimization, only if profiling justifies it |

Use existing serialization dependencies where practical. Do not introduce a new database, daemon or dependency without justification. Do not store GPU objects or process-specific handles in the cache.

### Incremental validation

On each launcher start:

1. Read and validate the cache header, schema version and relevant configuration/environment fingerprint.
2. Enumerate application source directories to detect additions and removals. Compare per-file metadata (path, device, inode, size, nanosecond mtime and ctime where available).
3. Reparse only changed/new entries and remove deleted entries. Preserve GIO/XDG desktop-entry semantics, precedence, visibility, locale and desktop environment filtering. If targeted parsing cannot preserve those semantics, use a full GIO enumeration on catalog changes while retaining valid icon cache entries.
4. Validate icon theme selection, inheritance, search paths and relevant directory/file metadata. Detect newly available higher-priority icons and invalidate negative results when appropriate. Do not repeat exhaustive per-application icon searches merely to validate the cache. If reliable targeted invalidation is not possible, invalidate the affected theme cache conservatively.
5. Read current user preferences from SQLite and apply sorting/filtering.
6. Atomically publish the refreshed cache only when needed.

Directory timestamps alone cannot detect edits to existing files. Metadata checks are not cryptographic integrity guarantees; avoid hashing every file on every launch. Handle symlinks, missing paths, package upgrades, theme changes and concurrent modifications conservatively. Optional bookmark caching must account for SQLite WAL changes, profile changes and disabled bookmark integration; otherwise retain the existing live read behavior.

### First-frame strategy

Prefer displaying a valid cached catalog immediately and performing incremental reconciliation asynchronously while the launcher is open. Keep the UI responsive and preserve search text, selection and scroll position when applying refreshed results. Use bounded work and cancel or safely terminate refresh work on close. No background work should remain after the launcher exits.

On a cache miss, use the normal discovery path, but defer nonessential work and resolve/decode icons for visible rows first. Use placeholders for unresolved icons. If immediate cached display proves incompatible with correct launch semantics, perform the minimum necessary validation before display instead.

Before executing an application, revalidate its current desktop entry and resolve launch behavior using the existing trusted launch mechanism. Do not execute cached command strings blindly; handle removed or changed entries gracefully and preserve desktop-entry field codes and launch semantics.

## Cache reliability and privacy

- Cache is disposable; deleting it must never erase favorites, usage history or other user data.
- Use a versioned format, bounded reads and graceful fallback for missing, corrupt or incompatible data.
- Write to a unique temporary file in the same directory and atomically rename after a successful write; handle write errors without preventing launcher operation.
- Protect concurrent writers with a short-lived lock or equivalent generation-aware publication; avoid blocking the first frame on another instance.
- Use user-private permissions, especially if optional bookmarks are cached. Never log private URLs or history.
- Provide a manual cache rebuild option. Avoid rewriting an unchanged cache.
- Preserve existing SQLite schema and persistence semantics. Investigate consolidating read queries only if profiling supports it.

## Phase 3 — Verify and optimize remaining costs

Repeat the baseline benchmarks after each change. If startup is still slow, investigate font discovery, EGL/driver initialization, visible icon decoding and SQLite contention separately. Do not introduce a resident launcher or shared renderer solely to hide latency without first measuring the remaining costs.

### Proposed performance targets

| Metric | Target |
| --- | --- |
| Warm launch to first frame | Under 50 ms |
| Cold launch with existing valid cache | Under 150 ms |
| Worst-case normal cached launch | Under 250 ms |
| Additional idle CPU/RAM/GPU allocations | Zero retained launcher resources |
| Additional resident processes or polling | Zero |

These are aspirational targets, not measured guarantees. Report cache-miss/rebuild timings separately. Kernel filesystem cache is reclaimable and does not count as retained launcher process memory.

## Acceptance tests

- [ ] Cold and warm startup measured before and after implementation.
- [ ] Unchanged catalog does not repeat exhaustive icon resolution or rewrite the cache.
- [ ] Install, remove, rename and edit applications; verify correct results and XDG precedence.
- [ ] Change locale, desktop environment settings, icon theme and inherited icons.
- [ ] Add a previously missing icon or higher-priority icon; verify invalidation.
- [ ] Verify favorites, hidden entries, usage rankings, search and launch behavior remain unchanged.
- [ ] Verify optional bookmark changes, WAL updates, profile switches and privacy behavior.
- [ ] Delete, corrupt or version-mismatch the cache; verify automatic recovery.
- [ ] Test concurrent launches, interrupted writes, read-only cache directory and full disk.
- [ ] Test database contention and unavailable icon paths without freezing the UI.
- [ ] Remove or modify an application between display and selection; verify safe launch handling.
- [ ] Close during refresh; verify no orphan workers or additional idle resource usage.
- [ ] Verify keyboard navigation, focus, scroll position and appearance during asynchronous updates.

## Implementation order

1. Profile and establish a baseline.
2. Implement persistent catalog and icon-path caching with incremental invalidation.
3. Defer off-screen icon work and reconcile cached entries after first frame where safe.
4. Benchmark and address remaining measured bottlenecks.
5. Run regression tests and document results before merging.

No production changes have been made by this proposal. The exact cache format, namespace, synchronization mechanism and timing thresholds should be verified against the current repository and local profiling results.
