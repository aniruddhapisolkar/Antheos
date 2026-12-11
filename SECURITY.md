# Antheos security policy

Antheos is an experimental browser. The current Ladybird pin and the artifact checks
that gate distribution are recorded in the [threat model](docs/threat-model.md)
and the [release gate register](docs/public-beta-readiness.md).

## Report a vulnerability

Use the repository's [private vulnerability reporting form](https://github.com/aniruddhapisolkar/Antheos/security/advisories/new).
Include the Antheos commit or version, Ladybird revision, operating system, expected
behavior and observed impact. Remove passwords, cookies, authentication headers,
personal URLs and profile data from attachments. If the form is unavailable, use
a private contact channel you already have with the repository owner. Keep
vulnerability details out of public issues and pull requests.

The repository maintainers own triage, affected-version mapping, coordination
with Ladybird, and release decisions. Report engine-only findings through
[Ladybird's private reporting channel](https://github.com/LadybirdBrowser/ladybird/security/advisories/new).
For the review schedule, fix verification and release response, see
[Ladybird security maintenance](docs/ladybird-security-maintenance.md).

Before opening public distribution, verify the private form is enabled and
that the responsible maintainers receive its notifications.
