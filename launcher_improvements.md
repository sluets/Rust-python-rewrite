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

### Desktop baseline · 26 December 2026

The opt-in profile and [repeatable live runner](docs/LAUNCHER.md#startup-profiling) are available. These measurements use the 0.2-dev16 working tree based on 59e2723, Rust 1.90.0 release, Hyprland, Radeon RX 9070 XT, Mesa 26.3.2 and repository-local temporary and XDG cache paths. Each mode started once, followed by ten fresh processes. No cache flush or application selection. Timings start at Rust argument parsing and exclude the launch script and any build.

| Mode | Initial swap / presentation (ms) | Warm swap median / worst (ms) | Warm presentation median / worst (ms) |
| --- | ---: | ---: | ---: |
| Installed applications | 90.77 / 95.74 | 88.12 / 92.47 | 99.52 / 105.19 |
| Simulated launcher | 70.81 / 77.66 | 67.48 / 72.92 | 77.03 / 84.73 |
| Window switcher | 73.64 / 80.72 | 69.57 / 71.77 | 80.85 / 83.93 |

All 30 warm presentations were for the second submitted frame. The first swap alone understates the elapsed time to the first visible frame in these runs. The first sample in each series was taken during an existing session. First login, extended inactivity and Intel laptop measurements remain open.

Installed applications reached catalog readiness in 22.21 ms median and 22.91 ms worst. Median stage costs were font initialization 38.93 ms, EGL display 18.36 ms, icon resolution 12.67 ms, three SQLite calls combined 5.70 ms, and GIO enumeration 3.12 ms. Icon discovery and lookup performed 12,145 metadata and candidate file checks across 676 locations, with 34 desktop entries and five built-ins. The first draw took 3.86 ms including 3.22 ms of glyph preparation. The simulated launcher also spent 39.68 ms on fonts. The three-second delay did not occur in these samples. Capture the slow path before attributing it to a particular stage.

### Parallel startup and icon cache · 26 December 2026

The reported multi-second delay occurs mainly on the work laptop. The AMD samples below establish a comparison for that machine. The slow laptop path still needs a trace.

| Installed launcher, ten fresh warm starts | First swap median / worst (ms) | First presentation median / worst (ms) | Icon probes |
| --- | ---: | ---: | ---: |
| Sequential baseline | 88.12 / 92.47 | 99.52 / 105.19 | 12,145 |
| Parallel font and catalog startup | 47.26 / 50.26 | 59.78 / 59.98 | 12,145 |
| Parallel startup with lookup cache | 48.75 / 49.94 | 59.60 / 61.62 | 711 |

The 40% median presentation improvement came mainly from overlapping discovery with graphics setup. Font initialization remained the longest worker stage, at 43.52 ms median, with 15.58 ms of remaining wait after renderer setup. Warm icon resolution fell from 13.40 to 1.24 ms across the two parallel builds. The cache reduced catalog work while the first presented frame remained close to 60 ms. The 50 ms presentation target remains open.

The initial cache miss took 60.85 ms to present. A forced rebuild took 59.06 ms. These were fresh launches on an existing desktop session. A separate run holding an exclusive lock on a synthetic preferences database presented after 57.28 ms. Results arrived after the lock was released at 669.40 ms. The launcher accepts text during discovery and applies the current query when results arrive. A second blocked run closed with both SQLite helper processes gone before lock release.

### Work laptop follow-up

Capture a single `--profile-startup` report after login and again after the usual period of inactivity. Compare the first swap, presentation and catalog readiness with ten warm launches. When the window appears early and the results arrive late, inspect GIO, icon resolution and each SQLite invocation. When the window itself is late, compare the parallel font discovery time and remaining wait with EGL setup. A late presentation after an early swap points to the display path. Use the matching checkout-local cache paths for comparisons. Keep a trace of the reported slow start before changing the font selection or desktop entry discovery.

## Phase 2 — Persistent incremental catalog cache

Current implementation caches named icon lookups and misses only. The launcher still enumerates desktop entries through GIO on each launch, and reads SQLite and explicitly enabled bookmarks live. This preserves current desktop visibility and launch validation while avoiding repeated exhaustive icon searches. The rest of this section describes the proposed broader catalog cache.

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

## Remaining implementation order

1. Capture the first login and post-inactivity startup profiles on the work laptop, followed by ten warm launches.
2. Compare the slow stage with the desktop baseline. Decide whether further caching or font work is warranted.
3. Check keyboard navigation, focus and scroll position during delayed catalog delivery. Repeat affected regression tests and record results.

The current icon cache uses versioned JSON under `target/runtime-cache/shell-lab/launcher-icons.json` or the checkout-local XDG cache directory. A nonblocking lock and generation check protect publication. A broader metadata cache remains a proposal pending laptop evidence.
