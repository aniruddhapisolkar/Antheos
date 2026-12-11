# Install Antheos

Antheos is currently built from source. The first release target is Apple Silicon macOS.
The project's [GitHub Releases](https://github.com/aniruddhapisolkar/Antheos/releases)
page is the distribution location for future Antheos builds.

Follow [development setup](../SETUP.md) to run the full browser. On Linux,
`./antheos bundle` creates a local prefix tree with the browser, engine helpers,
desktop entry, and icons. See the [release procedure](release.md) for packaging and
verification commands. Automatic update publication requires Antheos-specific
signing keys and [repository setup](update-publication.md).

Antheos creates its own profile on first launch. You can import bookmarks through
Settings. Profile configuration and session data are kept under the
[Antheos data directories](configuration.md), with a separate development profile
for debug builds.
