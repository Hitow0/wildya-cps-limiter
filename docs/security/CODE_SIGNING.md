# Code signing policy

> En français : comment les versions de Wildya CPS Limiter sont construites et signées, par qui, et ce que le programme envoie sur le réseau. Cette page est demandée par SignPath Foundation, d'où l'anglais.

Wildya CPS Limiter is a free, open source Windows application (GPL-3.0-only) that keeps a player's mouse clicks under the clicks-per-second limit of the Wildya Network Minecraft server. It only lets a real click through or drops it: it never delays, replays or adds a click, and it does not touch the game's memory or files ([README](../../README.md)).

## Status

An application to [SignPath Foundation](https://signpath.org) for free code signing was sent on 13 December 2026 and is awaiting an answer. Until it is accepted, releases are not Authenticode-signed and Windows SmartScreen warns on first launch; pre-releases may ship unsigned, version 1.0.0 will not.

Once accepted, this page and every release page will carry: *Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).*

## What is signed

| File | Signed |
| --- | --- |
| `wcl-desktop.exe`, the application, installed by the setup and shipped alone in the portable archive | Yes |
| `Wildya.CPS.Limiter_<version>_x64-setup.exe`, the NSIS installer | Yes |
| The uninstaller and the NSIS plugins generated inside the installer | No: they are written while the installer is compiled, after the application is signed |

Every signed file carries the product name `Wildya CPS Limiter` and the version of the release.

## How a release is built and signed

1. A maintainer pushes a `vX.Y.Z` tag. Only GitHub Actions builds release files, from the tagged commit of this repository ([release workflow](../../.github/workflows/release.yml), [build workflow](../../.github/workflows/build.yml)); nothing is built or signed on a personal computer.
2. The workflow builds the application, uploads it as a GitHub Actions artifact and submits it to SignPath, which verifies that it comes from this repository's workflow before signing.
3. The workflow packages the signed application into the installer and submits the installer the same way.
4. An approver reviews and approves each signing request in SignPath. Nothing is signed without that manual approval.
5. The release is published as a draft; the maintainer checks the files after download (checksums, signatures, install, update, uninstall) before publishing it ([RELEASE.md](../deployment/RELEASE.md)).

Updates are also signed separately with a minisign key that only the release workflow can use; the application refuses an update that does not match it.

## Team roles

| Role | Members |
| --- | --- |
| Committers and reviewers | [Hitow0](https://github.com/Hitow0) |
| Approvers | [Hitow0](https://github.com/Hitow0) |

Changes reach `develop` and `main` through pull requests only. A pull request from anyone outside the team is reviewed by a committer before it is merged. Team members use multi-factor authentication on GitHub and on SignPath.

## Privacy policy

The program sends nothing about its user, their clicks or their computer: no telemetry, no analytics, no crash reports.

Its only network request is the update check. It downloads `latest.json` from this repository's GitHub releases 30 seconds after start, then every 6 hours, and when the user clicks « Vérifier les mises à jour ». GitHub sees the IP address and the user agent of that request, as for any download ([GitHub General Privacy Statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement)). The automatic check can be turned off in the settings (« Rechercher les mises à jour »). An update is downloaded from the same GitHub release.

If Microsoft WebView2 is missing (rare on Windows 10, always present on Windows 11), the installer downloads it from Microsoft.

## System changes

- The installer installs for the current Windows user only, without administrator rights, in `%LOCALAPPDATA%\Wildya CPS Limiter`, and adds a Start menu shortcut.
- Settings are stored in `%APPDATA%\Wildya\CPS Limiter`.
- Start with Windows is off by default; when the user turns it on, the application adds itself to the current user's `Run` registry key, and removes itself when it is turned off.
- The uninstaller, in Windows Settings › Apps, removes the application, its shortcut and its `Run` entry. It keeps the settings, so that a reinstall finds them.
- The application installs no service and no driver, and asks for no administrator rights.
