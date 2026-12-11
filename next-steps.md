# Antheos implementation handoff

The first two milestones are in the repository. Milestone 1 established the independent application, profile and release namespaces. Milestone 2 refined the native interface, added window-local tab search, removed decorative features and measured the UI-only shell. Milestone 3 covers engine security, privacy, credential storage and the first verified Apple Silicon release.

The inherited baseline is commit `d0b1a594`. The Ladybird submodule is pinned to `9cda49ded7e7a5f6608670e077c1b66bade04508`. Keep both identifiers when comparing results. Antheos currently carries workspace version `0.1.0-alpha.7` as a source-build version. No Antheos release artifact has been published.

## Milestone 1 status

| Area | Implemented in Antheos | Remaining evidence or work |
| --- | --- | --- |
| Browser identity | Renamed the Rust packages and workspace paths, binary, `./antheos` CLI, Python tooling, application strings, CMake targets, C ABI, build switches, and internal `antheos://` routes. The native UI framework remains in-repo. | Recheck installed app launch, default-browser registration, external protocol callbacks, version text, and every platform artifact. |
| Local data | Gave the browser independent macOS Application Support paths, Linux XDG paths, environment overrides, and a separate development profile. The engine receives the Antheos profile explicitly. Added an Antheos Keychain service name for Ladybird's macOS platform passkeys through a staged patch. | Verify side-by-side with the source browser and standalone Ladybird. Exercise profile, Keychain, saved download, config and private-session boundaries with a packaged build. |
| Packaging and updates | Updated macOS bundle metadata and Linux desktop IDs to `io.github.aniruddhapisolkar.Antheos`, with distinct development and updater-fixture IDs. Moved release names, installers, GitHub Release links and Sparkle/TUF destinations to this repository. Kept public updates opt-in. Removed the upstream landing-site dispatch and funding configuration. Sparkle packaging and startup now require the exact Antheos feed for the release channel. | Publish Antheos-specific trust roots and Pages metadata only after verification. Run signing, install, relaunch and update smoke tests on native targets. |
| Brand and new tab | Added the original Antheos mark to About, Linux launcher and macOS icon sources. Removed the old brand kit, installer artwork and browser screenshots. The native New Tab page shows the Antheos wordmark and an accessible control that opens the shared search and address editor. It has no feed or suggested content. | Milestone 2 captured the new design with the Linux renderer. Native macOS icon compilation and window verification are pending. |
| Documentation and provenance | Rewrote the README and installation guide, renamed live developer commands, updated `AGENTS.md`, and documented distribution and profile behavior. Preserved GPL-3.0-only, third-party notices, trademark and provenance records, and version history. | Finish the security, performance, release and development guides against an Antheos artifact. |
| Inherited feature set | Kept the native tab, bookmarking, history, download, privacy, WebAuthn, memory and session infrastructure. Removed the inherited page-translation actions, UI, state, bridge hooks and Apple Translation linkage, which could request downloadable language models. | Milestone 2 removed Passport and the decorative window grain. Validate the inherited engine-backed workflows on the Apple Silicon release build. |

### Branding inventory

Run `git grep -i -n elaris` and `git ls-files | rg -i elaris` when reviewing the tree. The first sweep covers the active application, build and release source. The remaining upstream references are in the README attribution, trademark and vendor provenance, historical benchmark data and notes, release notes, design decisions, extension archives and security audit evidence. No runtime product strings were intentionally retained. Remove obsolete historical material from the active tree during the final branding sweep where Git history already preserves it. Preserve legally required credits and provenance, and keep original measurement labels on any retained upstream baseline artifacts. Review binary assets separately because a text search cannot read graphics.

### Baseline size

Summed tracked blob sizes at the inherited baseline and after the identity commit, excluding Git history and the Ladybird submodule checkout. The tracked source and assets went from 110,434,549 to 93,563,875 bytes, a decrease of 16,870,674 bytes. Almost all of the reduction came from replaced branding and removed screenshots. Installed application size, compressed DMG size and runtime performance require measurements on matched full-browser builds.

### Repository and runtime map

