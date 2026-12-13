use crate::model::{Bytes, Result, Text, text};
use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Sha256, Sha512};
use zeroize::Zeroizing;
pub const BAD: &str =
    "Use a Base32 setup key or otpauth://totp URI. Supported: SHA1/256/512, 6/8 digits, 30/60 s.";
#[derive(Clone, Copy)]
pub enum Hash {
    One,
    Two,
    Five,
}
pub struct Token {
    seed: Bytes,
    hash: Hash,
    pub digits: u32,
    pub period: u64,
}
impl Token {
    pub fn algorithm(&self) -> &'static str {
        match self.hash {
            Hash::One => "SHA1",
            Hash::Two => "SHA256",
            Hash::Five => "SHA512",
        }
    }
    pub fn code(&self, t: u64) -> Text {
        let block = (t / self.period).to_be_bytes();
        macro_rules! sign {
            ($h:ty) => {{
                let mut mac = Hmac::<$h>::new_from_slice(&self.seed)
                    .expect("HMAC accepts variable key lengths");
                mac.update(&block);
                Zeroizing::new(mac.finalize().into_bytes().to_vec())
            }};
        }
        let out = match self.hash {
            Hash::One => sign!(Sha1),
            Hash::Two => sign!(Sha256),
            Hash::Five => sign!(Sha512),
        };
        let at = (out[out.len() - 1] & 15) as usize;
        let part =
            u32::from_be_bytes([out[at], out[at + 1], out[at + 2], out[at + 3]]) & 0x7fff_ffff;
        text(format!(
            "{:0width$}",
            part % 10u32.pow(self.digits),
            width = self.digits as usize
        ))
    }
}
fn decode(s: &str) -> Result<Text> {
    if s.as_bytes().iter().enumerate().any(|(i, b)| {
        *b == b'%'
            && !s
                .as_bytes()
                .get(i + 1..i + 3)
                .is_some_and(|p| p.iter().all(u8::is_ascii_hexdigit))
    }) {
        return Err(BAD);
    }
    let x = percent_encoding::percent_decode_str(s)
        .decode_utf8()
        .map_err(|_| BAD)?
        .into_owned();
    if x.is_empty() || x.chars().any(char::is_control) {
        return Err(BAD);
    }
    Ok(text(x))
}
pub fn parse(s: &str) -> Result<Token> {
    if s.len() > 1536 || !s.is_ascii() || s.chars().any(char::is_control) {
        return Err(BAD);
    }
    let mut hash = Hash::One;
    let mut digits = 6;
    let mut period = 30;
    let seed = if let Some(uri) = s.strip_prefix("otpauth://totp/") {
        if uri.contains(['#', ' ', '\\', '+']) {
            return Err(BAD);
        }
        let (label, query) = uri.split_once('?').ok_or(BAD)?;
        let label = decode(label)?;
        if label.contains('/')
            || label.matches(':').count() > 1
            || label.split(':').any(|x| x.trim().is_empty())
        {
            return Err(BAD);
        }
        let mut seed = None;
        let mut seen = std::collections::HashSet::new();
        for p in query.split('&') {
            let (k, v) = p.split_once('=').ok_or(BAD)?;
            if !seen.insert(k) {
                return Err(BAD);
            }
            let v = decode(v)?;
            match k {
                "secret" => seed = Some(v),
                "algorithm" => {
                    hash = match v.to_ascii_uppercase().as_str() {
                        "SHA1" => Hash::One,
                        "SHA256" => Hash::Two,
                        "SHA512" => Hash::Five,
                        _ => return Err(BAD),
                    }
                }
                "digits" => {
                    digits = match v.as_str() {
                        "6" => 6,
                        "8" => 8,
                        _ => return Err(BAD),
                    }
                }
                "period" => {
                    period = match v.as_str() {
                        "30" => 30,
                        "60" => 60,
                        _ => return Err(BAD),
                    }
                }
                "issuer" => {
                    if v.contains(':')
                        || v.trim().is_empty()
                        || label
                            .split_once(':')
                            .is_some_and(|(prefix, _)| prefix != v.as_str())
                    {
                        return Err(BAD);
                    }
                }
                _ => return Err(BAD),
            }
        }
        seed.ok_or(BAD)?
    } else {
        text(s.replace(' ', ""))
    };
    let clean = text(seed.to_ascii_uppercase());
    let bytes = if clean.ends_with('=') {
        data_encoding::BASE32.decode(clean.as_bytes())
    } else {
        data_encoding::BASE32_NOPAD.decode(clean.as_bytes())
    }
    .map_err(|_| BAD)?;
    let seed = Zeroizing::new(bytes);
    if !(10..=128).contains(&seed.len()) {
        return Err(BAD);
    }
    Ok(Token {
        seed,
        hash,
        digits,
        period,
    })
}
