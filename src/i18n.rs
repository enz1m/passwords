use enzui_core::localization::{
    self, Arguments, Catalog, CatalogBuilder, Locale, Localizer, Value,
};
use std::sync::LazyLock;

const CATALOGS: [(&str, &str); 11] = [
    ("en-US", include_str!("../assets/locales/en-US.ftl")),
    ("ar", include_str!("../assets/locales/ar.ftl")),
    ("de", include_str!("../assets/locales/de.ftl")),
    ("es", include_str!("../assets/locales/es.ftl")),
    ("fr", include_str!("../assets/locales/fr.ftl")),
    ("hu", include_str!("../assets/locales/hu.ftl")),
    ("it", include_str!("../assets/locales/it.ftl")),
    ("nl", include_str!("../assets/locales/nl.ftl")),
    ("pl", include_str!("../assets/locales/pl.ftl")),
    ("pt-BR", include_str!("../assets/locales/pt-BR.ftl")),
    ("sv", include_str!("../assets/locales/sv.ftl")),
];

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    let mut catalog = CatalogBuilder::new();
    for (locale, source) in CATALOGS {
        catalog
            .add_resource(locale, source)
            .expect("valid embedded Passwords catalog");
    }
    catalog.build()
});

pub(crate) fn from_environment() -> Localizer {
    Localizer::new(
        CATALOG.clone(),
        localization::preferred_locales(),
        Locale::default(),
    )
}