| Path | Responsibility |
| --- | --- |
| `src/app/`, `src/browser/`, `src/tab.rs` | Native window and tab state, application actions, navigation, and view lifecycle |
| `src/ui/`, `crates/antheos-ui*/` | Browser views, accessible controls, theme tokens, native rendering and the underlying Rune-derived framework |
| `src/engine/`, `src/ladybird/`, `bridge/` | Engine-thread command and event channels, Rust FFI, native bridge, generated IPC and staged patches |
| `crates/antheos-core/`, `src/storage/` | Profiles, settings, permissions, routes, sessions, bookmarks and history |
| `crates/antheos-updater/`, `packaging/`, `tools/antheos_cli/` | Release bundles, platform signing and verification, authenticated updates, installers and developer commands |
| `vendor/ladybird` | Pinned upstream engine and helper processes. Bridge integration patches compile from staged files. |

The browser shares one Ladybird application and engine thread across its tabs. Privileged window and application state is owned by Antheos, and Ladybird manages web-content processes and related helpers. Cross-thread events are keyed by tab ID. History storage runs behind its own worker. Changing the engine pin should be a focused change with patch applicability, bridge build, smoke tests and release traceability.

### Milestone 1 verification

| Check | Result |
| --- | --- |
| Locked Cargo metadata, CI-package rustfmt, Cargo check and Clippy with warnings denied | Passed on Linux x86_64 with the pinned Rust toolchain. The default build exercises the native UI and application logic without the full Ladybird integration. |
| `cargo test --locked` | 899 passed and 2 ignored on Linux x86_64. The test link used the host's installed xkbcommon runtime library. |
| Python contributor and packaging suite | 143 tests ran with 1 skipped and no failures. This includes the regression check that refuses foreign or wrong-channel Sparkle appcasts. |
| TUF and publication fixtures | 26 passed with the pinned TUF and securesystemslib dependencies. |
| Performance tooling tests | 13 frame-capture tests and 6 native benchmark-tool tests passed. These test the tooling. No browser benchmark was run. |
| Developer CLI, UI source check, C++ formatting and C header syntax | Passed. All 11 current Ladybird patches apply cleanly at the checked-out pin. |
| Additional Linux UI lint ratchet | The Linux run reported 320 `unwrap_used` diagnostics in `antheos-ui` against a checked-in limit of 293. A baseline-to-current source scan found identical `unwrap`, `expect` and `todo` call counts in the renamed framework sources. CI runs this ratchet on macOS. Retest there before changing the threshold. |
| Native engine, browser screenshots and release artifacts | Full engine compilation, platform Keychain and sandbox behavior, real-site smoke tests, Apple Silicon icon compilation, macOS signing and notarization, release downloads and updater relaunch are pending. |

### What the security audit establishes so far

These are source observations and inherited evidence. They are release investigation inputs.

| Control | Current basis | Antheos verification still needed |
| --- | --- | --- |
| Process isolation and IPC | The pin launches engine helpers. Host FFI ownership and thread checks, typed IPC and existing native smoke tests provide starting points. | Verify live sandbox and site/process selection on both platforms. Audit semantic authorization on privileged IPC. Verify sandbox switches and build-time settings in the actual release. |
| Network and trust | Ladybird owns TLS, HSTS, cookie/storage handling, subresource requests and security errors. The bridge provides native permission and external URL surfaces. | Verify HTTPS-first policy, redirects and downgrade behavior, TLS and certificate UI, mixed content, cookies and partitioning, download and file handling, and displayed origins. |
| Privacy | Private views are scoped in the application and engine. The repository has content filtering, a per-site panel, local history suggestions, clear-data controls and tests for private state. The bridge carries a crash-reporting suppression patch. | Record the actual defaults and automatic network requests on first run, idle, private mode, list refresh and update. Verify worker and cache isolation, permission overrides, stderr, diagnostics and last-private-window teardown. |
| Credentials | The existing WebAuthn prompts are still present. The Antheos Keychain namespace patch applies to the pinned source. | Verify actual passkey isolation, Keychain and Touch ID. Build the separate site-password manager in Milestone 3. |
| Updates | Sparkle and TUF are release options gated by build configuration and repository policy. No production keys were added or deployed. | Generate Antheos-specific keys and metadata. Test a signed update, rejection of invalid artifacts and rollback-resistant behavior, with isolated fixtures first. |

