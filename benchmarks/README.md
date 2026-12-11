# Benchmarks

## Milestone 2 shell comparison

This comparison uses the Milestone 1 commit `4daca901` and the Milestone 2 browser source on
Linux x86_64 with Rust 1.98.0 and Mesa lavapipe software Vulkan. Both executables were built in
the Cargo debug profile without Ladybird and stripped with `strip --strip-debug`.
`shell-startup.py` alternates which build runs first. Six fresh and six reopened-profile
launches per build render the default light shell at 1120 × 720 points, then read the built-in
startup trace. The reopened case reuses the preceding launch's profile. OS and GPU caches
remain warm across the comparison.

| Metric | Profile | Milestone 1 | Milestone 2 |
| --- | --- | ---: | ---: |
| Application state construction | Fresh | 1.87 ms | 0.90 ms |
| Application state construction | Reopened | 1.00 ms | 0.67 ms |
| First UI poll | Fresh | 417.92 ms | 417.01 ms |
| First UI poll | Reopened | 406.91 ms | 401.30 ms |
| First offscreen frame | Fresh | 25.42 ms | 31.96 ms |
| First offscreen frame | Reopened | 25.29 ms | 27.74 ms |
| Passport load | Fresh | 0.14 ms | Removed |
| Stripped shell executable | On disk | 143,891,424 bytes | 139,399,320 bytes |

Times are medians. Executable size fell by 4,492,104 bytes, or 3.1%. First-poll timings
overlapped substantially between the two builds. The new first frame draws the mark,
wordmark and search control in the previously empty viewport and took longer in this
software-rendered run. These measurements characterize the shell. Native time to a
usable window, website rendering, battery use, installed application size and DMG size
still require an Apple Silicon run with the full engine.

Reproduce the comparison by building both revisions with `cargo build --locked --bin antheos`,
copying each executable aside, and then running the script on the same host and renderer.

```sh
python3 benchmarks/shell-startup.py /path/to/before /path/to/after --runs 6 --output /tmp/antheos-shell-startup.json
```

[Raw samples and host metadata](results/milestone-2-shell-startup.json)

For the alpha.5 restored-tab performance change and its measured limits, see the [alpha.5 performance report](alpha5-performance.md).
For app launch time, see the [macOS startup benchmark](startup-macos.md) and its reproducible window-timing helper.
For native browser-chrome profiling, use the [Antheos UI performance-run guide](ui-performance.md).
For memory and CPU with dozens of real sites open, see the [many-tabs benchmark](many-tabs.md).

Pages for measuring how smoothly Antheos shows web content. Run one with timing on:

```sh
ANTHEOS_PERF=1 ./antheos run "file://$PWD/benchmarks/scroll.html"
```

Every 5 seconds Antheos prints timings to the terminal, separately for the UI thread (`main`) and
the engine thread (`antheos-engine`). See `docs/performance/webview.md` for what each line means
and for past results.

| Page | What it exercises | Healthy result (60 Hz display) |
|---|---|---|
| `css-animation.html` | A CSS animation | `shown` ≈ 60/s, `skipped 0`, `Drawn` p50 ≈ 16.7 ms |
| `js-animation.html` | A `requestAnimationFrame` animation driven by script | Same as above |
| `scroll.html` | The page scrolling itself every frame | Same as above |
| `idle.html` | Nothing moving | Almost no lines: both threads sleep |
| `color-scheme.html` | `prefers-color-scheme`, by CSS and by script | Both lines match the appearance picker, and change with it |
| `passkeys.html` | WebAuthn `create()` / `get()` timings and feature support | Support table all true; runs succeed. Needs `http://localhost`, not `file://` (see below) |

Passkeys need a secure context, so serve `passkeys.html` instead of opening it as a file:

```sh
python3 -m http.server 8123 --directory benchmarks
./antheos run http://localhost:8123/passkeys.html
```

Real sites are worth checking too, by scrolling them with a touchpad. `https://slaterlabs.dev` (a
Next.js site) was used for the measurements in the performance notes.

Keep the window in front while measuring: Rune stops drawing a covered window.

## Memory audit

Run with an isolated data directory so restored tabs and browsing data do not affect the baseline.