pub(crate) fn tr(source: &str) -> String {
    let key = match source {
        "Passwords" => "passwords-app-name",
        "enzim-passwords [--light | --dark] [--version | --check]\nOpen the native manager. Import and export are available only through the UI." => {
            "passwords-cli-help"
        }
        "Passwords · internal TOTP check passed · no bus, vault or files accessed" => {
            "passwords-cli-check"
        }
        "Unsupported option. No files or records accepted on the command line." => {
            "passwords-cli-unsupported"
        }
        "Passwords needs a graphical session. No vault accessed." => "passwords-cli-no-display",
        "Unable to protect this process. No vault accessed." => "passwords-cli-no-dump",
        "Passwords stopped unexpectedly." => "passwords-cli-panic",
        "Check the private settings directory or close another Passwords window." => {
            "passwords-cli-settings"
        }
        "Add an item" => "passwords-add-item",
        "Share login" => "passwords-share-login",
        "New login" => "passwords-new-login",
        "Edit login" => "passwords-edit-login",
        "New key" => "passwords-new-key",
        "Edit key" => "passwords-edit-key",
        "New secure note" => "passwords-new-note",
        "Edit secure note" => "passwords-edit-note",
        "New authenticator" => "passwords-new-authenticator",
        "Edit authenticator" => "passwords-edit-authenticator",
        "Settings" => "passwords-settings",
        "App PIN" => "passwords-app-pin",
        "Backup" => "passwords-backup",
        "Import" => "passwords-import",
        "Item" => "passwords-item",
        "Delete item" => "passwords-delete-item",
        "Back" => "passwords-back",
        "Refresh shared logins" => "passwords-refresh-shared",
        "Settings, import and backup" => "passwords-settings-tools",
        "Lock now (Ctrl+L)" => "passwords-lock-now",
        "Share a separate copy?" => "passwords-share-copy-title",
        "Copy the website, title, account and password to the shared Login store. Codes stay private. The original stays separate, so later changes to it won’t sync." => {
            "passwords-share-copy-description"
        }
        "The default Enzim Browser profile can use the shared login without the app PIN." => {
            "passwords-share-copy-browser"
        }
        "Create shared copy" => "passwords-create-shared-copy",
        "Cancel" => "passwords-cancel",
        "Delete this item?" => "passwords-delete-title",
        "Removes this login from Passwords and the linked browser. This cannot be undone." => {
            "passwords-delete-shared"
        }
        "The item, including any verification key, will be removed from Login. This can’t be undone." => {
            "passwords-delete-private"
        }
        "Delete" => "passwords-delete",
        "Settings unavailable" => "passwords-settings-unavailable",
        "Check the private settings folder. No records were requested." => {
            "passwords-settings-unavailable-advice"
        }
        "Welcome back" => "passwords-welcome-back",
        "Enter your app PIN to open Passwords." => "passwords-enter-pin-open",
        "Passwords is locked" => "passwords-locked",
        "Open your Login keyring. Other apps with keyring access may also read these items." => {
            "passwords-locked-advice"
        }
        "Open" => "passwords-open",
        "Unlock with desktop" => "passwords-unlock-desktop",
        "Try again" => "passwords-try-again",
        "Open Login" => "passwords-open-login",
        "Your Login keyring" => "passwords-your-login-keyring",
        "Your private items" => "passwords-your-private-items",
        "Save passwords, keys, notes and verification codes in the Login keyring." => {
            "passwords-empty-description"
        }
        "Import a file" => "passwords-import-file",
        "Search items" => "passwords-search-items",
        "All items" => "passwords-all-items",
        "Results" => "passwords-results",
        "New" => "passwords-new",
        "No matching items. Try a title, account or website." => "passwords-no-matches",
        "What are you saving?" => "passwords-saving-prompt",
        "Website login" => "passwords-website-login",
        "Shared with Enzim Browser" => "passwords-shared-with-browser",
        "Shared logins unavailable. Refresh from the main list." => {
            "passwords-shared-unavailable-refresh"
        }
        "Private login" => "passwords-private-login",
        "Only in Passwords · optional code" => "passwords-private-login-description",
        "Login" => "passwords-login",
        "Website, password and optional code" => "passwords-login-description",
        "Key" => "passwords-key",
        "API token or software license" => "passwords-key-description",
        "Secure note" => "passwords-secure-note",
        "Private text across multiple lines" => "passwords-note-description",
        "Authenticator" => "passwords-authenticator",
        "Time-based verification codes" => "passwords-authenticator-description",
        "Title" => "passwords-title",
        "Give it a name" => "passwords-title-hint",
        "Website · saves the HTTPS origin" => "passwords-website-origin",
        "Reference" => "passwords-reference",
        "Account" => "passwords-account",
        "Optional" => "passwords-optional",
        "Key or token" => "passwords-key-or-token",
        "Password" => "passwords-password",
        "Generate password" => "passwords-generate-password",
        "Generate replacement" => "passwords-generate-replacement",
        "Note · visible while editing" => "passwords-note-editing",
        "Hide note" => "passwords-hide-note",
        "The editor shows your note while you type." => "passwords-note-editor-hint",
        "Note hidden" => "passwords-note-hidden",
        "Write note" => "passwords-write-note",
        "Reveal to edit" => "passwords-reveal-to-edit",
        "Shared with the default Enzim Browser profile. The app PIN doesn’t block Browser. Keep codes in Authenticator." => {
            "passwords-shared-editor-note"
        }
        "Setup key" => "passwords-setup-key",
        "Verification key · optional" => "passwords-verification-key-optional",
        "A code kept with its login is not a separate factor. Keep recovery codes elsewhere." => {
            "passwords-code-hint"
        }
        "Save shared login" => "passwords-save-shared-login",
        "Save to Login" => "passwords-save-to-login",
        "Note" => "passwords-note",
        "Hide" => "passwords-hide",
        "Reveal" => "passwords-reveal",
        "Copy for 30 seconds" => "passwords-copy-30",
        "Reopen this item." => "passwords-reopen-item",
        "Shared · Enzim Browser" => "passwords-shared-browser",
        "Edit" => "passwords-edit",
        "Website" => "passwords-website",
        "Copy account" => "passwords-copy-account",
        "Verification code" => "passwords-verification-code",
        "Show or hide code" => "passwords-show-hide-code",
        "Copy code" => "passwords-copy-code",
        "Edits and deletion apply in both apps. The app PIN does not block Browser." => {
            "passwords-shared-edit-note"
        }
        "Share a separate copy…" => "passwords-share-copy-action",
        "Login keyring" => "passwords-login-keyring",
        "The desktop controls access and encryption at rest. Use a password-protected Login collection." => {
            "passwords-login-keyring-description"
        }
        "On · change or remove" => "passwords-pin-on",
        "Off · add a privacy gate" => "passwords-pin-off",
        "Encrypted backup or login CSV" => "passwords-import-description",
        "Encrypted backup" => "passwords-encrypted-backup",
        "Private items only · .enzpw" => "passwords-backup-description",
        "Privacy" => "passwords-privacy",
        "Locks after 2 minutes idle. Reveals hide on focus loss. Secure copies expire after 30 seconds, but other apps can retain them." => {
            "passwords-privacy-description"
        }
        "Shared website logins work in the linked default browser profile. The app PIN doesn’t block Browser. Backups include private items only." => {
            "passwords-privacy-shared"
        }
        "Only private items are available on this desktop." => "passwords-privacy-private",
        "Remove app PIN?" => "passwords-remove-pin-title",
        "Change app PIN" => "passwords-change-pin",
        "Set an app PIN" => "passwords-set-pin",
        "Only locks this app’s screen. It does not encrypt the vault or block an authorized browser from using shared website logins." => {
            "passwords-pin-screen-only"
        }
        "Current PIN" => "passwords-current-pin",
        "Remove PIN" => "passwords-remove-pin",
        "New PIN" => "passwords-new-pin",
        "6 to 12 digits" => "passwords-pin-digits",
        "Confirm PIN" => "passwords-confirm-pin",
        "Save PIN" => "passwords-save-pin",
        "Save encrypted backup?" => "passwords-save-backup-title",
        "Keep the separate backup password safe. Neither your system login nor the app PIN can recover it." => {
            "passwords-backup-password-warning"
        }
        "Choose a new file…" => "passwords-choose-new-file",
        "Private items only. Shared logins are excluded. Use a separate password of 14 or more characters. It cannot be recovered." => {
            "passwords-export-description"
        }
        "Backup password" => "passwords-backup-password",
        "Confirm password" => "passwords-confirm-password",
        "Review backup" => "passwords-review-backup",
        "Review import" => "passwords-review-import",
        "Add to Login" => "passwords-add-to-login",
        "Import logins" => "passwords-import-logins",
        "Restore a backup" => "passwords-restore-backup",
        "CSV contains plaintext passwords. Other apps can read the file. Import only a file you selected and trust. Supported columns: name, url, username, password. Use public HTTPS origins, without query strings." => {
            "passwords-csv-warning"
        }
        "No notes or TOTP secrets in CSV. Keep the original private and remove it when you no longer need it." => {
            "passwords-csv-note"
        }
        "Enter the original backup password. Nothing is saved before your review." => {
            "passwords-restore-description"
        }
        "Preview items" => "passwords-preview-items",
        "Website sharing unavailable on this desktop." => "passwords-web-sharing-unavailable",
        "Reload shared logins first." => "passwords-reload-shared-first",
        "Saving shared login…" => "passwords-saving-shared",
        "Refreshing shared logins…" => "passwords-refreshing-shared",
        "Opening Login…" => "passwords-opening-login",
        "Saving to Login…" => "passwords-saving-login",
        "Shared logins updated." => "passwords-shared-updated",
        "Saved to Login." => "passwords-saved-login",
        "App PIN updated." => "passwords-pin-updated",
        "App PIN removed." => "passwords-pin-removed",
        "Encrypted backup saved." => "passwords-backup-saved",
        "Copied for up to 30 seconds. Other apps may retain a copy." => "passwords-copied-30",
        "Secure clipboard unavailable. Nothing was sent to a plain clipboard." => {
            "passwords-clipboard-unavailable"
        }
        "Enter 6 to 12 digits." => "passwords-enter-digits",
        "Checking PIN…" => "passwords-checking-pin",
        "PIN check unavailable." => "passwords-pin-check-unavailable",
        "Enter matching PINs of 6 to 12 digits." => "passwords-matching-pins",
        "Can't save private settings." => "passwords-settings-save-failed",
        "Wait for the next code." => "passwords-wait-next-code",
        "Copying securely…" => "passwords-copying-securely",
        "Checking file…" => "passwords-checking-file",
        "Couldn't read this file." => "passwords-file-read-failed",
        "Choose the same password twice." => "passwords-same-backup-password",
        "Choosing a backup file…" => "passwords-choosing-backup",
        "Encryption unavailable." => "passwords-encryption-unavailable",
        "Too long. Use a shorter value." => "passwords-too-long",
        "Generated a 32-character password." => "passwords-generated",
        "Reload shared logins from the list first." => "passwords-reload-shared-list",
        "Choose a file…" => "passwords-choose-file",
        "Use matching passwords of at least 14 characters." => {
            "passwords-matching-backup-passwords"
        }
        "No private items to back up. Shared logins are not included." => {
            "passwords-no-private-backup"
        }
        "Updating PIN…" => "passwords-updating-pin",
        "This isn't a valid Passwords document." => "passwords-invalid-document",
        "Secure randomness unavailable." => "passwords-randomness-unavailable",
        "Use a full HTTPS address, without credentials, query or fragment." => {
            "passwords-invalid-origin"
        }
        "Enter a title up to 96 bytes and an account up to 160 bytes." => {
            "passwords-title-account-limits"
        }
        "Check the website origin." => "passwords-check-origin",
        "Enter an HTTPS origin, e.g. https://example.org." => "passwords-enter-origin",
        "Enter a note of up to 16 KiB." => "passwords-note-limit",
        "Add the TOTP setup key." => "passwords-add-totp-key",
        "Enter a password or key up to 4 KiB without line breaks." => "passwords-secret-limit",
        "Only Passwords v1 documents up to 500 items are supported." => "passwords-document-limit",
        "This item already exists. Edit it instead." => "passwords-item-exists",
        "This vault exceeds the 512 KiB limit." => "passwords-vault-limit",
        "Nothing new to import. Existing items were left alone." => "passwords-nothing-new",
        "Import would exceed 500 items." => "passwords-import-limit",
        "Use a Base32 setup key or otpauth://totp URI. Supported: SHA1/256/512, 6/8 digits, 30/60 s." => {
            "passwords-invalid-totp"
        }
        "Keyring unavailable" => "passwords-keyring-unavailable",
        "Login is locked" => "passwords-login-locked",
        "Access not granted" => "passwords-access-denied",
        "Unsupported keyring" => "passwords-unsupported-keyring",
        "Vault changed" => "passwords-vault-changed",
        "Can't open this vault" => "passwords-vault-open-failed",
        "The keyring didn't reply" => "passwords-keyring-no-reply",
        "Sign in to an enzimOS session with oo7, then try again. No local copy was opened." => {
            "passwords-keyring-missing-advice"
        }
        "Use the desktop prompt to unlock Login. Passwords never asks for your system password." => {
            "passwords-keyring-locked-advice"
        }
        "The request was cancelled or denied. No alternative storage is used." => {
            "passwords-keyring-denied-advice"
        }
        "An existing Login collection and an encrypted Secret Service session are required." => {
            "passwords-keyring-unsupported-advice"
        }
        "Reload to check the latest saved version. Conflicting records are never merged silently." => {
            "passwords-keyring-conflict-advice"
        }
        "Unexpected item or data format. Nothing will be replaced. Check your keyring before continuing." => {
            "passwords-keyring-damaged-advice"
        }
        "Reopen to verify the latest saved state before trying another change." => {
            "passwords-keyring-timeout-advice"
        }
        "Wrong backup password, unsupported file or damaged backup." => "passwords-invalid-backup",
        "Use UTF-8 CSV: name,url,username,password. One login per line." => "passwords-invalid-csv",
        "Choose a small local file you own. Links and special files are refused." => {
            "passwords-read-file-advice"
        }
        "Choose a new .enzpw filename in a writable folder. Nothing is overwritten." => {
            "passwords-write-file-advice"
        }
        "Use at least 14 characters for the backup password." => "passwords-backup-password-length",
        "The file was written, but a disk flush couldn't be confirmed." => {
            "passwords-flush-unconfirmed"
        }
        "File chooser unavailable. Check your desktop portal." => {
            "passwords-file-chooser-unavailable"
        }
        "Passwords backup" => "passwords-backup-filter",
        "Save encrypted backup" => "passwords-save-encrypted-backup",
        "Review a backup or login CSV" => "passwords-review-backup-csv",
        "Login CSV" => "passwords-login-csv",
        "File selection cancelled." => "passwords-selection-cancelled",
        "Review at most 500 login rows at once." => "passwords-csv-row-limit",
        "CSV must contain only logins. Remove note and TOTP data before importing." => {
            "passwords-csv-logins-only"
        }
        "Private settings unavailable. Check directory permissions and close other instances." => {
            "passwords-private-settings-unavailable"
        }
        "PIN not accepted. Five failed attempts pause access for a minute." => {
            "passwords-pin-not-accepted"
        }
        "Couldn't derive a safe key." => "passwords-key-derivation-failed",
        "Too many attempts. Wait a minute and try again." => "passwords-too-many-attempts",
        "Use 6 to 12 digits." => "passwords-use-digits",
        "Shared logins need an unlocked oo7 Login collection and encrypted access. No fallback was used." => {
            "passwords-web-unavailable"
        }
        "Unexpected website-login document. No automatic repair was attempted." => {
            "passwords-web-invalid"
        }
        "Shared logins changed. Reopen Passwords before continuing." => "passwords-web-stale",
        "Shared logins are busy or unavailable. Reopen to verify the saved version." => {
            "passwords-web-busy"
        }
        "Use a website title, account and single-line password (title 96 bytes, account 160, password 4096)." => {
            "passwords-web-field-limits"
        }
        "Shared logins require an exact HTTPS origin." => "passwords-web-exact-origin",
        "The same website and account already exist in Passwords. Edit that login instead." => {
            "passwords-web-duplicate"
        }
        "Shared website logins exceed 512 KiB." => "passwords-web-limit",
        "Only a website login without an attached code can be shared." => {
            "passwords-share-code-excluded"
        }
        other => return other.to_owned(),
    };
    let translated = localization::text(key);
    if translated == key {
        source.to_owned()
    } else {
        translated
    }
}

