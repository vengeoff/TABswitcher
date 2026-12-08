# Releasing

A release is a tag. Pushing `vMAJOR.MINOR.PATCH` runs `.github/workflows/release.yml`:

1. Builds the Release app on `macos-26` (the runner label must provide Xcode 26 or newer; the log prints the versions) with rustup's stable toolchain and `MACOSX_DEPLOYMENT_TARGET=14.0`, and fails if the Rust library contains objects for a newer macOS.
   `CFBundleShortVersionString` is the tag without `v`, `CFBundleVersion` is the workflow run number.
2. Signs it with Developer ID and the hardened runtime when the signing secrets exist, otherwise ad hoc.
3. Packs `TabSwitcher-<version>.dmg` with `scripts/dmg.sh`, then signs, notarizes and staples the DMG when signed.
4. Generates `appcast.xml` with Sparkle's `generate_appcast` (from the pinned, checksum-verified Sparkle release) when the Sparkle keys exist.
5. Creates the GitHub Release with the DMG, its `.sha256` and, when generated, `appcast.xml`. Unsigned builds get a note on how to open them.
6. Prints the filled Homebrew cask in the log and in the job summary.
7. Calls `.github/workflows/pages.yml`, which deploys `site/` plus the latest release's `appcast.xml` to GitHub Pages. The same workflow runs on every push to `main` that changes `site/`, so a site edit keeps the appcast.

```sh
git tag v0.2.0
git push origin v0.2.0
```

Every secret and variable below is optional. Without them the workflow still publishes an ad hoc signed DMG with the updater turned off.

## One-time setup

### GitHub Pages

- Settings > Pages > Build and deployment > Source: **GitHub Actions**.
- Settings > Environments > `github-pages` > Deployment branches and tags: add a **tag** rule `v*`. The default rule allows only the default branch, so a deploy from a tag is rejected.

The feed URL is derived from the repository: `https://<owner>.github.io/<repo>/appcast.xml`. Each deploy replaces the whole Pages site; `pages.yml` downloads `appcast.xml` from the latest release every time.

### Sparkle update keys

The updater is compiled in only when both halves of the EdDSA key pair are configured. Local builds never have them, so they have no update UI and no network access.

```sh
curl -LO https://github.com/sparkle-project/Sparkle/releases/download/2.10.1/Sparkle-2.10.1.tar.xz
mkdir sparkle && tar -xJf Sparkle-2.10.1.tar.xz -C sparkle
./sparkle/bin/generate_keys                         # creates the key in your login keychain, prints the public key
./sparkle/bin/generate_keys -x sparkle_private_key  # exports the private key to a file
```

- Public key (the base64 string `generate_keys` prints) goes to the repository **variable** `SPARKLE_PUBLIC_KEY`: Settings > Secrets and variables > Actions > Variables.
- Private key (the content of `sparkle_private_key`) goes to the repository **secret** `SPARKLE_ED_PRIVATE_KEY`. Delete the exported file afterwards.

Back up the private key (it stays in your login keychain). If it is lost, installed copies reject every future update and users have to reinstall by hand.

### Developer ID signing and notarization

Needs a paid Apple Developer account. All five secrets must be set, otherwise the build is ad hoc signed.

| Secret | Value |
|---|---|
| `DEVELOPER_ID_P12` | "Developer ID Application" certificate with its private key, exported from Keychain Access as `.p12`, then `base64 -i cert.p12 \| pbcopy` |
| `DEVELOPER_ID_P12_PASSWORD` | the password chosen when exporting the `.p12` |
| `NOTARY_APPLE_ID` | the Apple ID email of the developer account |
| `NOTARY_TEAM_ID` | the 10-character Team ID (developer.apple.com > Membership) |
| `NOTARY_PASSWORD` | an app-specific password from account.apple.com > Sign-In and Security |

The workflow imports the certificate into a temporary keychain, signs Sparkle's helpers and the app with `--options runtime --timestamp`, notarizes the DMG with `xcrun notarytool submit --wait` and staples it.

Auto-updates effectively require Developer ID signing: an ad hoc build changes its cdhash on every release, so macOS resets Input Monitoring and Accessibility after each update.

Do not rename `release.yml`: `CFBundleVersion` is the workflow run number, a rename resets it and breaks Sparkle's version ordering (or switch to a tag-derived build number first).

Local builds are ad hoc signed with the hardened runtime off: with it, library validation refuses the ad hoc signed `Sparkle.framework`.

## Homebrew

The workflow does not push to a tap, because that needs a token with write access to another repository. After a release:

1. Create the repository `<owner>/homebrew-tap` once.
2. Copy the cask from the release run's summary to `Casks/tab-switcher.rb` in it and commit.

Users install with `brew install --cask <owner>/tap/tab-switcher`. The template is `packaging/homebrew/tab-switcher.rb`; the workflow drops `auto_updates true` from builds without the updater, so `brew upgrade` updates them.

To automate it later: create a fine-grained token with Contents read/write on the tap only, store it as a secret, and add a step that commits the filled cask to the tap.

## Testing the packaging locally

```sh
cd app && xcodegen generate
xcodebuild -project TABswitcher.xcodeproj -scheme TABswitcher -configuration Release \
  -destination 'platform=macOS,arch=arm64' -derivedDataPath build build
cd .. && scripts/dmg.sh "app/build/Build/Products/Release/Tab Switcher.app" dist/TabSwitcher.dmg
hdiutil verify dist/TabSwitcher.dmg
```

## Internal names that stay `TABswitcher`

The product is "Tab Switcher", but the bundle id `io.github.tabswitcher.TABswitcher`, the `~/Library/Application Support/TABswitcher` directory, the Rust crate and library names (`tabswitcher-core`, `tabswitcher-mac`, `libtabswitcher`, the UniFFI module) and the Xcode target and scheme keep their old spelling: changing the bundle id or data directory would reset users' macOS permissions and orphan their data, and the rest would only churn files.
