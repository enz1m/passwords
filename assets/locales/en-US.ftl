passwords-app-name = Passwords
passwords-cli-help = enzim-passwords [--light | --dark] [--version | --check]\nOpen the native manager. Import and export are available only through the UI.
passwords-cli-check = Passwords · internal TOTP check passed · no bus, vault or files accessed
passwords-cli-unsupported = Unsupported option. No files or records accepted on the command line.
passwords-cli-no-display = Passwords needs a graphical session. No vault accessed.
passwords-cli-no-dump = Unable to protect this process. No vault accessed.
passwords-cli-panic = Passwords stopped unexpectedly.
passwords-cli-settings = Check the private settings directory or close another Passwords window.

passwords-add-item = Add an item
passwords-share-login = Share login
passwords-new-login = New login
passwords-edit-login = Edit login
passwords-new-key = New key
passwords-edit-key = Edit key
passwords-new-note = New secure note
passwords-edit-note = Edit secure note
passwords-new-authenticator = New authenticator
passwords-edit-authenticator = Edit authenticator
passwords-settings = Settings
passwords-app-pin = App PIN
passwords-backup = Backup
passwords-import = Import
passwords-item = Item
passwords-delete-item = Delete item
passwords-back = Back
passwords-refresh-shared = Refresh shared logins
passwords-settings-tools = Settings, import and backup
passwords-lock-now = Lock now (Ctrl+L)
passwords-share-copy-title = Share a separate copy?
passwords-share-copy-description = Copy the website, title, account and password to the shared Login store. Codes stay private. The original stays separate, so later changes to it won’t sync.
passwords-share-copy-browser = The default Enzim Browser profile can use the shared login without the app PIN.
passwords-create-shared-copy = Create shared copy
passwords-cancel = Cancel
passwords-delete-title = Delete this item?
passwords-delete-shared = Removes this login from Passwords and the linked browser. This cannot be undone.
passwords-delete-private = The item, including any verification key, will be removed from Login. This can’t be undone.
passwords-delete = Delete
passwords-settings-unavailable = Settings unavailable
passwords-settings-unavailable-advice = Check the private settings folder. No records were requested.
passwords-welcome-back = Welcome back
passwords-enter-pin-open = Enter your app PIN to open Passwords.
passwords-locked = Passwords is locked
passwords-locked-advice = Open your Login keyring. Other apps with keyring access may also read these items.
passwords-open = Open
passwords-unlock-desktop = Unlock with desktop
passwords-try-again = Try again
passwords-open-login = Open Login
passwords-your-login-keyring = Your Login keyring
passwords-your-private-items = Your private items
passwords-empty-description = Save passwords, keys, notes and verification codes in the Login keyring.
passwords-import-file = Import a file
passwords-search-items = Search items
passwords-all-items = All items
passwords-results = Results
passwords-item-count = { $count }
passwords-new = New
passwords-no-matches = No matching items. Try a title, account or website.
passwords-shared-site = Shared · { $site }
passwords-private-site = Private · { $site }
passwords-saving-prompt = What are you saving?
passwords-website-login = Website login
passwords-shared-with-browser = Shared with Enzim Browser
passwords-shared-unavailable-refresh = Shared logins unavailable. Refresh from the main list.
passwords-private-login = Private login
passwords-private-login-description = Only in Passwords · optional code
passwords-login = Login
passwords-login-description = Website, password and optional code
passwords-key = Key
passwords-key-description = API token or software license
passwords-secure-note = Secure note
passwords-note-description = Private text across multiple lines
passwords-authenticator = Authenticator
passwords-authenticator-description = Time-based verification codes
passwords-title = Title
passwords-title-hint = Give it a name
passwords-website-origin = Website · saves the HTTPS origin
passwords-reference = Reference
passwords-account = Account
passwords-optional = Optional
passwords-key-or-token = Key or token
passwords-password = Password
passwords-generate-password = Generate password
passwords-generate-replacement = Generate replacement
passwords-note-editing = Note · visible while editing
passwords-hide-note = Hide note
passwords-note-editor-hint = The editor shows your note while you type.
passwords-note-hidden = Note hidden
passwords-write-note = Write note
passwords-reveal-to-edit = Reveal to edit
passwords-shared-editor-note = Shared with the default Enzim Browser profile. The app PIN doesn’t block Browser. Keep codes in Authenticator.
passwords-setup-key = Setup key
passwords-verification-key-optional = Verification key · optional
passwords-code-hint = A code kept with its login is not a separate factor. Keep recovery codes elsewhere.
passwords-save-shared-login = Save shared login
passwords-save-to-login = Save to Login
passwords-note = Note
passwords-hide = Hide
passwords-reveal = Reveal
passwords-copy-30 = Copy for 30 seconds
passwords-reopen-item = Reopen this item.
passwords-shared-browser = Shared · Enzim Browser
passwords-edit = Edit
passwords-website = Website
passwords-copy-account = Copy account
passwords-verification-code = Verification code
passwords-show-hide-code = Show or hide code
passwords-copy-code = Copy code
passwords-code-seconds = { $seconds }s
passwords-code-details = { $algorithm } · { $digits ->
        [one] { $digits } digit
       *[other] { $digits } digits
    } · { $period ->
        [one] { $period } second
       *[other] { $period } seconds
    }
