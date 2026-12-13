//! Map only the shared schema; no serialized private Entry ever crosses this boundary.
use crate::{
    model::{Entry, Kind, Result, origin},
    web_logins::{Login, Snapshot},
};
use enzui_core::state_authority::StateIdentity;
pub struct Library {
    pub rows: Vec<Entry>,
    pub version: StateIdentity,
}
impl From<Snapshot> for Library {
    fn from(value: Snapshot) -> Self {
        Self {
            version: value.version,
            rows: value
                .rows
                .iter()
                .map(|r| Entry {
                    kind: Kind::Login,
                    id: r.id.clone(),
                    name: r.title.clone(),
                    site: r.origin.clone(),
                    account: r.username.clone(),
                    value: r.password.clone(),
                    otp: String::new(),
                })
                .collect(),
        }
    }
}
pub fn to_row(entry: &Entry, editing: bool) -> Result<Login> {
    if entry.kind != Kind::Login || !entry.otp.is_empty() {
        return Err("Only a website login without an attached code can be shared.");
    }
    let site = origin(&entry.site)?;
    let row = Login {
        id: if editing {
            entry.id.clone()
        } else {
            String::new()
        },
        title: entry.name.clone(),
        username: entry.account.clone(),
        password: entry.value.clone(),
        origin: site,
    };
    let mut check = entry.clone();
    check.fresh()?;
    Ok(row)
}
