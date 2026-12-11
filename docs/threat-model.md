# Antheos threat model

This review applies to the Ladybird gitlink at
[`9cda49ded7e7a5f6608670e077c1b66bade04508`](https://github.com/LadybirdBrowser/ladybird/blob/9cda49ded7e7a5f6608670e077c1b66bade04508/SECURITY.md)
with Antheos's staged bridge patches. Treat process separation, sandbox policy,
and trust decisions as separate controls. The pin's security policy describes
ongoing work to treat all requests from a compromised WebContent process as
untrusted. The full browser remains gated on native evidence.

## Assets and authority

| Boundary | Assets and authority | Controls and evidence |
| --- | --- | --- |
| Browser UI and profile | Visible address, trusted prompts, history, permissions, tabs, bookmarks and download records | Native routes render in Antheos. Rust controls persistence, ownership and UI events. Site-control edits carry the tab, mode and canonical origin displayed at click time. The browser rejects stale edits. |
| Antheos ↔ Ladybird bridge | View IDs, lifecycle, callbacks, local file paths, surfaces and browser-authorized operations | The Rust engine thread owns the native bridge. Review FFI input bounds, borrowed buffers, returned ownership, callback lifetime and handling after view closure. C ABI and patch tests belong to the pinned build. |
| WebContent ↔ host and helpers | Document authority, cookie and storage keys, files, downloads, device permissions and media | Derive authority from browser-owned connection, document, frame and session records. Confirm process custody on each platform. Review a command's authorization separately from its type and routing ID. |
| Regular ↔ private browsing | History, suggestions, session restore, permission overrides, file artifacts, workers and caches | Antheos keeps private history and tabs out of ordinary writes. The bridge resets the ending private session and its RequestServers. Explicitly saved downloads persist. Worker, cache and TLS cleanup require package tests. |
| Password preview ↔ WebContent | Saved passwords, usernames, origins and authentication | Manual operations use the platform credential store and device-owner authentication. Renderer IPC carries no vault records or operations. Private windows and headless runs cannot use the vault. |
| Release and updates | Executables, signing credentials, metadata keys and rollback state | Protected signing environment, ARM64 package checks, notarization, authenticated update metadata, and commit-specific release decisions. Verify the exact artifact installed by users. |

Consider remote content, cross-origin embeds, compromised content helpers,
unexpected IPC ordering, and unsigned or stale update artifacts. A compromised
OS or an authorized process with debugger access to Antheos can read in-process
data and falls outside the protection of this application-level design.

## Release evidence

| Gate | Evidence in Antheos source and tests | Required native acceptance |
| --- | --- | --- |
| Sandbox, site isolation and IPC | Pin policy reviewed and staged patches checked. Host actions are scoped to the displayed site. | Inspect effective helper restrictions and site allocation in the signed build, confirm browser-side authorization for privileged operations, and resolve or accept explicitly documented engine limitations before public distribution. |
| Transport and reputation | The Site Control Centre distinguishes HTTP addresses, HTTPS addresses and unavailable status. Load errors do not display a success indicator. No integrated phishing or malware reputation service. | Verify HTTPS upgrade behavior, redirect origin, certificate error UI, mixed content, cookies and download handling on local fixtures. Evaluate on-device reputation lists by coverage, update integrity and network disclosure before adopting one. |
| Privacy | Rust tests cover history, suggestions, session persistence, permission edits and private tab boundaries. Displaying bookmarks no longer issues background page loads. | Capture first-run and idle traffic. Exercise default and changed filters, cookie and storage partitioning, exceptions, private generations, workers, download teardown and clear-data flows in the packaged browser. |
| Passwords | Preview tests exercise the data format, duplicate and reuse detection, canceled writes, export permissions and file collision handling. | Verify Keychain and device-owner authentication in a signed Mac build, including failed authentication, lock timeouts, system prompts, and diagnostics. Keep autofill gated on trusted form and document identities. |
| Packaging and compatibility | Release workflows stage signed macOS and separately validated Linux files. | Install the signed, notarized ARM64 DMG on a supported Mac. Exercise site sign-in, media, accessibility, default-browser setup, repeated reopening and update verification. Record installed size, DMG size and the matched performance results. |

Run the documented native fixtures and attach the tested commit, engine pin, OS,
commands, expected results and observed outcomes to the gate register. Keep
private evidence with the maintainers when it contains sensitive data. See
[release evidence requirements](public-beta-readiness.md) and the
[network inventory](network-activity.md).
