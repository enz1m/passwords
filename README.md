# Passwords

Keep logins, verification codes, keys and notes in your desktop Login keyring. Generate passwords, review CSV imports and save encrypted backups of private entries.

[Passwords guide](https://enzim.dev/docs/apps/passwords)

<table>
  <tr>
    <td align="center"><a href="docs/screenshots/window-light.png"><img src="docs/screenshots/window-light.png" width="260" alt="Passwords showing saved items, light"></a><br><sub>Light</sub></td>
    <td align="center"><a href="docs/screenshots/window-dark.png"><img src="docs/screenshots/window-dark.png" width="260" alt="Passwords showing saved items, dark"></a><br><sub>Dark</sub></td>
  </tr>
</table>

Click a screenshot to enlarge. The screenshots show example data.

## Install

On enzimOS with the enzim Apps Flatpak remote configured, run
`flatpak install enzim dev.enzim.Passwords` and open Passwords.

## Storage

Use a password-protected oo7 Login collection. The optional PIN gates the interface only. Applications with access to the unlocked Secret Service may read items. A private entry stays out of Browser’s shared login list. See the [security model](SECURITY.md) and [website login guide](SHARED-WEBSITE-LOGINS.md).

## Development

Use the pinned Rust toolchain, pkg-config, Wayland, xkbcommon and fontconfig development packages. Run `cargo test --locked` and `cargo run --locked -- --check`. The latter runs a TOTP test without opening the keyring. For interactive checks use a disposable desktop account with an isolated Login keyring.

## Community

Questions, ideas or something to show? Join the [enzimOS forum](https://forum.enzim.dev).

## License

[MIT](LICENSE)
