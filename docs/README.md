# Antheos documentation

| I want to… | Start here |
| --- | --- |
| Install a build | [Install Antheos](install.md) |
| Change settings or shortcuts | [Configuration](configuration.md) |
| Add filters or check supported rule syntax | [Content blocking](content-blocking.md) |
| Build or run from source | [Development setup](../SETUP.md) |
| Contribute a change | [Contributing](../CONTRIBUTING.md) |
| Build or test the native engine | [Ladybird bridge](../bridge/README.md) |
| Package or publish a release | [Release procedure](release.md), [macOS signing](macos-signing.md), [update publication setup](update-publication.md) |
| Report a vulnerability | [Private reporting](../SECURITY.md) |
| Check public beta gates | [Public beta readiness](public-beta-readiness.md) |

## How Antheos works

- [Architecture](architecture.md): code map, browser threads, and local storage.
- [UI design and checks](ui-design.md): layout, controls, and graphical verification.
- [Threat model](threat-model.md), [network activity](network-activity.md), and [password vault preview](password-vault-preview.md).
- [Private browsing](private-browsing.md) and [downloads](downloads.md): behavior, boundaries, and tests.
- [Passkeys](passkeys.md): what works today, Apple's entitlement requirement, and open work.
- [Multiple windows](multi-window.md) and [live tab transfers](live-tab-transfer.md): ownership, restoration, and platform limits.
- [Antheos UI](AntheosUI.md): the in-repo UI framework, its Rune provenance and upstream patch adoption.
- [Simpler Antheos UI API plan](antheos-ui-api-plan.md): a component-first application API with automatic theming and semantics.
- [Architecture decisions](adr/): why major structural choices were made.
- [Benchmarks](../benchmarks/README.md), [webview performance](performance/webview.md), and [memory audit](performance/memory-audit.md): methods, results, and limits.

## Historical notes

- [Archived WebExtensions research](https://github.com/aniruddhapisolkar/Antheos/blob/d79a95ed87b15345783aa3518f552ed5541ece57/docs/archive/webextensions/README.md): historical compatibility notes for future Ladybird native integration.
- [Ladybird embedding research](ladybird-embedding.md): initial design and investigation, not the current build guide.
- [Quality audit](quality-audit.md): earlier findings and verification results.
- [0.1.0-alpha.2](release-notes/0.1.0-alpha.2.md), [0.1.0-alpha.1](release-notes/0.1.0-alpha.1.md): release-specific notes. See [Install Antheos](install.md) for current package instructions.
