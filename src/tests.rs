#![allow(clippy::unwrap_used)]
use super::*;
use app::{App, Field, Msg, Outcome, Page};
use enzui_widgets::single_instance::SingleInstance;
use iced::advanced::widget::Id;
use model::{Document, Entry, Kind, text};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
use store::{Issue, Snapshot};
const DEMO: &str = "Example demo · not a secret";
const URI: &str = "otpauth://totp/Example%3Ademo?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example&digits=6&algorithm=SHA1&period=30";
fn synthetic() -> Document {
    let mut d = Document::default();
    for (kind, name, account, site, value, otp) in [
        (
            Kind::Login,
            "Atlas Studio",
            "demo@example.org",
            "https://example.org",
            DEMO,
            URI,
        ),
        (Kind::Key, "Cloud API", "Development", "", DEMO, ""),
        (Kind::Code, "Design team", "studio@example.net", "", "", URI),
        (
            Kind::Note,
            "House notes",
            "",
            "",
            "The basil likes the kitchen window.\nWater the fern on Friday.",
            "",
        ),
        (
            Kind::Login,
            "Workshop",
            "editor@example.net",
            "https://example.net",
            DEMO,
            "",
        ),
    ] {
        let mut e = Entry {
            kind,
            id: String::new(),
            name: name.into(),
            account: account.into(),
            site: site.into(),
            value: value.into(),
            otp: otp.into(),
        };
        e.fresh().unwrap();
        d.entries.push(e)
    }
    d
}
fn setup(dark: bool) -> (tempfile::TempDir, App) {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("app");
    let _lock = guard::secure_dir(&path).unwrap();
    let mut a = App::base(
        SingleInstance::standalone(),
        Some(dark),
        guard::Guard::at(path),
    )
    .0;
    a.scope = None;
    (tmp, a)
}
fn send(a: &mut App, m: Msg) {
    let _ = a.update(m);
}
fn receive(a: &mut App, x: Outcome) {
    let gen_id = a.generation;
    a.busy = Some("synthetic response");
    send(a, Msg::Done(gen_id, Arc::new(Mutex::new(Some(x)))))
}
fn loaded(a: &mut App, d: &Document) {
    a.data = None;
    receive(
        a,
        Outcome::Vault(Snapshot::decode(Some(&d.encode().unwrap()))),
    )
}
fn click(a: &mut App, id: &str) {
    let mut ui = iced_test::Simulator::with_size(Default::default(), a.size, view::root(a));
    ui.draw(&a.theme());
    ui.click(Id::from(id.to_owned()))
        .unwrap_or_else(|e| panic!("{id}: {e:?}"));
    let mut n = 0;
    for m in ui.into_messages().collect::<Vec<_>>() {
        n += 1;
        send(a, m)
    }
    assert!(n > 0, "no event from {id}");
}
fn shot(a: &App, d: &Path, label: &str) {
    let _scope = enzui_core::widget_runtime::WidgetRuntimeScope::new();
    let mut ui = iced_test::Simulator::with_size(Default::default(), a.size, view::root(a));
    ui.simulate([iced::Event::Window(iced::window::Event::RedrawRequested(
        std::time::Instant::now() - std::time::Duration::from_secs(1),
    ))]);
    assert!(
        ui.snapshot(&a.theme())
            .unwrap()
            .matches_image(d.join(label))
            .unwrap()
    )
}
#[test]
#[ignore = "Native offscreen screenshots, generated fixtures only"]
fn gallery() {
    let out = std::path::PathBuf::from(std::env::var_os("PASSWORDS_QA_DIR").unwrap());
    for (dark, label) in [(false, "light"), (true, "dark")] {
        let cap = |a: &App, state: &str| shot(a, &out, &format!("{label}-{state}"));
        let (_tmp, mut a) = setup(dark);
        cap(&a, "locked");
        a.has_pin = true;
        cap(&a, "pin-locked");
        a.has_pin = false;
        for (e, s) in [
            (Issue::Locked, "system-locked"),
            (Issue::Timeout, "timeout"),
            (Issue::Damaged, "damaged"),
            (Issue::Missing, "absent"),
            (Issue::Denied, "denied"),
            (Issue::Unsupported, "unsupported"),
            (Issue::Conflict, "conflict"),
        ] {
            receive(&mut a, Outcome::Vault(Err(e)));
            cap(&a, s)
        }
        loaded(&mut a, &Document::default());
        cap(&a, "empty");
        let doc = synthetic();
        loaded(&mut a, &doc);
        cap(&a, "home");
        a.size = app::MIN;
        cap(&a, "compact");
        a.size = app::SIZE;
        send(&mut a, app::input(Field::Filter, "studio".into()));
        cap(&a, "search");
        send(&mut a, app::input(Field::Filter, String::new()));
        send(&mut a, Msg::Go(Page::Add));
        cap(&a, "new");
        send(&mut a, Msg::Create(Kind::Login));
        cap(&a, "create");
        send(&mut a, Msg::Generate);
        cap(&a, "generated");
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Select(0));
        cap(&a, "detail");
        send(&mut a, Msg::Toggle(Field::Code));
        a.time = 59 + 15;
        cap(&a, "totp");
        send(&mut a, Msg::Go(Page::Editor));
        cap(&a, "edit");
        a.size = app::MIN;
        cap(&a, "narrow-editor");
        a.size = app::SIZE;
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Go(Page::Delete));
        cap(&a, "delete");
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Select(1));
        cap(&a, "key");
        send(&mut a, Msg::Go(Page::Editor));
        cap(&a, "key-edit");
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Select(2));
        send(&mut a, Msg::Go(Page::Editor));
        cap(&a, "otp-edit");
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Select(3));
        cap(&a, "masked-note");
        send(&mut a, Msg::Toggle(Field::Value));
        cap(&a, "note");
        send(&mut a, Msg::Go(Page::Editor));
        send(&mut a, Msg::Toggle(Field::Value));
        cap(&a, "note-edit");
        loaded(&mut a, &doc);
        send(&mut a, Msg::Go(Page::Tools));
        cap(&a, "tools");
        send(&mut a, Msg::Go(Page::Pin));
        cap(&a, "setup");
        a.has_pin = true;
        cap(&a, "change-pin");
        send(&mut a, Msg::Go(Page::RemovePin));
        cap(&a, "remove-pin");
        a.has_pin = false;
        send(&mut a, Msg::Back);
        send(&mut a, Msg::Go(Page::Export));
        cap(&a, "export");
        send(&mut a, app::input(Field::New, DEMO.into()));
        send(&mut a, app::input(Field::Confirm, DEMO.into()));
        send(&mut a, Msg::Export);
        cap(&a, "confirm");
        receive(&mut a, Outcome::File("fixture.enzpw".into()));
        cap(&a, "restore");
        receive(&mut a, Outcome::File("fixture.csv".into()));
        cap(&a, "csv");
        let rows=exchange::csv(b"name,url,username,password\nAtlas Studio,https://example.org,demo@example.org,example\nMember portal,https://example.com,member,example\nLocal club,https://club.example.org,guest,example\n").unwrap();
        receive(&mut a, Outcome::Rows(rows));
        cap(&a, "review");
        send(&mut a, Msg::Back);
        a.busy = Some("Opening Login…");
        cap(&a, "opening");
    }
}
#[test]
fn native_navigation_and_lock() {
    for dark in [false, true] {
        let (_tmp, mut a) = setup(dark);
        loaded(&mut a, &synthetic());
        click(&mut a, "item-0");
        assert_eq!(a.page, Page::Detail);
        click(&mut a, "show-code");
        assert!(a.ticking());
        send(&mut a, Msg::Mask);
        assert!(!a.ticking());
        click(&mut a, "edit");
        assert_eq!(a.page, Page::Editor);
        click(&mut a, "back");
        click(&mut a, "ask-delete");
        click(&mut a, "cancel");
        assert_eq!(a.page, Page::Detail);
        click(&mut a, "back");
        click(&mut a, "settings");
        assert_eq!(a.page, Page::Tools);
        click(&mut a, "pin");
        assert_eq!(a.page, Page::Pin);
        click(&mut a, "back");
        click(&mut a, "backup");
        assert_eq!(a.page, Page::Export);
        click(&mut a, "back");
        click(&mut a, "back");
        click(&mut a, "add");
        click(&mut a, "kind-login");
        click(&mut a, "generate");
        assert!(a.edit.value.len() == 32 && a.revealed.is_none());
        click(&mut a, "lock");
        assert_eq!(a.page, Page::Locked);
        assert!(a.data.is_none() && a.edit.value.is_empty());
    }
}
#[test]
fn guard_stale_session_and_redaction() {
    let (_tmp, mut a) = setup(false);
    loaded(&mut a, &synthetic());
    send(&mut a, Msg::Select(0));
    send(&mut a, Msg::Toggle(Field::Code));
    assert!(a.ticking());
    a.last -= 125;
    send(&mut a, Msg::Refresh);
    assert!(a.data.is_none() && a.token.is_none() && !a.sensitive());
    loaded(&mut a, &synthetic());
    let old = a.generation;
    send(
        &mut a,
        Msg::Session(enzui_core::portal::session_monitor::SessionEvent {
            state: enzui_core::portal::session_monitor::SessionState::Running,
            screensaver_active: true,
            ack: None,
        }),
    );
    a.busy = Some("fixture");
    send(
        &mut a,
        Msg::Done(
            old,
            Arc::new(Mutex::new(Some(Outcome::Vault(Snapshot::decode(None))))),
        ),
    );
    assert!(a.data.is_none() && a.generation != old);
    assert!(!format!("{:?}", Msg::Input(Field::Value, text(DEMO))).contains(DEMO));
}

