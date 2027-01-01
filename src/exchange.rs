//! Only encrypted backups leave the app. Incoming browser CSV is opt-in, logins only.
use crate::{guard::kdf, i18n, model::*};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce, aead::AeadInPlace};
use sha2::{Digest, Sha256};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;
const MAGIC: &[u8; 8] = b"ENZPW\x01\r\n";
const HEAD: usize = 8 + 16 + 24;
const BAD: &str = "Wrong backup password, unsupported file or damaged backup.";
const CSV: &str = "This isn't a password export from Chrome or Firefox.";
const READ: &str = "Choose a small local file you own. Links and special files are refused.";
pub const WRITE: &str =
    "Choose a new .enzpw filename in a writable folder. Nothing is overwritten.";
pub const KEPT: &str = "This file couldn't be deleted. Delete it in Files.";
pub fn passphrase(s: &str) -> bool {
    s.trim().chars().count() >= 14 && s.len() <= 1024
}
pub fn pack(doc: &Document, pass: &str) -> Result<Bytes> {
    if !passphrase(pass) {
        return Err("Use at least 14 characters for the backup password.");
    }
    let mut raw = doc.encode()?;
    let salt = entropy::<16>()?;
    let nonce = entropy::<24>()?;
    let key = kdf(pass, &salt)?;
    let mut out = Zeroizing::new(Vec::from(*MAGIC));
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    XChaCha20Poly1305::new_from_slice(key.as_ref())
        .map_err(|_| BAD)?
        .encrypt_in_place(XNonce::from_slice(&nonce), &out, &mut *raw)
        .map_err(|_| BAD)?;
    out.extend_from_slice(&raw);
    Ok(out)
}
pub fn unpack(file: &[u8], pass: &str) -> Result<Document> {
    if !file.starts_with(MAGIC)
        || !(HEAD + 16..=HEAD + 16 + LIMIT).contains(&file.len())
        || !passphrase(pass)
    {
        return Err(BAD);
    }
    let key = kdf(pass, &file[8..24])?;
    let mut data = Zeroizing::new(file[HEAD..].to_vec());
    XChaCha20Poly1305::new_from_slice(key.as_ref())
        .map_err(|_| BAD)?
        .decrypt_in_place(
            XNonce::from_slice(&file[24..HEAD]),
            &file[..HEAD],
            &mut *data,
        )
        .map_err(|_| BAD)?;
    Document::decode(&data)
}
pub fn write(file: &Path, bytes: &[u8]) -> Result<()> {
    if !file.is_absolute()
        || file.extension().and_then(|s| s.to_str()) != Some("enzpw")
        || !bytes.starts_with(MAGIC)
    {
        return Err(WRITE);
    }
    let dir = file.parent().ok_or(WRITE)?;
    let mut out = tempfile::NamedTempFile::new_in(dir).map_err(|_| WRITE)?;
    out.write_all(bytes).map_err(|_| WRITE)?;
    out.as_file().sync_all().map_err(|_| WRITE)?;
    out.persist_noclobber(file).map_err(|_| WRITE)?;
    std::fs::File::open(dir)
        .and_then(|d| d.sync_all())
        .map_err(|_| "The file was written, but a disk flush couldn't be confirmed.")?;
    Ok(())
}
pub fn read(file: &Path) -> Result<Bytes> {
    if !file.is_absolute() || !std::fs::symlink_metadata(file).is_ok_and(|m| m.is_file()) {
        return Err(READ);
    }
    let input = OpenOptions::new()
        .read(true)
        .custom_flags((rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32)
        .open(file)
        .map_err(|_| READ)?;
    let m = input.metadata().map_err(|_| READ)?;
    let size = (LIMIT + HEAD + 16) as u64;
    if !m.is_file()
        || m.nlink() != 1
        || m.uid() != rustix::process::geteuid().as_raw()
        || m.len() > size
    {
        return Err(READ);
    }
    let mut v = Zeroizing::new(Vec::with_capacity(m.len() as usize));
    input.take(size + 1).read_to_end(&mut v).map_err(|_| READ)?;
    if v.len() as u64 != m.len() || v.is_empty() {
        return Err(READ);
    }
    Ok(v)
}
pub fn route(uri: &str) -> Result<PathBuf> {
    let u = url::Url::parse(uri).map_err(|_| READ)?;
    if u.scheme() != "file"
        || u.host_str().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
    {
        return Err(READ);
    }
    u.to_file_path().map_err(|_| READ)
}
pub async fn choose(export: bool) -> Result<PathBuf> {
    use ashpd::desktop::file_chooser::{FileFilter, SelectedFiles};
    const FAIL: &str = "File chooser unavailable.";
    let backup_label = i18n::tr("Passwords backup");
    let csv_label = i18n::tr("Login CSV");
    let title = i18n::tr(if export {
        "Save encrypted backup"
    } else {
        "Review a backup or login CSV"
    });
    let backup = FileFilter::new(&backup_label).glob("*.enzpw");
    let request = if export {
        SelectedFiles::save_file()
            .title(title.as_str())
            .current_name("passwords.enzpw")
            .modal(true)
            .filter(backup)
            .send()
            .await
    } else {
        SelectedFiles::open_file()
            .title(title.as_str())
            .multiple(false)
            .modal(true)
            .filter(backup)
            .filter(FileFilter::new(&csv_label).glob("*.csv"))
            .send()
            .await
    }
    .map_err(|_| FAIL)?;
    let files = request
        .response()
        .map_err(|_| "File selection cancelled.")?;
    let [uri] = files.uris() else {
        return Err(READ);
    };
    route(uri.as_str())
}
/// Deletes an imported file, but only while it still holds what was imported.
pub fn remove(file: &Path, digest: &[u8; 32]) -> Result<()> {
    let same = read(file).is_ok_and(|bytes| <[u8; 32]>::from(Sha256::digest(&bytes)) == *digest);
    if !same || std::fs::remove_file(file).is_err() {
        return Err(KEPT);
    }
    Ok(())
}
/// Reads one record. A damaged one is passed over and comes back as `None`.
fn record(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<Option<Vec<Text>>> {
    let mut cells = vec![];
    let mut whole = true;
    loop {
        let mut cell = text("");
        let quoted = chars.next_if_eq(&'"').is_some();
        if quoted {
            loop {
                match chars.next().ok_or(CSV)? {
                    '"' if chars.next_if_eq(&'"').is_none() => break,
                    c => cell.push(c),
                }
            }
        }
        while let Some(c) = chars.next_if(|c| !matches!(c, ',' | '\n' | '\r')) {
            whole &= !quoted;
            cell.push(c)
        }
        cells.push(cell);
        if chars.next_if_eq(&',').is_none() {
            break;
        }
    }
    chars.next_if_eq(&'\r');
    chars.next_if_eq(&'\n');
    Ok(whole.then_some(cells))
}
/// Firefox columns without anything a person typed.
const IGNORED: [&str; 6] = [
    "httprealm",
    "formactionorigin",
    "guid",
    "timecreated",
    "timelastused",
    "timepasswordchanged",
];
/// The logins of a browser's password export, and what they leave behind.
pub struct Logins {
    pub rows: Vec<Entry>,
    pub left: Left,
    pub digest: [u8; 32],
}
pub fn csv(bytes: &[u8]) -> Result<Logins> {
    if bytes.len() > LIMIT {
        return Err(CSV);
    }
    let input = std::str::from_utf8(bytes).map_err(|_| CSV)?;
    let mut chars = input.trim_start_matches('\u{feff}').chars().peekable();
    let header = record(&mut chars)?.ok_or(CSV)?;
    let header: Vec<_> = header.iter().map(|h| h.to_lowercase()).collect();
    let column = |name: &str| header.iter().position(|h| h == name);
    let name = column("name");
    let (Some(url), Some(username), Some(password)) =
        (column("url"), column("username"), column("password"))
    else {
        return Err(CSV);
    };
    let mut out = Logins {
        rows: Vec::new(),
        left: Left::default(),
        digest: Sha256::digest(bytes).into(),
    };
    while chars.peek().is_some() {
        let Some(f) = record(&mut chars)? else {
            out.left.unusable += 1;
            continue;
        };
        if f.iter().all(|cell| cell.is_empty()) {
            continue;
        }
        if f.len() != header.len() {
            out.left.unusable += 1;
            continue;
        }
        let Some(site) = website(&f[url]) else {
            out.left.address += 1;
            continue;
        };
        let mut item = Entry {
            kind: Kind::Login,
            id: String::new(),
            name: name.map_or("", |i| f[i].as_str()).to_owned(),
            site,
            account: f[username].to_string(),
            value: f[password].to_string(),
            otp: String::new(),
        };
        let mut renamed = false;
        if item.fresh().is_err() {
            renamed = !item.name.trim().is_empty();
            item.name.clone_from(&item.site)
        }
        if item.fresh().is_err() {
            out.left.unusable += 1;
            continue;
        }
        if out.rows.len() >= MAX_ITEMS {
            return Err("Review at most 5000 login rows at once.");
        }
        let known = |i| [Some(url), Some(username), Some(password), name].contains(&Some(i));
        if renamed
            || f.iter().enumerate().any(|(i, cell)| {
                !cell.is_empty() && !known(i) && !IGNORED.contains(&header[i].as_str())
            })
        {
            out.left.details += 1
        }
        out.rows.push(item)
    }
    if out.rows.is_empty() && out.left == Left::default() {
        return Err(CSV);
    }
    Ok(out)
}
/// The scheme, host and port of a page address. Passwords keeps https only.
fn website(address: &str) -> Option<String> {
    let url = url::Url::parse(address).ok()?;
    let site = url.origin().ascii_serialization();
    (url.scheme() == "https" && origin(&site).is_ok()).then_some(site)
}