passwords-shared-edit-note = Edits and deletion apply in both apps. The app PIN does not block Browser.
passwords-share-copy-action = Share a separate copy…
passwords-login-keyring = Login keyring
passwords-login-keyring-description = The desktop controls access and encryption at rest. Use a password-protected Login collection.
passwords-pin-on = On · change or remove
passwords-pin-off = Off · add a privacy gate
passwords-import-description = Encrypted backup or login CSV
passwords-encrypted-backup = Encrypted backup
passwords-backup-description = Private items only · .enzpw
passwords-privacy = Privacy
passwords-privacy-description = Locks after 2 minutes idle. Reveals hide on focus loss. Secure copies expire after 30 seconds, but other apps can retain them.
passwords-privacy-shared = Shared website logins work in the linked default browser profile. The app PIN doesn’t block Browser. Backups include private items only.
passwords-privacy-private = Only private items are available on this desktop.
passwords-remove-pin-title = Remove app PIN?
passwords-change-pin = Change app PIN
passwords-set-pin = Set an app PIN
passwords-pin-screen-only = Only locks this app’s screen. It does not encrypt the vault or block an authorized browser from using shared website logins.
passwords-current-pin = Current PIN
passwords-remove-pin = Remove PIN
passwords-new-pin = New PIN
passwords-pin-digits = 6 to 12 digits
passwords-confirm-pin = Confirm PIN
passwords-save-pin = Save PIN
passwords-save-backup-title = Save encrypted backup?
passwords-backup-includes = { $count ->
        [one] Includes 1 private item, including notes, keys and authenticator seeds. Shared website logins and browser records are excluded.
       *[other] Includes { $count } private items, including notes, keys and authenticator seeds. Shared website logins and browser records are excluded.
    }
passwords-backup-password-warning = Keep the separate backup password safe. Neither your system login nor the app PIN can recover it.
passwords-choose-new-file = Choose a new file…
passwords-export-description = Private items only. Shared logins are excluded. Use a separate password of 14 or more characters. It cannot be recovered.
passwords-backup-password = Backup password
passwords-confirm-password = Confirm password
passwords-review-backup = Review backup
passwords-review-import = Review import
passwords-import-summary = { $added ->
        [one] { $added } new item
       *[other] { $added } new items
    } · { $skipped ->
        [one] { $skipped } skipped item
       *[other] { $skipped } skipped items
    }
    Adds private items only. No existing record is replaced.
passwords-left-saved = Already saved: { $count }
passwords-left-differs = Already saved with another password: { $count }
passwords-left-address = No secure (https) address: { $count }
passwords-left-unusable = Missing or unusable password: { $count }
passwords-left-details = Imported without notes, codes or other details: { $count }
passwords-exported-title = Delete the exported file?
passwords-exported-description = Your logins are saved, but this file still holds your passwords in plain text.
passwords-exported-missed = Rows with something that was not imported: { $count }
passwords-keep-file = Keep file
passwords-delete-file = Delete file
passwords-deleting-file = Deleting the file…
passwords-exported-deleted = The exported file was deleted.
passwords-exported-kept = This file couldn’t be deleted. Delete it in Files.
passwords-add-logins = { $count ->
        [one] Add { $count } login
       *[other] Add { $count } logins
    }
passwords-add-items = { $count ->
        [one] Add { $count } item
       *[other] Add { $count } items
    }
passwords-import-logins = Import logins
passwords-restore-backup = Restore a backup
passwords-csv-exports = Works with password exports from Chrome and Firefox.
passwords-restore-description = Enter the original backup password. Nothing is saved before your review.
passwords-preview-items = Preview items

passwords-web-sharing-unavailable = Website sharing unavailable on this desktop.
passwords-reload-shared-first = Reload shared logins first.
passwords-saving-shared = Saving shared login…
passwords-refreshing-shared = Refreshing shared logins…
passwords-opening-login = Opening Login…
passwords-saving-login = Saving to Login…
passwords-shared-updated = Shared logins updated.
passwords-saved-login = Saved to Login.
passwords-pin-updated = App PIN updated.
passwords-pin-removed = App PIN removed.
passwords-backup-saved = Encrypted backup saved.
passwords-copied-30 = Copied for up to 30 seconds. Other apps may retain a copy.
passwords-clipboard-unavailable = Secure clipboard unavailable. Nothing was sent to a plain clipboard.
passwords-enter-digits = Enter 6 to 12 digits.
passwords-checking-pin = Checking PIN…
passwords-pin-check-unavailable = PIN check unavailable.
passwords-matching-pins = Enter matching PINs of 6 to 12 digits.
passwords-settings-save-failed = Can’t save private settings.
passwords-wait-next-code = Wait for the next code.
passwords-copying-securely = Copying securely…
passwords-checking-file = Checking file…
passwords-file-read-failed = Couldn’t read this file.
passwords-same-backup-password = Choose the same password twice.
passwords-choosing-backup = Choosing a backup file…
passwords-encryption-unavailable = Encryption unavailable.
passwords-too-long = Too long. Use a shorter value.
passwords-generated = Generated a 32-character password.
passwords-reload-shared-list = Reload shared logins from the list first.
passwords-choose-file = Choose a file…
passwords-matching-backup-passwords = Use matching passwords of at least 14 characters.
passwords-no-private-backup = No private items to back up. Shared logins are not included.
passwords-updating-pin = Updating PIN…