#[test]
fn rfc6238_appendix_b() {
    let cases = [
        (59, ["94287082", "46119246", "90693936"]),
        (1111111109, ["07081804", "68084774", "25091201"]),
        (1111111111, ["14050471", "67062674", "99943326"]),
        (1234567890, ["89005924", "91819424", "93441116"]),
        (2000000000, ["69279037", "90698825", "38618901"]),
        (20000000000, ["65353130", "77737706", "47863826"]),
    ];
    for (i, (alg, len)) in [("SHA1", 20), ("SHA256", 32), ("SHA512", 64)]
        .into_iter()
        .enumerate()
    {
        let key = data_encoding::BASE32_NOPAD.encode(&"1234567890".repeat(7).as_bytes()[..len]);
        let token = otp::parse(&format!(
            "otpauth://totp/Example?secret={key}&algorithm={alg}&digits=8"
        ))
        .unwrap();
        for (time, expected) in cases {
            assert!(token.code(time).as_str() == expected[i])
        }
    }
}
#[test]
fn totp_rollover_and_uri_guards() {
    let t = otp::parse(URI).unwrap();
    assert!(
        t.code(30) == t.code(59) && t.code(59) != t.code(60) && t.code(59).as_str() == "287082"
    );
    let u = otp::parse(&URI.replace("period=30", "period=60")).unwrap();
    assert!(u.code(119) == t.code(59) && u.code(120) == t.code(60));
    for s in [
        URI.replace("Example%3A", "Another%3A"),
        URI.replace("%3A", "%e"),
        URI.replace("totp", "hotp"),
        URI.replace("SHA1", "MD5"),
        URI.replace("digits=6", "digits=10"),
        URI.replace("period=30", "period=0"),
        format!("{URI}&secret=ABCD"),
        format!("{URI}&index=2"),
        "ABCD".into(),
    ] {
        assert!(otp::parse(&s).is_err())
    }
}
#[test]
fn document_boundaries() {
    for s in [
        "https://test@example.org",
        "https://api.example.org?key",
        "https://example.org/#test",
        "https://example.org\n",
        "http://example.org",
        "file:///tmp",
    ] {
        assert!(model::origin(s).is_err())
    }
    assert_eq!(
        model::origin("https://EXAMPLE.org:8443/demo").unwrap(),
        "https://example.org:8443"
    );
    let mut d = synthetic();
    assert!(!d.entries[0].matches("not a secret"));
    assert!(d.entries[0].matches("example.org"));
    let saved = d.encode().unwrap();
    let snap = Snapshot::decode(Some(&saved)).unwrap();
    assert!(snap.require(None).is_err() && snap.require(snap.stamp).is_ok());
    let dup = d.entries[0].clone();
    d.entries.push(dup);
    assert!(d.encode().is_err());
    for b in [
        b"{\"schema\":0,\"entries\":[]}".as_slice(),
        b"{\"schema\":1,\"entries\":[],\"extra\":true}",
        &vec![0; model::LIMIT + 1],
    ] {
        assert!(matches!(Snapshot::decode(Some(b)), Err(Issue::Damaged)))
    }
}
#[test]
fn csv_preview_is_login_only_and_non_destructive() {
    let rows=exchange::csv(b"\xef\xbb\xbfname,url,username,password,note,totp\r\nAtlas,https://EXAMPLE.org,demo@example.org,test,,\r\n\"Hello, club\",https://example.com/x,guest,\"a,\"\"b\",,\r\nClub,https://example.com,guest,test,,\r\n").unwrap();
    let d = synthetic();
    let proposal = d.merge(rows).unwrap();
    assert_eq!(
        (d.entries.len(), proposal.items.len(), proposal.skipped),
        (5, 1, 2)
    );
    assert!(proposal.items[0].value == "a,\"b");
    for row in [
        "url,password\nhttps://example.org,x",
        "name,url,username,password,note,totp\nA,https://example.org,u,p,,test",
        "name,url,username,password,note\nA,https://example.org,u,p,test",
        "url,username,password\nhttps://example.org,user,\"abc\nxyz\"",
        "url,username,password\nhttps://example.org,user,\"abc",
        "url,username,password\nhttp://example.org,user,x",
    ] {
        assert!(exchange::csv(row.as_bytes()).is_err())
    }
}
#[test]
fn authenticated_backup_roundtrip_and_tamper() {
    let d = synthetic();
    assert!(exchange::pack(&d, "short").is_err());
    let blob = exchange::pack(&d, DEMO).unwrap();
    assert!(blob != exchange::pack(&d, DEMO).unwrap());
    assert!(exchange::unpack(&blob, "An unrelated demo string").is_err());
    let decoded = exchange::unpack(&blob, DEMO).unwrap();
    assert!(decoded.encode().unwrap() == d.encode().unwrap());
    for at in [0, 8, 24, 48, blob.len() - 1] {
        let mut b = blob.clone();
        b[at] ^= 1;
        assert!(exchange::unpack(&b, DEMO).is_err())
    }
    assert!(exchange::unpack(&blob[..blob.len() - 1], DEMO).is_err());
    assert!(!contains(&blob, DEMO))
}
fn contains(b: &[u8], s: &str) -> bool {
    b.windows(s.len()).any(|w| w == s.as_bytes())
}
#[test]
fn backup_no_clobber_and_local_files_only() {
    use std::{
        fs,
        os::unix::fs::{MetadataExt, symlink},
    };
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("fixture.enzpw");
    let blob = exchange::pack(&synthetic(), DEMO).unwrap();
    assert!(exchange::write(&file, DEMO.as_bytes()).is_err());
    exchange::write(&file, &blob).unwrap();
    assert_eq!(fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
    assert!(exchange::write(&file, &blob).is_err());
    assert!(exchange::read(&file).unwrap() == blob);
    let link = tmp.path().join("link.enzpw");
    symlink(&file, &link).unwrap();
    assert!(exchange::read(&link).is_err() && exchange::write(&link, &blob).is_err());
    fs::hard_link(&file, tmp.path().join("another")).unwrap();
    assert!(exchange::read(&file).is_err());
    let large = tmp.path().join("large.csv");
    fs::File::create(&large)
        .unwrap()
        .set_len((model::LIMIT + 1024) as u64)
        .unwrap();
    assert!(exchange::read(&large).is_err());
    assert!(exchange::route("file:///tmp/example.enzpw").is_ok());
    for s in [
        "file://remote/not-local",
        "file:///tmp/a?b",
        "https://example.org",
        "file:///tmp/a#b",
    ] {
        assert!(exchange::route(s).is_err())
    }
}
#[test]
fn pin_is_persistent_and_precedes_vault_access() {
    use std::{
        fs,
        os::unix::fs::{MetadataExt, symlink},
    };
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("app");
    let _instance = guard::secure_dir(&dir).unwrap();
    assert!(guard::secure_dir(&dir).is_err());
    let g = guard::Guard::at(dir.clone());
    assert!(!g.enabled().unwrap());
    assert!(g.change(false, "", Some("123"), 1).is_err());
    assert!(g.change(false, "", Some("0123456"), 1).unwrap());
    let path = dir.join("gate-v1");
    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o600);
    assert!(!contains(&fs::read(&path).unwrap(), "0123456"));
    let (a, _) = App::new(SingleInstance::standalone(), Some(true), g.clone());
    assert!(a.has_pin && a.data.is_none() && a.page == Page::Locked && a.busy.is_none());
    drop(a);
    for _ in 0..5 {
        assert!(g.check("111111", 10).is_err())
    }
    let new = guard::Guard::at(dir.clone());
    assert!(new.check("0123456", 69).is_err());
    assert!(new.change(true, "0123456", Some("654321"), 70).unwrap());
    assert!(new.check("0123456", 71).is_err());
    assert!(!new.change(true, "654321", None, 72).unwrap());
    assert!(!new.enabled().unwrap());
    fs::write(&path, b"bad").unwrap();
    assert!(new.enabled().is_err());
    fs::remove_file(&path).unwrap();
    symlink(dir.join("instance"), path).unwrap();
    assert!(new.enabled().is_err())
}
#[test]
fn exact_owner_attributes_and_error_mapping() {
    use oo7::dbus::{Error as E, ServiceError as S};
    let mut attrs: std::collections::HashMap<_, _> = store::ATTRS
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .into_iter()
        .collect();
    assert!(store::owned(store::LABEL, &attrs) && !store::owned("Another", &attrs));
    attrs.insert(oo7::CONTENT_TYPE_ATTRIBUTE.into(), "text/plain".into());
    assert!(!store::owned(store::LABEL, &attrs));
    attrs.insert(
        oo7::CONTENT_TYPE_ATTRIBUTE.into(),
        "application/octet-stream".into(),
    );
    assert!(store::owned(store::LABEL, &attrs));
    attrs.insert("extra".into(), "test".into());
    assert!(!store::owned(store::LABEL, &attrs));
    assert_eq!(store::issue(E::Dismissed), Issue::Denied);
    assert_eq!(
        store::issue(E::Service(S::IsLocked("fixture".into()))),
        Issue::Locked
    );
    assert_eq!(store::issue(E::Deleted), Issue::Conflict);
    assert_eq!(
        store::issue(E::ZBus(zbus::Error::FDO(Box::new(
            zbus::fdo::Error::AccessDenied("fixture".into())
        )))),
        Issue::Denied
    )
}
#[tokio::test(flavor = "current_thread")]
async fn oo7_disposable_file_provider() {
    use oo7::{
        Secret,
        file::{LockedKeyring, UnlockedKeyring},
    };
    let t = tempfile::tempdir().unwrap();
    let key = Secret::random().unwrap();
    let vault = UnlockedKeyring::open_at(t.path(), "login", Some(key.clone()))
        .await
        .unwrap();
    let raw = synthetic().encode().unwrap();
    vault
        .create_item(
            store::LABEL,
            &store::ATTRS,
            Secret::blob(raw.as_slice()),
            false,
        )
        .await
        .unwrap();
    let path = vault.path().unwrap().to_path_buf();
    assert!(path.starts_with(t.path()));
    drop(vault);
    let disk = std::fs::read(&path).unwrap();
    for needle in ["Atlas Studio", "demo@example.org", URI, DEMO] {
        assert!(!contains(&disk, needle))
    }
    let locked = LockedKeyring::load(&path).await.unwrap();
    assert!(locked.try_unlock(Secret::random().unwrap()).await.is_err());
    let opened = locked.try_unlock(key.clone()).await.unwrap();
    let result = opened.search_items(&store::ATTRS).await.unwrap();
    assert_eq!(result.len(), 1);
    let i = &result[0];
    assert!(store::owned(i.label(), i.attributes()));
    let mut s = Snapshot::decode(Some(i.secret().as_bytes())).unwrap();
    s.require(Snapshot::decode(Some(&raw)).unwrap().stamp)
        .unwrap();
    assert_eq!(s.doc.entries.len(), 5);
    s.doc.entries.remove(0);
    let bytes = s.doc.encode().unwrap();
    opened
        .create_item(
            store::LABEL,
            &store::ATTRS,
            Secret::blob(bytes.as_slice()),
            true,
        )
        .await
        .unwrap();
    drop(opened);
    let again = UnlockedKeyring::load(&path, Some(key)).await.unwrap();
    let data = again.search_items(&store::ATTRS).await.unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(
        Document::decode(data[0].secret().as_bytes())
            .unwrap()
            .entries
            .len(),
        4
    );
}
#[tokio::test(flavor = "current_thread")]
#[ignore = "Requires a deliberately nonexistent session bus in a private QA directory"]
async fn inactive_service_never_falls_back() {
    let dir = std::path::PathBuf::from(std::env::var_os("PASSWORDS_QA_DIR").unwrap());
    assert!(dir.is_absolute() && dir.is_dir() && !dir.join("not-a-session.sock").exists());
    assert_eq!(
        std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap(),
        format!("unix:path={}/not-a-session.sock", dir.display())
    );
    assert!(matches!(store::load(false).await, Err(Issue::Missing)));
    let dir = tempfile::tempdir().unwrap();
    let scope = web_logins::Scope::unavailable_test_scope(dir.path());
    assert!(
        scope
            .transact(web_logins::Change::Read, None, || true)
            .await
            .is_err()
    );
    assert!(!dir.path().join("login.keyring").exists());
}

