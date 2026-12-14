//! Only encrypted backups leave the app. Incoming provider CSV is opt-in, logins only.
use crate::{guard::kdf, i18n, model::*};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce, aead::AeadInPlace};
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
const CSV: &str = "Use UTF-8 CSV: name,url,username,password. One login per line.";
const READ: &str = "Choose a small local file you own. Links and special files are refused.";
pub const WRITE: &str =
    "Choose a new .enzpw filename in a writable folder. Nothing is overwritten.";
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
    const FAIL: &str = "File chooser unavailable. Check your desktop portal.";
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
fn row(s: &str) -> Result<Vec<Text>> {
    if s.len() > 16384 || s.contains(['\n', '\r', '\0']) {
        return Err(CSV);
    }
    let mut chars = s.chars().peekable();
    let mut cells = vec![];
    loop {
        if cells.len() >= 6 {
            return Err(CSV);
        }
        let mut cell = text("");
        if chars.peek() == Some(&'"') {
            chars.next();
            loop {
                match chars.next() {
                    Some('"') if chars.peek() == Some(&'"') => {
                        chars.next();
                        cell.push('"')
                    }
                    Some('"') => break,
                    Some(c) => cell.push(c),
                    None => return Err(CSV),
                }
            }
        } else {
            while let Some(&c) = chars.peek() {
                if c == ',' {
                    break;
                }
                if c == '"' {
                    return Err(CSV);
                }
                chars.next();
                cell.push(c)
            }
        }
        cells.push(cell);
        match chars.next() {
            None => return Ok(cells),
            Some(',') => {}
            _ => return Err(CSV),
        }
    }
}
pub fn csv(bytes: &[u8]) -> Result<Vec<Entry>> {
    if bytes.len() > LIMIT {
        return Err(CSV);
    }
    let mut lines = std::str::from_utf8(bytes)
        .map_err(|_| CSV)?
        .trim_start_matches('\u{feff}')
        .lines();
    let header = row(lines.next().ok_or(CSV)?)?;
    let labels = header.iter().map(|h| h.as_str()).collect::<Vec<_>>();
    let offset = match labels.as_slice() {
        ["url", "username", "password"] => 0,
        ["name", "url", "username", "password"]
        | ["name", "url", "username", "password", "note", "totp"]
        | ["name", "url", "username", "password", "note"] => 1,
        _ => return Err(CSV),
    };
    let mut out = Vec::new();
    for line in lines {
        if out.len() >= MAX_ITEMS {
            return Err("Review at most 500 login rows at once.");
        }
        let f = row(line)?;
        if f.len() != header.len() {
            return Err(CSV);
        }
        if f[offset + 3..].iter().any(|s| !s.is_empty()) {
            return Err(
                "CSV must contain only logins. Remove note and TOTP data before importing.",
            );
        }
        let site = origin(&f[offset])?;
        let name = if offset == 1 && !f[0].is_empty() {
            f[0].to_string()
        } else {
            site.clone()
        };
        let mut item = Entry {
            kind: Kind::Login,
            id: String::new(),
            name,
            site,
            account: f[offset + 1].to_string(),
            value: f[offset + 2].to_string(),
            otp: String::new(),
        };
        item.fresh()?;
        out.push(item)
    }
    if out.is_empty() {
        return Err(CSV);
    }
    Ok(out)
}
