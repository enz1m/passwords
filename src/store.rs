//! One exact Login item, never a query over other apps' records.
use crate::model::{Bytes, Document};
use oo7::{
    Secret,
    dbus::{self, Collection, Item, Service, ServiceError},
};
use sha2::{Digest, Sha256};
use std::time::Duration;
pub const LABEL: &str = "Passwords · private records";
pub const ATTRS: [(&str, &str); 2] = [
    ("application", crate::APP_ID),
    ("schema", "org.enzimos.Passwords.document.v1"),
];
const LOGIN: &str = "/org/freedesktop/secrets/collection/login";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issue {
    Missing,
    Locked,
    Denied,
    Unsupported,
    Conflict,
    Damaged,
    Timeout,
}
impl Issue {
    pub fn heading(self) -> &'static str {
        match self {
            Self::Missing => "Keyring unavailable",
            Self::Locked => "Login is locked",
            Self::Denied => "Access not granted",
            Self::Unsupported => "Unsupported keyring",
            Self::Conflict => "Vault changed",
            Self::Damaged => "Can't open this vault",
            Self::Timeout => "The keyring didn't reply",
        }
    }
    pub fn advice(self) -> &'static str {
        match self {
            Self::Missing => {
                "Sign in to an enzimOS session with oo7, then try again. No local copy was opened."
            }
            Self::Locked => {
                "Use the desktop prompt to unlock Login. Passwords never asks for your system password."
            }
            Self::Denied => "The request was cancelled or denied. No alternative storage is used.",
            Self::Unsupported => {
                "An existing Login collection and an encrypted Secret Service session are required."
            }
            Self::Conflict => {
                "Reload to check the latest saved version. Conflicting records are never merged silently."
            }
            Self::Damaged => {
                "Unexpected item or data format. Nothing will be replaced. Check your keyring before continuing."
            }
            Self::Timeout => {
                "Reopen to verify the latest saved state before trying another change."
            }
        }
    }
}
type R<T> = Result<T, Issue>;
fn bus(e: zbus::Error) -> Issue {
    use zbus::fdo::Error as F;
    match e {
        zbus::Error::FDO(f) => match *f {
            F::AccessDenied(_) | F::AuthFailed(_) => Issue::Denied,
            F::NotSupported(_) | F::UnknownMethod(_) => Issue::Unsupported,
            F::NoReply(_) => Issue::Timeout,
            _ => Issue::Missing,
        },
        zbus::Error::MethodError(name, ..) => match name.as_str() {
            "org.freedesktop.Secret.Error.IsLocked" => Issue::Locked,
            "org.freedesktop.DBus.Error.AccessDenied" | "org.freedesktop.DBus.Error.AuthFailed" => {
                Issue::Denied
            }
            "org.freedesktop.DBus.Error.NotSupported" => Issue::Unsupported,
            _ => Issue::Missing,
        },
        _ => Issue::Missing,
    }
}
pub(crate) fn issue(e: dbus::Error) -> Issue {
    match e {
        dbus::Error::Dismissed => Issue::Denied,
        dbus::Error::Service(ServiceError::IsLocked(_)) => Issue::Locked,
        dbus::Error::Crypto(_) => Issue::Unsupported,
        dbus::Error::Deleted | dbus::Error::Service(ServiceError::NoSuchObject(_)) => {
            Issue::Conflict
        }
        dbus::Error::ZBus(z) | dbus::Error::Service(ServiceError::ZBus(z)) => bus(z),
        _ => Issue::Missing,
    }
}
pub type Revision = Option<[u8; 32]>;
pub struct Snapshot {
    pub doc: Document,
    pub stamp: Revision,
}
impl Snapshot {
    pub fn decode(raw: Option<&[u8]>) -> R<Self> {
        match raw {
            None => Ok(Self {
                doc: Document::default(),
                stamp: None,
            }),
            Some(b) => Ok(Self {
                doc: Document::decode(b).map_err(|_| Issue::Damaged)?,
                stamp: Some(Sha256::digest(b).into()),
            }),
        }
    }
    pub fn require(&self, expected: Revision) -> R<()> {
        if self.stamp == expected {
            Ok(())
        } else {
            Err(Issue::Conflict)
        }
    }
}
async fn login(prompt: bool) -> R<Collection> {
    // Service::new may downgrade to plain transport; do not use it here.
    let svc = Service::encrypted().await.map_err(issue)?;
    let c = svc
        .with_alias("default")
        .await
        .map_err(issue)?
        .ok_or(Issue::Unsupported)?;
    if c.path().as_str() != LOGIN {
        return Err(Issue::Unsupported);
    }
    if c.is_locked().await.map_err(issue)? {
        if !prompt {
            return Err(Issue::Locked);
        }
        c.unlock(None).await.map_err(issue)?;
        if c.is_locked().await.map_err(issue)? {
            return Err(Issue::Locked);
        }
    }
    Ok(c)
}
pub fn owned(label: &str, attrs: &std::collections::HashMap<String, String>) -> bool {
    // oo7 0.7.3 adds xdg:content-type on CreateItem and SetSecret.
    let mime = attrs.get(oo7::CONTENT_TYPE_ATTRIBUTE);
    label == LABEL
        && attrs.len() == ATTRS.len() + usize::from(mime.is_some())
        && mime.is_none_or(|s| s == "application/octet-stream")
        && ATTRS
            .iter()
            .all(|(k, v)| attrs.get(*k).map(String::as_str) == Some(*v))
}
async fn read(c: &Collection) -> R<(Option<Item>, Snapshot)> {
    let mut all = c.search_items(&ATTRS).await.map_err(issue)?;
    if all.len() > 1 {
        return Err(Issue::Conflict);
    }
    let Some(item) = all.pop() else {
        return Ok((None, Snapshot::decode(None)?));
    };
    if item.is_locked().await.map_err(issue)? {
        return Err(Issue::Locked);
    }
    if !owned(
        &item.label().await.map_err(issue)?,
        &item.attributes().await.map_err(issue)?,
    ) {
        return Err(Issue::Damaged);
    }
    let sec = item.secret().await.map_err(issue)?;
    Ok((Some(item), Snapshot::decode(Some(sec.as_bytes()))?))
}
pub async fn load(prompt: bool) -> R<Snapshot> {
    tokio::time::timeout(Duration::from_secs(if prompt { 40 } else { 10 }), async {
        let c = login(prompt).await?;
        let (_, snapshot) = read(&c).await?;
        Ok(snapshot)
    })
    .await
    .map_err(|_| Issue::Timeout)?
}
pub async fn commit(expected: Revision, raw: Bytes) -> R<Snapshot> {
    tokio::time::timeout(Duration::from_secs(14), async {
        let next = Snapshot::decode(Some(&raw))?;
        let c = login(false).await?;
        let (item, current) = read(&c).await?;
        current.require(expected)?;
        let secret = Secret::blob(raw.as_slice());
        if let Some(item) = item {
            item.set_secret(secret).await.map_err(issue)?
        } else {
            c.create_item(LABEL, &ATTRS, secret, false, None)
                .await
                .map_err(issue)?;
        }
        let (_, saved) = read(&c).await?;
        saved.require(next.stamp)?;
        Ok(saved)
    })
    .await
    .map_err(|_| Issue::Timeout)?
}
