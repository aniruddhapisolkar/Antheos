# Antheos

<img src="assets/brand-kit/logo/logo-color.svg" width="72" alt="">

Antheos is an experimental desktop browser built in Rust with a native interface
and the Ladybird engine. It is designed around fast, focused browsing and local
control. There are no built-in AI features.

The current source includes a unified address bar, collapsible vertical tabs,
horizontal tabs, bookmarks, history, downloads, session restore, private
windows, per-site permissions, and content blocking. Antheos is at an early
development stage. Browser-level security, website compatibility, and native
release packaging still need validation. The source includes an opt-in manual
Keychain vault preview.

## Build from source

Apple Silicon macOS is the initial release target. Linux remains available for
development. See [development setup](SETUP.md) for platform prerequisites.

```sh
git clone https://github.com/aniruddhapisolkar/Antheos.git
cd Antheos
./antheos setup --run
```

For interface development, use `./antheos setup --ui --run`. This starts the
native shell without loading websites. See [installation](docs/install.md) for
distribution status.

## Project documentation

- [Native interface and screenshots](docs/ui-design.md)
- [Architecture](docs/architecture.md) and [configuration](docs/configuration.md)
- [Private browsing](docs/private-browsing.md) and [content blocking](docs/content-blocking.md)
- [Security and private reporting](SECURITY.md), [threat model](docs/threat-model.md), and [network activity](docs/network-activity.md)
- [Password vault preview](docs/password-vault-preview.md)
- [Engine security maintenance](docs/ladybird-security-maintenance.md) and [release process](docs/release.md)
- [Milestone status and next steps](next-steps.md)

## License

Antheos is licensed under [GPL-3.0-only](LICENSE). See
[third-party notices](THIRD_PARTY_NOTICES.md) for dependency licenses and provenance.

Antheos was derived from [Elaris](https://github.com/elarisbrowser/elaris).
