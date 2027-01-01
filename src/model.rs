use enzui_core::text_fold::fold;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use url::Url;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};
pub type Result<T> = std::result::Result<T, &'static str>;
pub const MAX_ITEMS: usize = 5000;
pub const LIMIT: usize = 4 * 1024 * 1024;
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
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Default)]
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
fn safe(s: &str) -> bool {
    !s.chars().any(|c| {
        c.is_control()
            || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{200e}'|'\u{200f}')
    })
}
pub fn origin(s: &str) -> Result<String> {
    const BAD: &str = "Use a full HTTPS address, without credentials, query or fragment.";
    if s.len() > 1024
        || !safe(s)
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
        if self.name.trim().is_empty() {
            return Err("Enter a title.");
        }
        if self.name.len() > 96 || self.account.len() > 160 {
            return Err("Too long. Use a shorter value.");
        }
        if !safe(&self.name) {
            return Err("Check the title.");
        }
        if !safe(&self.account) {
            return Err(match self.kind {
                Kind::Key => "Check the reference.",
                Kind::Login | Kind::Code => "Check the account.",
                Kind::Note => FORMAT,
            });
        }
        if (self.kind == Kind::Login && self.site.is_empty())
            || (!self.site.is_empty()
                && (self.kind != Kind::Login || origin(&self.site)? != self.site))
        {
            return Err("Enter a website URL like https://example.org.");
        }
        if self.kind == Kind::Note {
            if !self.account.is_empty() || self.value.contains('\0') {
                return Err(FORMAT);
            }
            if self.value.trim().is_empty() {
                return Err("Enter a note.");
            }
            if self.value.len() > 16384 {
                return Err("Too long. Use a shorter value.");
            }
        } else if self.kind == Kind::Code {
            if !self.value.is_empty() || self.otp.is_empty() {
                return Err("Enter the setup key.");
            }
        } else if self.value.len() > 4096 {
            return Err("Too long. Use a shorter value.");
        } else if self.value.is_empty() || self.value.chars().any(char::is_control) {
            return Err(if self.kind == Kind::Key {
                "Enter a key or token on one line."
            } else {
                "Enter a password on one line."
            });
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
    /// The account and the website in one line, which tells two logins for the
    /// same website apart. A long account is cut, so the website stays visible.
    pub fn place(&self) -> String {
        const ACCOUNT: usize = 32;
        if self.site.is_empty() || self.account.is_empty() {
            return self.subtitle().trim_start_matches("https://").into();
        }
        let mut account: String = self.account.chars().take(ACCOUNT).collect();
        if account.len() < self.account.len() {
            account.push('…');
        }
        format!("{account} · {}", self.site.trim_start_matches("https://"))
    }
    /// What makes two items the same one. A login is one account on one site.
    fn identity(&self) -> (Kind, &str, &str, String) {
        let name = match self.kind {
            Kind::Login => String::new(),
            _ => self.name.trim().to_ascii_lowercase(),
        };
        (self.kind, &self.account, &self.site, name)
    }
    /// Whether every word of `q` is in the item, whatever its case or accents.
    pub fn matches(&self, q: &str) -> bool {
        let text = fold(
            &[
                self.name.as_str(),
                &self.account,
                &self.site,
                self.kind.name(),
            ]
            .join("\n"),
        );
        fold(q).split_whitespace().all(|word| text.contains(word))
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
            return Err("Only Passwords v1 documents up to 5000 items are supported.");
        }
        let (mut ids, mut known) = (HashSet::new(), HashSet::new());
        for e in &self.entries {
            e.check()?;
            if !ids.insert(&e.id) || !known.insert(e.identity()) {
                return Err("This item already exists. Edit it instead.");
            }
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Bytes> {
        self.check()?;
        let bytes = Zeroizing::new(serde_json::to_vec(self).map_err(|_| FORMAT)?);
        if bytes.len() > LIMIT {
            return Err("This vault exceeds the 4 MiB limit.");
        }
        Ok(bytes)
    }
    /// Picks the rows that are new here. `shared` are logins saved elsewhere.
    pub fn merge(&self, rows: Vec<Entry>, shared: &[Entry], mut left: Left) -> Result<Proposal> {
        for e in &rows {
            e.check()?
        }
        // Later entries win, so a private item comes before a shared one.
        let saved = || shared.iter().chain(&self.entries);
        let mut ids: HashMap<_, _> = saved().map(|e| (e.id.as_str(), e)).collect();
        let mut known: HashMap<_, _> = saved().map(|e| (e.identity(), e)).collect();
        let mut items = Vec::new();
        for e in &rows {
            let same = known.get(&e.identity()).or_else(|| ids.get(e.id.as_str()));
            match same {
                Some(x) if x.value == e.value => left.saved += 1,
                Some(_) => left.differs += 1,
                None => {
                    ids.insert(&e.id, e);
                    known.insert(e.identity(), e);
                    items.push(e.clone())
                }
            }
        }
        if items.is_empty() && left.missed() == 0 {
            return Err(NOTHING_NEW);
        }
        if self.entries.len() + items.len() > MAX_ITEMS {
            return Err("Import would exceed 5000 items.");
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
    /// Rows whose login is imported without its title, notes or codes.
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