#[test]
fn native_keyboard_search_and_secure_submit() {
    use iced::{
        event::Status,
        keyboard::{Key, Modifiers, key::Named},
    };
    let (_t, mut a) = setup(false);
    loaded(&mut a, &synthetic());
    a.size = app::MIN;
    let mut ui = iced_test::Simulator::with_size(Default::default(), a.size, view::root(&a));
    ui.draw(&a.theme());
    ui.click(Id::new("search")).unwrap();
    ui.typewrite("x");
    let messages: Vec<_> = ui.into_messages().collect();
    for m in messages {
        send(&mut a, m)
    }
    assert!(a.query.as_str() == "x");
    let shortcut = |ch: &str| {
        let mut ev = iced_test::simulator::press_key(Key::Character(ch.into()), None);
        if let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { modifiers, .. }) = &mut ev
        {
            *modifiers = Modifiers::CTRL
        }
        app::events(ev, Status::Ignored, iced::window::Id::unique()).unwrap()
    };
    assert!(matches!(shortcut("f"), Msg::Search));
    send(&mut a, shortcut("n"));
    assert_eq!(a.page, Page::Add);
    let escape = iced_test::simulator::press_key(Key::Named(Named::Escape), None);
    send(
        &mut a,
        app::events(escape, Status::Ignored, iced::window::Id::unique()).unwrap(),
    );
    assert_eq!(a.page, Page::Home);
    send(&mut a, shortcut("l"));
    assert!(a.data.is_none() && a.query.is_empty());
    a.has_pin = true;
    send(&mut a, app::input(Field::Old, "111111".into()));
    let mut ui = iced_test::Simulator::with_size(Default::default(), a.size, view::root(&a));
    ui.draw(&a.theme());
    ui.click(Id::new("pin-old")).unwrap();
    ui.tap_key(Key::Named(Named::Enter));
    assert!(ui.into_messages().any(|m| matches!(m, Msg::Open)));
}
#[test]
fn masked_captures_do_not_depend_on_secret_value() {
    let (_t, mut a) = setup(true);
    loaded(&mut a, &synthetic());
    let dir = tempfile::tempdir().unwrap();
    send(&mut a, Msg::Select(0));
    shot(&a, dir.path(), "hidden");
    a.data.as_mut().unwrap().doc.entries[0].value = "X".into();
    shot(&a, dir.path(), "hidden");
    send(&mut a, Msg::Lock);
    a.has_pin = true;
    send(&mut a, app::input(Field::Old, "111111".into()));
    shot(&a, dir.path(), "pin");
    send(&mut a, app::input(Field::Old, "222222".into()));
    shot(&a, dir.path(), "pin");
}
#[test]
fn review_is_explicit_clear_and_reversible() {
    let (_t, mut a) = setup(true);
    loaded(&mut a, &synthetic());
    send(&mut a, Msg::Go(Page::Tools));
    send(&mut a, Msg::Go(Page::Export));
    send(&mut a, Msg::Export);
    assert!(a.page == Page::Export && a.busy.is_none());
    send(&mut a, app::input(Field::New, DEMO.into()));
    send(&mut a, app::input(Field::Confirm, DEMO.into()));
    send(&mut a, Msg::Export);
    assert!(a.page == Page::ConfirmExport && a.busy.is_none());
    click(&mut a, "cancel");
    assert!(a.page == Page::Export && a.pass.is_empty() && a.repeat.is_empty() && a.busy.is_none());
    send(&mut a, Msg::Back);
    receive(&mut a, Outcome::File("test.csv".into()));
    receive(
        &mut a,
        Outcome::Rows(
            exchange::csv(b"url,username,password\nhttps://example.edu,demo,fake").unwrap(),
        ),
    );
    assert!(a.page == Page::Review && a.entries().len() == 5 && a.busy.is_none());
    click(&mut a, "cancel");
    assert!(
        a.page == Page::Tools
            && a.proposal.is_none()
            && a.import.is_none()
            && a.entries().len() == 5
    );
}
#[test]
fn scroll_reaches_save_at_minimum_width() {
    let (_t, mut a) = setup(false);
    loaded(&mut a, &synthetic());
    a.size = app::MIN;
    send(&mut a, Msg::Select(0));
    send(&mut a, Msg::Go(Page::Editor));
    let mut ui = iced_test::Simulator::with_size(Default::default(), a.size, view::root(&a));
    ui.draw(&a.theme());
    ui.point_at(iced::Point::new(8., 250.));
    ui.scroll(iced::mouse::ScrollDelta::Pixels { x: 0., y: -550. });
    ui.draw(&a.theme());
    ui.click(Id::new("save")).unwrap();
    assert!(ui.into_messages().any(|m| matches!(m, Msg::Save)))
}
#[tokio::test(flavor = "current_thread")]
#[ignore = "Private deliberately missing bus, no installed provider"]
async fn entrypoint_and_failed_save_clear_state() {
    let dir = std::path::PathBuf::from(std::env::var_os("PASSWORDS_QA_DIR").unwrap());
    assert!(dir.is_absolute() && !dir.join("not-a-session.sock").exists());
    assert_eq!(
        std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap(),
        format!("unix:path={}/not-a-session.sock", dir.display())
    );
    use iced::futures::StreamExt;
    async fn finish(a: &mut App, task: iced::Task<Msg>) {
        let mut stream = iced_runtime::task::into_stream(task).unwrap();
        while let Some(action) = stream.next().await {
            if let iced_runtime::Action::Output(m) = action {
                send(a, m);
                if a.busy.is_none() {
                    break;
                }
            }
        }
    }
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("fixture");
    let _lock = guard::secure_dir(&dir).unwrap();
    let (mut a, task) = App::new(
        SingleInstance::standalone(),
        Some(false),
        guard::Guard::at(dir),
    );
    assert!(a.data.is_none() && a.busy.is_some());
    finish(&mut a, task).await;
    assert!(a.page == Page::Problem(Issue::Missing) && !a.sensitive());
    loaded(&mut a, &synthetic());
    send(&mut a, Msg::Select(1));
    send(&mut a, Msg::Go(Page::Editor));
    send(&mut a, app::input(Field::Value, String::new()));
    send(&mut a, Msg::Save);
    assert!(a.busy.is_none() && a.page == Page::Editor);
    send(&mut a, app::input(Field::Value, DEMO.into()));
    let task = a.update(Msg::Save);
    assert!(a.busy.is_some());
    finish(&mut a, task).await;
    assert!(
        a.page == Page::Problem(Issue::Missing)
            && !a.sensitive()
            && a.edit.value.is_empty()
            && a.data.is_none()
    );
}

