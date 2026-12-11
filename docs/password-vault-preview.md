# macOS password vault preview

An opt-in source build exposes **Settings → Passwords** in regular macOS windows.
Build with `cargo run --locked --features password-vault-preview` on macOS.
Use a disposable profile for the first run and verify the Keychain prompt with
test credentials. The normal release build excludes this feature.

The vault supports manually saving, filtering, editing and removing logins.
Records are keyed by canonical HTTPS origin and username. It rejects duplicate
records and marks reused passwords in the list. The generator uses OS randomness.
Keychain operations run on a worker, and a profile lock covers read-modify-write
operations across windows and processes. Device-owner authentication is requested
for each operation, including reveal and export. macOS determines whether to
offer Touch ID or another accepted method.

The vault locks when you leave Passwords or after two minutes since the last
completed operation. A revealed password is hidden after fifteen seconds or
when the window loses focus. Private windows and headless runs cannot open it.
An export is a plaintext Antheos JSON file with restricted permissions. Choose
a new filename. Imports accept this format, enforce size and record limits and
reject duplicate accounts without replacing saved logins.

The preview has no automatic password capture or autofill. The current bridge
does not expose a browser-verified credential-form identity with frame,
document, origin and submission authority. Adding autofill requires that
contract and tests for redirects, stale contexts, cross-origin frames and
private windows. Native Keychain, authentication, unlock/reveal timing,
and artifact validation remain release gates.