Read [the inherited readiness audit](docs/public-beta-readiness.md) and [engine maintenance procedure](docs/ladybird-security-maintenance.md) alongside the pin. Older audit findings are hypotheses to re-evaluate at the current pin. Passkey data, permission decisions, update state and private data belong to different trust boundaries.

## Milestone 2 — native experience, feature reduction and measurements

| Area | Implemented and verified | Remaining native evidence |
| --- | --- | --- |
| Chrome and native pages | The milestone introduced warm chrome and a purple accent. The follow-up below replaced the defaults with grayscale. The default sidebar is 236 points wide, and selected rows share an accent outline across both tab layouts. New profiles default to opaque chrome. Existing explicit appearance settings, sidebar widths and macOS glass remain supported. The New Tab and empty-window surfaces share a search entry and original mark. [Interface captures](docs/ui-design.md#milestone-2-captures) | Recheck both layouts, native title bars and menus, icon compilation, accessibility, translucency and real display performance on macOS. The Linux captures include wide and compact viewports and both appearances. |
| Tab search and workflows | The sidebar and toolbar expose Search Open Tabs. Command+Shift+A or Control+Shift+A opens it from either layout. Ranking matches the current window's titles and URLs. The scoped editor handles keyboard selection, cancellation and empty results without issuing browsing-history searches. Both layouts have a regression test from text entry to tab activation. The Rust suite exercises existing session, private windows, drag and collapse, bookmarks, history, downloads, find, permissions and native UI logic. | Run the same actions with engine-backed pages, multiple real windows and native keyboard and accessibility services. Exercise authentication, fullscreen media, crash recovery and DevTools with local and representative sites. |
| Simplification | Removed Passport, its bundled stamps, profile writes, export dialogs and background UI polling. Existing Passport files survive a launch. Removed decorative window grain and its settings. Existing grain keys are ignored and preserved during other configuration writes. Peek, split panes and advanced settings with active browsing or accessibility uses are still available. Workspace package dependencies were kept stable. | Keep extensions deferred. Confirm installed assets and runtime feature flags on a full release. A reader mode needs a supported hosted-view extraction path at the engine pin. |
| Performance | The benchmark now runs interleaved comparisons against the Milestone 1 executable on the same machine with isolated fresh and reopened profiles. It records raw timings and executable sizes. Passport loading is gone from the startup trace. Scoped tab and command searches bypass bookmark and history result construction. [Method and results](benchmarks/README.md#milestone-2-shell-comparison) | Measure cold and warm native startup, tab creation and switching, omnibox latency, scroll frame time, per-process CPU/GPU and memory, battery, installed size and DMG size on matched Apple Silicon builds. Use the existing Swift and many-tabs benchmarks, and compare Safari and Chrome only where the scenario matches. |
| Profiling and retention | Kept the engine pin, renderer lifecycle and session format in place while reducing startup work and shipped art. Existing memory saver and frame eviction remain available. | Use the native profile to guide further frame, storage and background-tab changes. Verify crash and session restore before changing discard policy. Compare LTO, stripping, bundle sizes and retained debug symbols using the same release inputs. |

### Milestone 2 verification

- Linux x86_64 passed 867 Rust tests with 1 ignored. The contributor and packaging suite ran 143 tests with 1 skipped and no failures. Clippy with warnings denied passed for the default build, and all 11 Ladybird patches still apply to the pin.
- The built UI-only shell rendered the vertical and horizontal layouts in light, dark and compact configurations. The foot of the sidebar and the toolbar lead to the same tab search. A scripted run picked an existing History tab through this search. Native macOS accessibility and site-backed workflows still need verification.
- The stripped Linux UI-only executable shrank by 4,492,104 bytes. Tracked app assets fell from 7,130,360 to 1,816 bytes after removing the Passport artwork. Fresh shell first-poll median was 417.01 ms versus 417.92 ms at Milestone 1. The first offscreen frame took longer with the new default home. See the [full measurements](benchmarks/README.md#milestone-2-shell-comparison).

### Grayscale and footprint follow-up

- Fresh profiles use a gray accent and grayscale chrome in both system appearances. Focus,
  selection, dialogs, settings sketches, build badges, launcher artwork and Dock progress use
  neutral shades. The color picker starts at gray. Existing configured accents and backgrounds
  still apply. [Design and captures](docs/ui-design.md)
- New Tab and About draw the mark through the native monochrome icon path. The browser build
  drops the general-purpose SVG rasterizer and UI Kit's optional syntax highlighter. The app's
  unused direct PNG dependency was removed. Release builds strip static symbols, and the
  package icons use grayscale. [Release build settings](docs/release.md#executable-symbols)
- Removed 34 historical files totaling 13,124,765 bytes, including completed animation plans,
  extension research, outdated UI screenshots and diagnostic captures. Relevant docs link
  to the evidence in the previous commit. The live benchmark HTML fixture remains in use.
  After adding the new captures, the tracked checkout is about 12.5 MiB smaller.
- With Rust 1.98.0, `CARGO_PROFILE_DEV_DEBUG=0` and `strip -s` applied to both Linux x86_64
  UI-only builds, the executable fell from 82,151,680 to 80,704,640 bytes. The reduction was
  1,447,040 bytes (1.76%) against commit `d79a95ed`.
- The default Linux x86_64 UI-only Cargo graph decreased from 315 to 300 package entries,
  counting unique name/version entries in `cargo tree -e normal -p antheos`. Ladybird
  and the active UI, graphics and platform libraries are still required by the full browser.
- Linux passed locked Cargo metadata, formatting, check, Clippy with warnings denied, and
  867 Rust tests with 1 ignored. The contributor and packaging suite passed 142 tests with
  1 skipped. Three UI-only captures checked grayscale in both appearances and both tab layouts.
  A separate capture confirmed a saved purple accent still renders.
- Verify the packaged browser's appearance, icon compilation, download progress badge and
  executable stripping on Apple Silicon. Measure the full installed bundle and signed DMG
  on that target.

## Milestone 3 — implementation and release status

The source now includes the threat model, privacy inventory, defensive fixes, a
manual Keychain preview, and commit-specific distribution gates. Native release
verification and the browser-to-engine credential integration remain open.

| Area | Implemented | Still required |
| --- | --- | --- |
| Origin and UI authority | Shared HTTP(S) origin normalization uses WHATWG URL parsing. Site-control events use the tab, session mode and origin displayed by the panel. Superseded panels cannot apply permissions or autoplay to a replacement page. Connection details distinguish HTTP, HTTPS address and unavailable status. | Record signed-build sandbox and site isolation evidence. Verify TLS errors, redirects, mixed content, HTTPS upgrade behavior, local-file boundaries, download handling, and device prompts on native fixtures. |
| Privacy | Removed hidden bookmark page loads. Regular open tabs still contribute titles and icons. Private windows remain outside ordinary bookmark enrichment, history and sessions. Security details show the content-blocking setting. | Run native filter, storage, cookie and worker isolation scenarios and clear-data flows. Capture automatic traffic and confirm destination, trigger, and fields for each request. |
| Credentials | Opt-in local vault implements manual save, search, edit, delete, reuse detection, generation, and bounded JSON import/export. Operations request fresh device-owner authentication. The vault excludes private and headless sessions. | Test real Keychain and biometric/fallback authentication in a signed Mac build. Add an engine-backed credential-form contract with browser-owned frame and document identity before enabling automatic capture or autofill. |
| Distribution | Public tags require recorded approval for the candidate commit. Linux packaging runs separately, and the exact approved commit controls Linux publication. Wrote a private reporting policy and reviewed update provenance instructions. | Verify reporting is enabled in GitHub administration. Build, sign, notarize, staple and install the exact Apple Silicon DMG. Record runtime and compatibility results, bundle size and performance. Publish only after the corresponding gates pass. |

[Threat model](docs/threat-model.md) · [Network activity](docs/network-activity.md) ·
[Password vault preview](docs/password-vault-preview.md) · [Release procedure](docs/release.md)

### Milestone 3 verification

- Linux x86_64 passed 868 default Rust tests with 1 ignored. The preview adds
  3 isolated vault tests, all passing. Locked metadata, formatting, Cargo check,
  Clippy with warnings denied, and the UI source check passed.
- The contributor and packaging suite ran 144 tests with 1 skipped and no
  failures. The modified workflow YAML and shell scripts parsed, and all 11
  Ladybird patches apply to the recorded pin.
- An Apple Silicon Rust cross-check passed with the password preview enabled.
  This used a Linux cross-compiler and the Rust target, without linking or
  running an Apple Silicon application. No DMG or signed update was published.
- The default Linux shell gained two dependency-graph entries for the URL parser.
  With both UI-only builds stripped, the shell went from 80,704,640 to 80,766,464
  bytes. Three interleaved runs per build and profile on software Vulkan gave
  first-poll medians of 426.39 → 431.00 ms for fresh profiles and
  398.44 → 423.97 ms for reopened profiles, relative to `90243a88`. These
  small samples do not establish a native startup trend.

### Milestone 3 acceptance criteria

1. **Write the threat model and close security gates.** Give engine helpers the minimum privileges and document broker boundaries. Verify actual sandbox and site isolation under native packaging. Keep OS processes, privileged UI, internal routes, downloads and local files separated from page content. Review FFI entry points, lifetime ownership, Rust `unsafe`, generated IPC message handling and authority for origin, frame and session identifiers. Verify HTTPS-first, cert errors, mixed content, cookie behavior, redirect and origin display, parseable external protocols, download safety and permissions. Evaluate a privacy-preserving phishing and malware reputation mechanism. Use negative and fuzz tests at the input-validation boundaries. If the current engine cannot meet the release gates, document the blocker and evaluate a mature alternative with its compatibility, security and licensing costs. Keep the checked-in pin explicit through that decision.
2. **Prove the default privacy model.** Test filter updates, tracking protection, third-party cookies, storage partitioning, browser fingerprints, site exceptions and clear-data flows against fixtures and representative sites. Show accurate status in the site panel. Verify that private windows avoid normal history, suggestions, permissions persistence and credentials. Verify the documented behavior of files a user explicitly saves. Record every automatic network call, its trigger, destination, purpose and transmitted fields. Start with filter list downloads and authenticated updates, then capture DNS, certificate-related traffic and background engine requests. Keep telemetry and mandatory cloud services out.
3. **Build the password manager.** Put the vault in the trusted browser process with macOS Keychain protection, explicit authentication for reveal and export, OS-backed biometrics where available, idle locking, secure password generation, and audited crypto wherever additional storage is needed. Expose save, find, edit, remove, duplicate and reuse detection, and documented import/export. Keep exports explicit and access-restricted and omit cloud sync. Drive autofill from browser-verified canonical frame and top-level identities, including redirects, frame changes and private windows. Exercise stale context, different origins and unauthorized embeds in regression tests. Verify that passwords, key material and sensitive metadata stay out of logs, analytics, crash attachments, renderer-accessible state and update traffic. Clear sensitive memory where practical. Match the native settings and list design.
4. **Publish a tested Apple Silicon build.** Provision pinned native tools and protected signing environments. Run source checks, CMake bridge tests, Rust checks, application and accessibility tests, representative website tests, and private and update smoke tests. Use the actual signed app for authentication, downloads, media, complex sites, repeated reopen, permissions and vault testing. Assemble the full browser with its engine helpers and resources. Verify ARM64 for the main executable and bundled Mach-O dependencies, then codesign, notarize and staple the Apple Silicon DMG. Publish a verified pre-release through this repo's GitHub Releases with checksums, source, licenses and `BUILD-INFO.txt`. Release Linux artifacts only after their separate runtime gates pass. Skip Intel and universal macOS packages.
5. **Document the release in the repository.** Record privacy and security status, compatibility issues, deferred features, performance and size before/after, tests and evidence links, changes removed, commit IDs and sign/notarize/publish status. Add a private vulnerability reporting route and ownership, engine/advisory and dependency update cadence, and instructions to check verified build provenance. Follow [release procedures](docs/release.md) and [update publication](docs/update-publication.md). Keep the README and project status tied to evidence from the shipped artifact.