async fn finish_task(a: &mut App, task: iced::Task<Msg>) {
    use iced::futures::StreamExt;
    let Some(mut stream) = iced_runtime::task::into_stream(task) else {
        return;
    };
    while let Some(action) = stream.next().await {
        if let iced_runtime::Action::Output(m) = action {
            send(a, m);
            if a.busy.is_none() {
                break;
            }
        }
    }
}
async fn native_msg(a: &mut App, m: Msg) {
    let t = a.update(m);
    finish_task(a, t).await
}
fn shared_test_item() -> web_logins::Login {
    web_logins::Login {
        id: String::new(),
        title: "Field Journal".into(),
        origin: "https://journal.example.org".into(),
        username: "reader@example.org".into(),
        password: DEMO.into(),
    }
}
async fn shared_setup(dark: bool) -> (tempfile::TempDir, App) {
    let (t, mut a) = setup(dark);
    let scope = web_logins::Scope::synthetic();
    let empty = scope
        .transact(web_logins::Change::Read, None, || true)
        .await
        .unwrap();
    let record = scope
        .transact(
            web_logins::Change::Write(shared_test_item()),
            Some(empty.version),
            || true,
        )
        .await;
    a.scope = Some(scope);
    receive(
        &mut a,
        Outcome::Opened(
            Snapshot::decode(Some(&synthetic().encode().unwrap())).unwrap(),
            record,
        ),
    );
    assert!(a.web.as_ref().is_some_and(|w| w.rows.len() == 1));
    (t, a)
}
#[tokio::test(flavor = "current_thread")]
async fn website_entry_editor_reopen_and_delete() {
    use web_logins::Change;
    let (_t, mut a) = shared_setup(false).await;
    let other = a.scope.clone().unwrap();
    assert_eq!(a.entries().len(), 6);
    click(&mut a, "item-5");
    assert!(a.shared());
    click(&mut a, "edit");
    assert!(a.writing_web);
    send(&mut a, app::input(Field::Account, "renamed".into()));
    native_msg(&mut a, Msg::Save).await;
    assert!(a.page == Page::Home && a.web.is_some());
    let b = other.transact(Change::Read, None, || true).await.unwrap();
    assert_eq!(b.rows.len(), 1);
    assert!(b.rows[0].username == "renamed");
    click(&mut a, "add");
    click(&mut a, "kind-login");
    assert!(a.writing_web);
    for (f, v) in [
        (Field::Name, "Paper"),
        (Field::Site, "https://example.edu/studio"),
        (Field::Account, "reader"),
        (Field::Value, "generated example"),
    ] {
        send(&mut a, app::input(f, v.into()))
    }
    native_msg(&mut a, Msg::Save).await;
    let b = other.transact(Change::Read, None, || true).await.unwrap();
    assert!(b.rows.len() == 2 && b.rows[1].origin == "https://example.edu");
    assert_eq!(a.private().len(), 5);
    native_msg(&mut a, Msg::Select(6)).await;
    assert!(a.shared());
    click(&mut a, "ask-delete");
    native_msg(&mut a, Msg::Delete).await;
    let b = other.transact(Change::Read, None, || true).await.unwrap();
    assert_eq!(b.rows.len(), 1);
    other
        .transact(
            Change::Remove(b.rows[0].id.clone()),
            Some(b.version),
            || true,
        )
        .await
        .unwrap();
    native_msg(&mut a, Msg::Regain).await;
    assert!(a.web.as_ref().unwrap().rows.is_empty() && a.private().len() == 5);
}
#[tokio::test(flavor = "current_thread")]
async fn private_items_stay_private_until_explicit_review() {
    let (_t, mut a) = shared_setup(false).await;
    for e in a.private().iter().take(4) {
        assert!(web_ui::to_row(e, false).is_err())
    }
    let origin = a.private()[0].otp.clone();
    click(&mut a, "item-0");
    click(&mut a, "ask-publish");
    assert_eq!(a.page, Page::Publish);
    click(&mut a, "cancel");
    assert_eq!(a.web.as_ref().unwrap().rows.len(), 1);
    click(&mut a, "ask-publish");
    native_msg(&mut a, Msg::Publish).await;
    assert_eq!(a.web.as_ref().unwrap().rows.len(), 2);
    assert!(a.web.as_ref().unwrap().rows[1].otp.is_empty() && a.private()[0].otp == origin);
    click(&mut a, "add");
    click(&mut a, "kind-private");
    assert!(!a.writing_web);
    send(&mut a, Msg::Lock);
    assert!(a.web.is_none() && a.entries().is_empty());
}
#[tokio::test(flavor = "current_thread")]
async fn stale_editor_does_not_resurrect_login() {
    let (_t, mut a) = shared_setup(true).await;
    let b = a.scope.clone().unwrap();
    let old = a.web.as_ref().unwrap();
    b.transact(
        web_logins::Change::Remove(old.rows[0].id.clone()),
        Some(old.version),
        || true,
    )
    .await
    .unwrap();
    native_msg(&mut a, Msg::Select(5)).await;
    assert!(a.page == Page::Home && a.entries().len() == 5);
    native_msg(&mut a, Msg::ReloadWeb).await;
    assert!(a.web.is_some());
}
#[tokio::test(flavor = "current_thread")]
#[ignore = "Synthetic paired UI screenshots only"]
async fn paired_gallery() {
    let out = std::path::PathBuf::from(std::env::var_os("PASSWORDS_QA_DIR").unwrap());
    for (dark, label) in [(false, "light"), (true, "dark")] {
        let cap = |a: &App, state: &str| shot(a, &out, &format!("pair-{label}-{state}"));
        let (_tmp, mut a) = shared_setup(dark).await;
        cap(&a, "home");
        a.size = app::MIN;
        cap(&a, "compact");
        a.size = app::SIZE;
        click(&mut a, "item-5");
        cap(&a, "detail");
        click(&mut a, "edit");
        cap(&a, "edit");
        click(&mut a, "back");
        click(&mut a, "ask-delete");
        cap(&a, "delete");
        click(&mut a, "cancel");
        click(&mut a, "back");
        click(&mut a, "add");
        cap(&a, "add");
        click(&mut a, "kind-login");
        cap(&a, "create");
        click(&mut a, "back");
        click(&mut a, "item-0");
        click(&mut a, "ask-publish");
        cap(&a, "publish");
        click(&mut a, "cancel");
        click(&mut a, "back");
        click(&mut a, "settings");
        cap(&a, "tools");
        click(&mut a, "pin");
        cap(&a, "pin");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn deleted_while_editing_requires_reopen() {
    let (_t, mut a) = shared_setup(false).await;
    let b = a.scope.clone().unwrap();
    click(&mut a, "item-5");
    click(&mut a, "edit");
    assert!(a.writing_web);
    let web = a.web.as_ref().unwrap();
    b.transact(
        web_logins::Change::Remove(web.rows[0].id.clone()),
        Some(web.version),
        || true,
    )
    .await
    .unwrap();
    native_msg(&mut a, Msg::Save).await;
    assert!(a.data.is_none() && a.web.is_none() && a.page == Page::Locked);
    assert!(
        b.transact(web_logins::Change::Read, None, || true)
            .await
            .unwrap()
            .rows
            .is_empty()
    );
}
