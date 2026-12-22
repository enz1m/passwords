use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use url::Url;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};
pub type Result<T> = std::result::Result<T, &'static str>;
pub const MAX_ITEMS: usize = 500;
pub const LIMIT: usize = 512 * 1024;
pub const NOTHING_NEW: &str = "Nothing new to import. Existing items were left alone.";
pub const FORMAT: &str = "This isn't a valid Passwords document.";
pub type Text = Zeroizing<String>;
pub type Bytes = Zeroizing<Vec<u8>>;
pub fn text(s: impl Into<String>) -> Text {
    Zeroizing::new(s.into())
}
pub fn entropy<const N: usize>() -> Result<[u8; N]> {
    let mut v = [0; N];
    getrandom::fill(&mut v).map_err(|_| "Secure randomness unavailable.")?;
    Ok(v)
}
pub fn generate() -> Result<Text> {
    let random = Zeroizing::new(entropy::<24>()?);
    Ok(text(data_encoding::BASE64URL_NOPAD.encode(random.as_ref())))
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Login,
    Key,
    Note,
    Code,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Login => "Login",
            Self::Key => "Key",
            Self::Note => "Secure note",
            Self::Code => "Authenticator",
        }
    }
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Login => "globe",
            Self::Key => "key-round",
            Self::Note => "notebook",
            Self::Code => "timer",
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    #[zeroize(skip)]
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub account: String,
    pub site: String,
    pub value: String,
    pub otp: String,
}
fn safe(s: &str, max: usize) -> bool {
    s.len() <= max
        && !s.chars().any(|c| {
            c.is_control()
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{200e}'|'\u{200f}')
        })
}
pub fn origin(s: &str) -> Result<String> {
    const BAD: &str = "Use a full HTTPS address, without credentials, query or fragment.";
    if !safe(s, 1024)
        || s.contains(['\\', '@', '?', '#'])
        || s.chars().any(char::is_whitespace)
        || !s.starts_with("https://")
    {
        return Err(BAD);
    }
    let u = Url::parse(s).map_err(|_| BAD)?;
    if u.scheme() != "https"
        || u.host_str().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return Err(BAD);
    }
    Ok(u.origin().ascii_serialization())
}
impl Entry {
    pub fn fresh(&mut self) -> Result<()> {
        if self.id.is_empty() {
            self.id = data_encoding::HEXLOWER.encode(&entropy::<16>()?)
        }
        if !self.site.is_empty() {
            self.site = origin(&self.site)?;
        }
        self.check()
    }
    pub fn check(&self) -> Result<()> {
        if self.id.len() != 32
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err(FORMAT);
        }
        if self.name.trim().is_empty() || !safe(&self.name, 96) || !safe(&self.account, 160) {
            return Err("Enter a title up to 96 bytes and an account up to 160 bytes.");
        }
        if !self.site.is_empty() && (self.kind != Kind::Login || origin(&self.site)? != self.site) {
            return Err("Check the website origin.");
        }
        if self.kind == Kind::Login && self.site.is_empty() {
            return Err("Enter an HTTPS origin, e.g. https://example.org.");
        }
        if self.kind == Kind::Note {
            if !self.account.is_empty()
                || self.value.trim().is_empty()
                || self.value.len() > 16384
                || self.value.contains('\0')
            {
                return Err("Enter a note of up to 16 KiB.");
            }
        } else if self.kind == Kind::Code {
            if !self.value.is_empty() || self.otp.is_empty() {
                return Err("Add the TOTP setup key.");
            }
        } else if self.value.is_empty()
            || self.value.len() > 4096
            || self.value.chars().any(char::is_control)
        {
            return Err("Enter a password or key up to 4 KiB without line breaks.");
        }
        if !self.otp.is_empty() {
            if !matches!(self.kind, Kind::Code | Kind::Login) {
                return Err(FORMAT);
            }
            crate::otp::parse(&self.otp)?;
        }
        Ok(())
    }
    pub fn subtitle(&self) -> &str {
        if !self.site.is_empty() {
            &self.site
        } else if !self.account.is_empty() {
            &self.account
        } else {
            self.kind.name()
        }
    }
    pub fn conflicts(&self, b: &Self) -> bool {
        self.id == b.id
            || (self.kind == b.kind
                && self.account == b.account
                && self.site == b.site
                && (self.kind == Kind::Login
                    || self.name.trim().eq_ignore_ascii_case(b.name.trim())))
    }
    pub fn matches(&self, q: &str) -> bool {
        q.is_empty()
            || [
                self.name.as_str(),
                &self.account,
                &self.site,
                self.kind.name(),
            ]
            .iter()
            .any(|v| v.to_lowercase().contains(q))
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    schema: u8,
    pub entries: Vec<Entry>,
}
impl Default for Document {
    fn default() -> Self {
        Self {
            schema: 1,
            entries: Vec::new(),
        }
    }
}
impl Document {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > LIMIT {
            return Err(FORMAT);
        }
        let doc: Self = serde_json::from_slice(bytes).map_err(|_| FORMAT)?;
        doc.check()?;
        Ok(doc)
    }
    pub fn check(&self) -> Result<()> {
        if self.schema != 1 || self.entries.len() > MAX_ITEMS {
            return Err("Only Passwords v1 documents up to 500 items are supported.");
        }
        let mut ids = HashSet::new();
        for (i, e) in self.entries.iter().enumerate() {
            e.check()?;
            if !ids.insert(&e.id) || self.entries[..i].iter().any(|b| b.conflicts(e)) {
                return Err("This item already exists. Edit it instead.");
            }
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Bytes> {
        self.check()?;
        let bytes = Zeroizing::new(serde_json::to_vec(self).map_err(|_| FORMAT)?);
        if bytes.len() > LIMIT {
            return Err("This vault exceeds the 512 KiB limit.");
        }
        Ok(bytes)
    }
    /// Picks the rows that are new here. `shared` are logins saved elsewhere.
    pub fn merge(&self, rows: Vec<Entry>, shared: &[Entry], mut left: Left) -> Result<Proposal> {
        let mut items: Vec<Entry> = Vec::new();
        for e in rows {
            e.check()?;
            let mut saved = self.entries.iter().chain(shared).chain(&items);
            match saved.find(|x| x.conflicts(&e)) {
                Some(x) if x.value == e.value => left.saved += 1,
                Some(_) => left.differs += 1,
                None => items.push(e),
            }
        }
        if items.is_empty() && left.missed() == 0 {
            return Err(NOTHING_NEW);
        }
        if self.entries.len() + items.len() > MAX_ITEMS {
            return Err("Import would exceed 500 items.");
        }
        Ok(Proposal { items, left })
    }
}
/// What an import leaves behind, counted by reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Left {
    pub saved: usize,
    pub differs: usize,
    pub address: usize,
    pub unusable: usize,
    /// Rows whose login is imported without its notes or codes.
    pub details: usize,
}
impl Left {
    /// Rows that are not imported at all.
    pub fn rows(&self) -> usize {
        self.saved + self.differs + self.address + self.unusable
    }
    /// Rows that hold something Passwords doesn't have.
    pub fn missed(&self) -> usize {
        self.differs + self.address + self.unusable + self.details
    }
}
pub struct Proposal {
    pub items: Vec<Entry>,
    pub left: Left,
}
