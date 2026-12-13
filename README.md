# Passwords

Keep logins, verification codes, keys and notes in your desktop Login keyring. Generate passwords, review CSV imports and save encrypted backups of private entries.

## Install

On enzimOS with the enzimOS Flatpak remote configured, run
`flatpak install enzimos org.enzimos.Passwords` and open Passwords.

## Storage

Use a password-protected oo7 Login collection. The optional PIN gates the interface only. Applications with access to the unlocked Secret Service may read items. A private entry stays out of Browser’s shared login list. See the [security model](SECURITY.md) and [website login guide](SHARED-WEBSITE-LOGINS.md).

## Development

Use the pinned Rust toolchain, pkg-config, Wayland, xkbcommon and fontconfig development packages. Run `cargo test --locked` and `cargo run --locked -- --check`. The latter runs a TOTP test without opening the keyring. For interactive checks use a disposable desktop account with an isolated Login keyring.

## License

[MIT](LICENSE)