passwords-invalid-document = This isn’t a valid Passwords document.
passwords-randomness-unavailable = Secure randomness unavailable.
passwords-invalid-origin = Use a full HTTPS address, without credentials, query or fragment.
passwords-title-account-limits = Enter a title up to 96 bytes and an account up to 160 bytes.
passwords-check-origin = Check the website origin.
passwords-enter-origin = Enter an HTTPS origin, e.g. https://example.org.
passwords-note-limit = Enter a note of up to 16 KiB.
passwords-add-totp-key = Add the TOTP setup key.
passwords-secret-limit = Enter a password or key up to 4 KiB without line breaks.
passwords-document-limit = Only Passwords v1 documents up to 5000 items are supported.
passwords-item-exists = This item already exists. Edit it instead.
passwords-vault-limit = This vault exceeds the 4 MiB limit.
passwords-nothing-new = Nothing new to import. Existing items were left alone.
passwords-import-limit = Import would exceed 5000 items.
passwords-invalid-totp = Use a Base32 setup key or otpauth://totp URI. Supported: SHA1/256/512, 6/8 digits, 30/60 s.

passwords-keyring-unavailable = Keyring unavailable
passwords-login-locked = Login is locked
passwords-access-denied = Access not granted
passwords-unsupported-keyring = Unsupported keyring
passwords-vault-changed = Vault changed
passwords-vault-open-failed = Can’t open this vault
passwords-keyring-no-reply = The keyring didn’t reply
passwords-keyring-missing-advice = Your keyring can't be reached. Sign out and in again, then try again. Nothing was changed.
passwords-keyring-locked-advice = Use the desktop prompt to unlock Login. Passwords never asks for your system password.
passwords-keyring-denied-advice = The request was cancelled or denied. No alternative storage is used.
passwords-keyring-unsupported-advice = An existing encrypted Login keyring is required.
passwords-keyring-conflict-advice = Reload to check the latest saved version. Conflicting records are never merged silently.
passwords-keyring-damaged-advice = Unexpected item or data format. Nothing will be replaced. Check your keyring before continuing.
passwords-keyring-timeout-advice = Reopen to verify the latest saved state before trying another change.

passwords-invalid-backup = Wrong backup password, unsupported file or damaged backup.
passwords-invalid-csv = This isn’t a password export from Chrome or Firefox.
passwords-read-file-advice = Choose a small local file you own. Links and special files are refused.
passwords-write-file-advice = Choose a new .enzpw filename in a writable folder. Nothing is overwritten.
passwords-backup-password-length = Use at least 14 characters for the backup password.
passwords-flush-unconfirmed = The file was written, but a disk flush couldn’t be confirmed.
passwords-file-chooser-unavailable = File chooser unavailable.
passwords-backup-filter = Passwords backup
passwords-save-encrypted-backup = Save encrypted backup
passwords-review-backup-csv = Review a backup or login CSV
passwords-login-csv = Login CSV
passwords-selection-cancelled = File selection cancelled.
passwords-csv-row-limit = Review at most 5000 login rows at once.

passwords-private-settings-unavailable = Private settings unavailable. Check directory permissions and close other instances.
passwords-pin-not-accepted = PIN not accepted. Five failed attempts pause access for a minute.
passwords-key-derivation-failed = Couldn’t derive a safe key.
passwords-too-many-attempts = Too many attempts. Wait a minute and try again.
passwords-use-digits = Use 6 to 12 digits.

passwords-web-unavailable = Shared logins need your keyring to be unlocked.
passwords-web-invalid = Unexpected website-login document. No automatic repair was attempted.
passwords-web-stale = Shared logins changed. Reopen Passwords before continuing.
passwords-web-busy = Shared logins are busy or unavailable. Reopen to verify the saved version.
passwords-web-field-limits = Use a website title, account and single-line password (title 96 bytes, account 160, password 4096).
passwords-web-exact-origin = Shared logins require an exact HTTPS origin.
passwords-web-duplicate = The same website and account already exist in Passwords. Edit that login instead.
passwords-web-limit = Shared website logins exceed 512 KiB.
passwords-share-code-excluded = Only a website login without an attached code can be shared.
passwords-draft-kept = Your unsaved item is kept and returns when you unlock.
passwords-unsaved-title = Save this item?
passwords-unsaved-message = If you don’t save it, what you typed is lost.
passwords-unsaved-locked = Unlock Passwords to save this item. If you close it now, what you typed is lost.