```sh
audit_dir=$(mktemp -d)
ANTHEOS_DATA_DIR="$audit_dir/profile" ANTHEOS_PERF=1 \
  ./antheos run "file://$PWD/benchmarks/idle.html" 2>"$audit_dir/perf.log"
```

In a second terminal, find the actual Antheos PID with `ps -ax -o pid,ppid,comm`.
Use the PID of the Antheos binary, excluding the launcher and Cargo. Set `audit_dir`
to the path created above and `antheos_pid` to that PID. Sample each phase into its own CSV.

```sh
python3 benchmarks/sample-processes.py "$antheos_pid" idle_1 \
  >"$audit_dir/idle_1.csv"
```

Keep the window size, display scale, and refresh rate fixed. Record them alongside the
Antheos commit, OS, and build profile. Allow ten seconds to settle before sampling each
steady state. Use the same address for each idle tab, open each in the foreground, and
wait for its first frame before opening the next. Repeat the sequence in a fresh profile.

| Phase | Procedure |
|---|---|
| `idle_1` | Sample one loaded idle page. |
| `idle_10`, `idle_20` | Sample at ten and twenty loaded idle pages. |
| `switch` | Start sampling, then cycle through ten loaded tabs, one per second. |
| `after_close` | Close ten loaded tabs and sample once settled. Compare with the earlier ten-tab sample. |
| `split_before`, `split_active`, `split_after` | In a fresh run, load the CSS and JS animation pages. Sample both tabs in single-pane mode, then use the tab context menu to split and select the other tab, then sample after exiting Split View. Compare `Drawn`, `Copy`, and `Set` in the timing log. |
| `peek_before`, `peek_cycles`, `peek_after` | In a fresh run, open `links.html`. Shift-click its link to open Peek and press Escape to dismiss. Sample before opening Peek, during five open/close cycles of two seconds each (use `--samples 20`), and after dismissal and settling. |

CSV rows keep Antheos separate from each descendant. Identify Ladybird helpers by the
command column. RSS includes shared resident mappings, so summing helper RSS can
double-count memory. `ps_cpu_percent` is the OS's reported CPU estimate, which may
reflect usage outside the sampling interval. The sampler observes child processes
while they remain descendants of Antheos.

On Linux, add `--linux-memory-detail` to append private resident memory
(`Private_Clean + Private_Dirty`) and proportional set size (PSS, which apportions
shared pages). An unreadable or exited process leaves these fields blank, not zero.
Use the Antheos row on its own for UI-process memory; use the sum of PSS across the
process tree for the browser workload, only when every process was readable.
On macOS, record physical footprint separately from RSS. Do not compare it
directly to Linux private resident memory or Windows private working set.

For before/after idle comparisons, use the same release build settings, OS, display,
window size and profile setup. Measure a fresh New Tab and one loaded local idle
fixture separately. Let each settle for ten seconds, then sample 60 times at one-second
intervals. Repeat at least three times. Pair the memory result with warm-launch and
tab-switch timings from the same machine, so lower idle memory does not hide a slower
first frame after idle.

The `[perf surfaces]` lines record visible and hidden engine views and the RGBA payload
of their latest Rune frames. They appear on view lifecycle and visibility commands and
when frame dimensions change. Counts cover live engine views, including Peek views,
and exclude lazy tabs that have yet to open a view. Payload bytes exclude thumbnail
cache, allocator overhead, Rune atlases, GPU textures and Ladybird-owned buffers.
Compare these counters with the corresponding RSS samples to investigate which
memory changes track frame retention.

### Hidden-frame eviction

Antheos keeps the two most recently hidden full-resolution frames. Older hidden views
keep a full-page fallback with a maximum side of 160 pixels, and switching back shows
the page's current frame again at once. In a development build, set
`ANTHEOS_EVICT_HIDDEN_FRAMES=0` for a baseline run with eviction disabled.

Run the same sequence in both modes with fresh profiles and `ANTHEOS_PERF=1`. Confirm the
number of live views in the log before comparing RSS. Add `fallback_rgba_bytes` to
the full-resolution payload when accounting for all Rune page images. With eviction
enabled, `EvictFrame` measures copying and downsampling a hidden frame and
`RestoreFrame` measures the engine's attempt to restore it on activation. Neither
timing includes UI input dispatch or presentation. Use contrasting pages during rapid
switching to check for blank frames and confirm both Split View panes and Peek still
paint and dismiss.
