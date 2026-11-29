# Chapter 20　Releases

Previous: [Three languages and the examples](19-i18n.md) · Next: [Coda](21-coda.md)

Every update of the Android app must be signed with the same key. Why would a new signing key force everyone to take their seat again?

## One key, two meanings

Android lets a new version replace an installed one only if both are signed with the same key. With a new key, the new version will not install; the old one must be uninstalled first.

Uninstalling deletes the app's data, and with it the device key (chapter 5). Without its device key the phone is no longer you: the seating chart holds the old key. Anyone without a second device would have to ask the host for a new invitation.

So the key that signs the installation package in effect guards everyone's seat. It is kept outside the repository (locally in `~/.config/teahouse/android.jks`, in CI as GitHub secrets), and every Android package, nightly or built locally, is signed with it. Its certificate fingerprint:

```text
7b4848838eec36757c71729c215d40aac53f3cb8b6363ab74aae727f089e8294
```

## Close reading

<!-- from .github/workflows/app.yml -->
```sh
          CERT=$("$BT/apksigner" verify --print-certs teahouse-arm64.apk | sed -n 's/.*certificate SHA-256 digest: //p' | head -n1)
          echo "certificate SHA-256: $CERT"
          if [ "$CERT" != "$EXPECTED_CERT" ]; then
            echo "::error::signed with the wrong key (got $CERT, expected $EXPECTED_CERT)"; exit 1
```

**What it does**: after building the Android package, CI reads its signing certificate's fingerprint and compares it with the one written into the workflow. If they differ, the job fails and the package is not published to nightly.

**Why it is written this way**: the most dangerous case is not "cannot sign" but "signed with the wrong key": the secrets deleted by mistake, a script helpfully generating a temporary key. Such a package installs and works, until a user finds the update will not install, uninstalls the old version and loses their seat. So CI fails outright without the two secrets, never generates a key, and checks the fingerprint every time.

## Version numbers and codenames

Teahouse uses semantic versioning, `major.minor.patch`:

| Changed | Bump |
|---|---|
| Fixes only | Patch: 0.1.0 → 0.1.1 |
| Features; old rooms and clients keep working | Minor: 0.1.1 → 0.2.0 |
| Incompatible: old clients cannot reach a new relay, or the repository layout or chart format changed | Major |

In 0.x, a minor version may also break compatibility, but the release notes must say so and tell people whether to upgrade the relay first. Interface, engine and relay share one version number.

Each generation has a codename, a kind of tea, written in Latin letters only: this one is **Anji** (安吉白茶), and the app icon is one bud with two leaves.

The single source of version and codename is `app/package.json`:

<!-- from app/package.json -->
```json
  "version": "0.1.0",
  "codename": "Anji",
```

When the version changes, the `version` in `Cargo.toml`, `app/src-tauri/Cargo.toml` and `app/src-tauri/tauri.conf.json` changes with it.

## Two kinds of release

| | nightly | Official release |
|---|---|---|
| When | Every merge into `main`; CI builds automatically | A tag `v0.1.0` |
| File names | Never change: `teahouse-android-arm64.apk`, `teahouse-windows-x64-setup.exe`, `teahouse-engine-cli-windows-x64.exe`, `teahouse-relay-linux-x86_64.tar.gz` | With version and codename: `teahouse-0.1.0-anji-arm64.apk` |
| Links | The download links in the README always point to them | One page per version |

Nightly file names never change, so the download links in the README and in this book always work.

The order of upgrading: **relay first, then everyone installs the new client.** Tell everyone: install over the old version, never uninstall.

## Not yet

Official releases are not automated: CI publishes only nightly, and a tag triggers no build. Before the first official release (`v0.1.0`), `app.yml` needs a job "build on tag, name by version, upload".

## Exercise

Download the nightly `teahouse-android-arm64.apk`; on a computer with the Android SDK:

```sh
apksigner verify --print-certs teahouse-android-arm64.apk
```

**Result**: the line `certificate SHA-256 digest` shows the string above, `7b4848…8294`.

## Summary

**In a word**: the same key.

**In a sentence**: the key that signs the packages guards everyone's seat, so it never changes and is checked every time.

**In a paragraph**: Android accepts only updates signed with the same key, and uninstalling takes the device key with it (premise). So every Android package is signed with the same key kept outside the repository, and CI fails without it or with the wrong one; the version has one source; nightly file names are fixed, official ones carry version and codename (design). So an update is always an install over the old version, and nobody loses a seat by upgrading; "relay first, then clients" keeps old and new able to talk (consequence).

**New words**: signing key · certificate fingerprint · install over · semantic versioning (SemVer) · codename · nightly
