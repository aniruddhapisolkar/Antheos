# Browser network activity

This is a source inventory for Antheos and its pinned engine. A packet capture
from the signed first-run and idle scenarios is required for release evidence.
The UI-only build does not start Ladybird.

| Trigger | Destination | Data and purpose |
| --- | --- | --- |
| Navigation, including restored web pages | Requested URLs and their embedded resources, including redirects | Normal browser request headers and cookies as governed by Ladybird, user-provided form data when submitted, and network addressing. Restored pages can contact sites before the user types an address. |
| Address bar search submission | Selected search provider, Google by default | The submitted query replaces the search URL placeholder. Typed suggestions are generated locally. |
| Startup or daily filter refresh | Enabled list providers. The default lists use `https://easylist.to/easylist/easylist.txt` and `https://easylist.to/easylist/easyprivacy.txt`. | Ladybird sends a GET with its user agent, with browser credentials omitted. A provider can see request headers and the network address. A user-added subscription can contact its configured provider and permitted redirect targets. |
| Published build with configured automatic updates | Approved macOS appcast or Linux update metadata feed, then authenticated package locations as applicable | Channel and architecture select the feed. Update transports can expose request headers, network address and the requested versioned metadata or artifact. Alpha source builds have no production update path by default. |
| Network resolution and certificate validation | Configured DNS path and certificate infrastructure used by the engine or system | Hostnames and certificate-related requests can be transmitted through the applicable engine and system paths. Exact resolvers, certificate fetches and their triggers remain part of the native capture. |
| User-requested passkey ceremony | The site handling sign-in and, for phone-based flows, Ladybird's selected transport | WebAuthn behavior depends on the authenticator and transport. Capture destinations with a disposable account and record them in the candidate evidence. |

Bookmarks use details from regular pages already opened by the user. The
bookmark list, native password vault, local history search and settings search
have no independent network fetch. No Antheos account or telemetry service is
configured. The bridge disables Ladybird's crash and compatibility reporting.

For the verification run, use an isolated profile and record a fresh launch,
idle with no pages, browsing, a restored session, private mode, filter refresh,
and updater activity. Attribute connections to Antheos, its helpers or the OS.
Keep credentials, searches and personal URLs out of the published evidence.
