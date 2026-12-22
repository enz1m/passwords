# Security boundary

**This implementation has not received an independent security audit.** Use only synthetic records until the installed
provider, portal, compositor, desktop lock and recovery behavior have been
verified on a disposable enzimOS account. This document describes what is and
is not protected.

## Login, not an extra local key file

The enzimOS package integrates oo7 0.7.3 and pam_oo7. A normal password login can
start oo7 and unlock Login. Fingerprint and automatic login are conditional:
enrollment, consent, supported hardware and policy matter. A password reset
without the previous password can leave a keyring locked. This application
does not install, reconfigure or start a private substitute. A service request
can use the desktop's ordinary D-Bus activation policy.

The client requests only oo7's encrypted Secret Service session, reads
the existing default alias, and requires the oo7 Login object path. The Flatpak uses direct Secret Service access, without per-app portal isolation. No profile-private browser
record, other collection, portal fallback, session collection or passwordless
app keyring is created or inspected. The private search uses both fixed attributes:

    application = dev.enzim.Passwords
    schema      = dev.enzim.Passwords.document.v1
    label       = Passwords · private records

An additional xdg:content-type is accepted only if application/octet-stream,
as used by oo7 for a blob. Extra fields or a mismatched label are rejected.
These identifiers, file sizes and timestamps are NOT private. They never contain
the user's per-entry names, sites, logins or secrets. One versioned JSON document
travels as the secret, with only these allowlisted fields per entry: kind, id,
name, account, site, value and otp. IDs are 128-bit random. Bounds: 500 items,
512 KiB encoded document, 96-byte title, 160-byte account, 4096-byte single-line
secret, 16 KiB note, 1536-byte OTP input. No local plaintext vault or local
encryption-key share is written.

The Login provider, NOT the app PIN, controls protection at rest. Generic Secret
Service cannot attest that the provider, collection, file encryption or user
session is trustworthy. oo7 supports unencrypted passwordless keyrings; use a
password-protected Login collection. An encrypted bus session is not provider
authentication, a sandbox, or isolation from another authorized same-user app.
A changed provider can supply other records. Local malware is outside this model.

Create requires an empty matching namespace; update targets the checked item.
The app checks a revision digest before and after writing and holds an exclusive
per-user app instance lock. Secret Service has no compare-and-swap: simultaneous
external changes are not safe, and a timeout or closing during an already sent
write may mean the operation completed. Reopen to verify. Keep an encrypted
backup. Delete rewrites the logical document; no disk erasure is promised.

## Session, clipboard and PIN

The default is no PIN. With one configured, validation precedes any vault load.
An Argon2id v19 verifier (64 MiB, t=3, p=4, random 16-byte salt, 32-byte output,
constant-time comparison) and five-attempt/60-second pause are stored via
atomic temporary-file replacement with a private settings directory (0700)
and file (0600). The PIN is a local UI deterrent, not an additional encryption
factor. Same-account access, changing the clock, guessing offline or removing
the verifier can defeat it. Never reuse the desktop or backup password.
A damaged verifier blocks opening; there is no built-in reset or recovery key.

Explicit lock, two minutes of inactivity, and portal screensaver/session-end
notifications when available clear app state. An unsaved item is the exception:
it stays in process memory, hidden behind the lock screen, and returns after
unlocking. It is never written to disk. Linux CLOCK_BOOTTIME includes time
asleep. There is no guarantee of a signal before every short suspend. Focus loss
masks a reveal; it does not lock the entire UI. The app does not continuously
monitor the underlying collection; a separately issued keyring lock may leave
already loaded data in memory until app lock or the next vault operation.
Lock manually before leaving a session.

Primary app-owned secrets use zeroizing buffers where practical. The application
disables ordinary process dumps before interactive startup. This cannot erase
every allocation, widget history, swap page, renderer cache, screenshot or
clipboard. An explicitly visible note or revealed value can be read by display
and accessibility tools. Dedicated copy buttons request the sensitive Wayland
clipboard with a history exclusion hint, 30-second source lifetime and a
two-second reply budget. There is no ordinary clipboard fallback. A write already
started can still succeed after a timeout. A recipient may retain copied data.
Normal editing shortcuts on visible text can use the ordinary system clipboard.

## Backup v1

A different strong passphrase is required, minimum 14 non-padding characters
after trimming, maximum 1024 UTF-8 bytes. Derivation uses the exact entered UTF-8
bytes. Do not reuse a PIN. No recovery if forgotten.

    0..8    ENZPW followed by 01 0D 0A (hex)
    8..24   random Argon2id salt
    24..48  random XChaCha20-Poly1305 nonce
    48..    ciphertext of the v1 document followed by the 16-byte tag

Argon2id parameters are as above. The whole 48-byte header is authenticated as
associated data. There is no attacker-chosen KDF cost. No unencrypted export
or plaintext intermediate file. The encrypted temporary file is synced and
published only to a new filename. An authentic file can still be an old backup.
A selected plaintext CSV is not authenticated and may be retained by its source,
backup system, portal or filesystem. Only the scheme, host and port of each
address are kept. Review new items and skipped rows before accepting. Import is
additive and never replaces existing entries. After an import, Passwords offers
to delete the CSV and does so only if its content is unchanged.

