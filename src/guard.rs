use crate::model::{Result, entropy};
use argon2::{Algorithm, Argon2, Params, Version};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;
const DENY: &str =
    "Private settings unavailable. Check directory permissions and close other instances.";
const BAD_PIN: &str = "PIN not accepted. Five failed attempts pause access for a minute.";
pub fn valid_pin(pin: &str) -> bool {
    (6..=12).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit())
}
pub fn kdf(secret: &str, salt: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
    let mut out = Zeroizing::new([0u8; 32]);
    let e = "Couldn't derive a safe key.";
    let params = Params::new(65536, 3, 4, Some(32)).map_err(|_| e)?;
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(secret.as_bytes(), salt, out.as_mut())
        .map_err(|_| e)?;
    Ok(out)
}
fn private(m: &fs::Metadata) -> bool {
    m.uid() == rustix::process::geteuid().as_raw() && m.mode() & 0o077 == 0
}
pub fn secure_dir(dir: &Path) -> Result<File> {
    if !dir.is_absolute() {
        return Err(DENY);
    }
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(|_| DENY)?;
    let m = fs::symlink_metadata(dir).map_err(|_| DENY)?;
    if !m.is_dir() || !private(&m) {
        return Err(DENY);
    }
    let guard = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags((rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32)
        .open(dir.join("instance"))
        .map_err(|_| DENY)?;
    let m = guard.metadata().map_err(|_| DENY)?;
    if !m.is_file() || !private(&m) || m.nlink() != 1 {
        return Err(DENY);
    }
    guard.try_lock().map_err(|_| DENY)?;
    Ok(guard)
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Gate {
    salt: [u8; 16],
    check: [u8; 32],
    strikes: u8,
    until: u64,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    v: u8,
    pin: Option<Gate>,
}
// A cancelled blocking verification may finish after the UI locks.
static PIN_TRANSACTION: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[derive(Clone)]
pub struct Guard {
    dir: PathBuf,
}
impl Guard {
    pub fn at(dir: PathBuf) -> Self {
        Self { dir }
    }
    fn path(&self) -> PathBuf {
        self.dir.join("gate-v1")
    }
    fn read(&self) -> Result<Option<Gate>> {
        let file = match OpenOptions::new()
            .read(true)
            .custom_flags(
                (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32,
            )
            .open(self.path())
        {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(DENY),
        };
        let m = file.metadata().map_err(|_| DENY)?;
        if !m.is_file() || !private(&m) || m.nlink() != 1 || m.len() > 2048 {
            return Err(DENY);
        }
        let state: State = serde_json::from_reader(file.take(2049)).map_err(|_| DENY)?;
        if state.v != 1 {
            return Err(DENY);
        }
        Ok(state.pin)
    }
    fn save(&self, pin: Option<Gate>) -> Result<()> {
        let mut f = tempfile::NamedTempFile::new_in(&self.dir).map_err(|_| DENY)?;
        f.write_all(&serde_json::to_vec(&State { v: 1, pin }).map_err(|_| DENY)?)
            .map_err(|_| DENY)?;
        f.as_file().sync_all().map_err(|_| DENY)?;
        f.persist(self.path()).map_err(|_| DENY)?;
        File::open(&self.dir)
            .and_then(|d| d.sync_all())
            .map_err(|_| DENY)
    }
    pub fn enabled(&self) -> Result<bool> {
        Ok(self.read()?.is_some())
    }
    pub fn check(&self, current: &str, now: u64) -> Result<()> {
        let _tx = PIN_TRANSACTION.lock().map_err(|_| DENY)?;
        self.verify(current, now)
    }
    fn verify(&self, current: &str, now: u64) -> Result<()> {
        let mut g = self.read()?.ok_or(DENY)?;
        if g.until > now {
            return Err("Too many attempts. Wait a minute and try again.");
        }
        if !valid_pin(current) {
            return Err("Enter 6 to 12 digits.");
        }
        let matches = bool::from(g.check.ct_eq(kdf(current, &g.salt)?.as_ref()));
        if matches {
            g.strikes = 0;
            g.until = 0
        } else {
            g.strikes = g.strikes.saturating_add(1);
            if g.strikes >= 5 {
                g.strikes = 0;
                g.until = now.saturating_add(60)
            }
        }
        self.save(Some(g))?;
        if matches { Ok(()) } else { Err(BAD_PIN) }
    }
    pub fn change(&self, had: bool, current: &str, next: Option<&str>, now: u64) -> Result<bool> {
        let _tx = PIN_TRANSACTION.lock().map_err(|_| DENY)?;
        if self.enabled()? != had {
            return Err(DENY);
        }
        if had {
            self.verify(current, now)?
        }
        if let Some(pin) = next {
            if !valid_pin(pin) {
                return Err("Use 6 to 12 digits.");
            }
            let salt = entropy()?;
            let check = *kdf(pin, &salt)?;
            self.save(Some(Gate {
                salt,
                check,
                strikes: 0,
                until: 0,
            }))?;
        } else if had {
            self.save(None)?
        } else {
            return Err(DENY);
        }
        Ok(next.is_some())
    }
}