pub(crate) fn format(key: &str, values: &[(&str, Value<'_>)]) -> String {
    let mut arguments = Arguments::new();
    for (name, value) in values {
        arguments.set(*name, value.clone());
    }
    localization::text_with(key, &arguments)
}

pub(crate) fn seconds(value: u64) -> String {
    format("passwords-code-seconds", &[("seconds", Value::from(value))])
}

pub(crate) fn code_details(algorithm: &str, digits: u32, period: u64) -> String {
    format(
        "passwords-code-details",
        &[
            ("algorithm", Value::from(algorithm)),
            ("digits", Value::from(u64::from(digits))),
            ("period", Value::from(period)),
        ],
    )
}

pub(crate) fn import_summary(added: usize, skipped: usize) -> String {
    format(
        "passwords-import-summary",
        &[
            ("added", Value::from(added as u64)),
            ("skipped", Value::from(skipped as u64)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn messages(source: &str) -> BTreeSet<&str> {
        source
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with([' ', '#']))
            .filter_map(|line| line.split_once('=').map(|(key, _)| key.trim()))
            .collect()
    }

    fn arguments(source: &str) -> BTreeSet<&str> {
        let mut values = BTreeSet::new();
        let mut rest = source;
        while let Some((_, tail)) = rest.split_once('{') {
            let tail = tail.trim_start();
            rest = tail;
            let Some(name) = tail.strip_prefix('$') else {
                continue;
            };
            let name = name
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .next()
                .unwrap_or_default();
            values.insert(name);
        }
        values
    }

    #[test]
    fn catalogs_cover_english_and_resolve_every_message() {
        let english = messages(CATALOGS[0].1);
        let expected_arguments = arguments(CATALOGS[0].1);
        assert_eq!(english.len(), 238);
        for (locale, source) in CATALOGS {
            assert_eq!(messages(source), english, "{locale} message coverage");
            assert_eq!(arguments(source), expected_arguments, "{locale} arguments");
            let localizer = Localizer::new(
                CATALOG.clone(),
                vec![locale.parse().unwrap()],
                Locale::default(),
            );
            for message in &english {
                let mut arguments = Arguments::new();
                for (name, value) in [
                    ("algorithm", Value::from("SHA1")),
                    ("site", Value::from("https://example.org")),
                ] {
                    arguments.set(name, value);
                }
                for (name, value) in [
                    ("count", 1_u64),
                    ("added", 2),
                    ("skipped", 3),
                    ("digits", 6),
                    ("period", 30),
                    ("seconds", 30),
                ] {
                    if expected_arguments.contains(name) {
                        arguments.set(name, Value::from(value));
                    }
                }
                let resolved = localizer.resolve(message, Some(&arguments));
                assert!(
                    resolved.errors.is_empty(),
                    "{locale}/{message}: {:?}",
                    resolved.errors
                );
                assert_eq!(
                    resolved.locale.as_deref(),
                    Some(locale),
                    "{locale}/{message}"
                );
                assert_ne!(resolved.value, *message, "{locale}/{message}");
            }
        }
    }

    #[test]
    fn german_scope_resolves_text_and_plural_arguments() {
        let german = Localizer::new(
            CATALOG.clone(),
            vec!["de-DE".parse().unwrap()],
            Locale::default(),
        );
        german.scope(|| {
            assert_eq!(tr("Settings"), "Einstellungen");
            assert_eq!(
                format("passwords-item-count", &[("count", 2_u64.into())]),
                "2"
            );
            assert_eq!(seconds(30).replace(['\u{2068}', '\u{2069}'], ""), "30  s");
            assert!(
                code_details("SHA1", 6, 30)
                    .replace(['\u{2068}', '\u{2069}'], "")
                    .contains("6 Ziffern")
            );
            assert!(
                import_summary(1, 2)
                    .replace(['\u{2068}', '\u{2069}'], "")
                    .contains("1 neues Element")
            );
            assert_eq!(
                tr(crate::model::FORMAT),
                "Dies ist kein gültiges Passwörter-Dokument."
            );
            assert_eq!(
                tr("Can't save private settings."),
                "Private Einstellungen können nicht gespeichert werden."
            );
            assert_eq!(
                tr("Couldn't read this file."),
                "Diese Datei konnte nicht gelesen werden."
            );
        });
    }
}