## Enzim Browser

See [paired website logins](SHARED-WEBSITE-LOGINS.md) for the second,
website-only namespace, custody and migration rules. The former 0.1 app and
the public Browser 0.1.37 do not share accounts. Browser's profile-specific
password-document-v1 and remembered local unlock record remain separate.
Neither legacy provider is a source for automatic transfer. The app PIN does
not secure the browser. Browser actions require Browser authorization and the
existing website, page and session checks. This client's TOTP and notes are
not part of the website schema. There is no portable shared-data backup here.

## Desktop acceptance still needed

In disposable, isolated test accounts only: verify normal password sign-in,
alternative sign-in with and without enrollment, provider absent/locked and
denied, desktop prompt cancellation, supported Login alias, encrypted round trip,
restart, changed revision, PIN-before-read, session lock and suspend, secure
Wayland clipboard expiration, keyboard/screen reader behavior and local file
chooser save/restore. Confirm no unintended attributes and test recovery before
any personal use. No personal profile or collection scans.

## Primary references

* [enzimOS project map](https://github.com/enz1m/enzimOS/blob/0ca9cbff94a1e0ca06e241c77e830184ede0ec4f/README.md#L108-L121)
* [Login keyring package](https://github.com/enz1m/enzimos-packages/blob/bd51209726857d0ea52ece8571aeba1b54fc6327/keyring/README.md#L3-L28)
* [PAM authorization and session rules](https://github.com/enz1m/enzimos-packages/blob/bd51209726857d0ea52ece8571aeba1b54fc6327/crates/policy/src/desktop_setup.rs#L22-L41)
* [Encrypted vs. default client](https://github.com/linux-credentials/oo7/blob/5cbd7a60afd8bd73063b98e553d908205cdc14a2/client/src/dbus/service.rs#L49-L105)
* [Login discovery and default alias](https://github.com/linux-credentials/oo7/blob/5cbd7a60afd8bd73063b98e553d908205cdc14a2/server/src/service/discovery.rs#L116-L135)
* [Collection object paths](https://github.com/linux-credentials/oo7/blob/5cbd7a60afd8bd73063b98e553d908205cdc14a2/server/src/collection/mod.rs#L468-L480)
* [Resolve without creating](https://github.com/linux-credentials/oo7/blob/5cbd7a60afd8bd73063b98e553d908205cdc14a2/client/src/dbus/service.rs#L145-L187)
* [Provider-added content type](https://github.com/linux-credentials/oo7/blob/5cbd7a60afd8bd73063b98e553d908205cdc14a2/server/src/collection/mod.rs#L269-L300)
* [Provider storage modes](https://github.com/linux-credentials/oo7/blob/5cbd7a60afd8bd73063b98e553d908205cdc14a2/client/src/file/mod.rs#L21-L55)
* [Secure field semantics](https://github.com/enz1m/enzui/blob/ef391aeff1281bd151aa698daf9c65a54260764b/crates/enzui-widgets/src/secure_field.rs#L1-L13)
* [Sensitive clipboard contract](https://github.com/enz1m/enzui/blob/ef391aeff1281bd151aa698daf9c65a54260764b/crates/enzui-clipboard-runtime/src/lib.rs#L47-L76)
* [Session monitor limits](https://github.com/enz1m/enzui/blob/ef391aeff1281bd151aa698daf9c65a54260764b/crates/enzui-core/src/portal/session_monitor.rs#L136-L157)
* [Browser password settings](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/browser_credentials.rs#L1954-L1968)
* [Providers and Add system keyring](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/browser_credential_accounts.rs#L680-L703)
* [Default save destination](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/browser_credential_accounts.rs#L341-L369)
* [Profile-scoped document](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/credentials/system.rs#L25-L45)
* [Separate desktop-unlock record](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/credentials/desktop.rs#L39-L61)
* [HTTPS origin and container](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/credentials/model.rs#L89-L124)
* [Browser transfer controls](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/browser_credentials.rs#L2270-L2291)
* [Import and backup destinations](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/credentials/router.rs#L651-L673)
* [Plaintext CSV fields](https://github.com/enz1m/enzim-browser/blob/67b9876f37b8ba2f298b8c74e744e6bd1bc8cc15/src/credentials/exchange.rs#L211-L227)
* [Secret Service lookup attributes](https://specifications.freedesktop.org/secret-service-spec/latest/lookup-attributes.html)
* [RFC 6238 test vectors](https://www.rfc-editor.org/rfc/rfc6238.html#appendix-B)
* [RFC 9106 second profile](https://www.rfc-editor.org/rfc/rfc9106.html#section-4)
* [RustCrypto XChaCha20-Poly1305](https://docs.rs/chacha20poly1305/0.10.1/chacha20poly1305/)
