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
fn place(a: &App, id: &str) -> Option<iced::Rectangle> {
    let mut ui = iced_test::Simulator::with_size(Default::default(), a.size, view::root(a));
    ui.find(Id::from(id.to_owned())).unwrap().visible_bounds()
}
#[test]
fn copying_leaves_the_page_in_place() {
    let (_tmp, mut a) = setup(false);
    loaded(&mut a, &synthetic());
    send(&mut a, Msg::Select(0));
    let before = place(&a, "copy");
    assert!(before.is_some());
    send(&mut a, Msg::Copy(Field::Value));
    assert!(a.busy.is_some());
    assert_eq!(place(&a, "copy"), before);
    receive(&mut a, Outcome::Copied(true));
    assert_eq!(a.toasts.len(), 1);
    assert_eq!(place(&a, "copy"), before);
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
    d.entries[0].name = "Café Zürich".into();
    d.entries[0].account = "ben".into();
    assert!(d.entries[0].matches("ben cafe") && !d.entries[0].matches("ben bar"));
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
fn a_large_browser_export_fits_and_is_not_added_twice() {
    let export = |value: &str| {
        let rows: String = (0..3000)
            .map(|i| format!("https://site{i}.example.org/login,demo,{value}\n"))
            .collect();
        exchange::csv(format!("url,username,password\n{rows}").as_bytes()).unwrap()
    };
    let mut d = Document::default();
    let file = export("test");
    let new = d.merge(file.rows, &[], file.left).unwrap();
    assert_eq!((new.items.len(), new.left.rows()), (3000, 0));
    d.entries = new.items.clone();
    let mut d = Document::decode(&d.encode().unwrap()).unwrap();
    d.entries.reverse();
    let file = export("other");
    let again = d.merge(file.rows, &[], file.left).unwrap();
    assert_eq!((again.items.len(), again.left.differs), (0, 3000));
}
#[test]
fn browser_exports_skip_and_count_what_cannot_be_used() {
    let chrome = "\u{feff}name,url,username,password,note\r\n\
        Atlas,https://EXAMPLE.org/login?next=%2F,demo@example.org,test,\r\n\
        \"Hello, club\",https://example.com:8443/x#top,guest,\"a,\"\"b\",\"two\nlines\"\r\n\
        Again,https://example.com:8443/other,guest,test,\r\n\
        Router,http://192.0.2.1/,admin,test,\r\n\
        App,android://hash@org.example/,demo,test,\r\n\
        Empty,https://example.net/,demo,,\r\n\
        \"Broken\"x,https://example.net/,demo,test,\r\n";
    let file = exchange::csv(chrome.as_bytes()).unwrap();
    let d = synthetic();
    let proposal = d.merge(file.rows, &[], file.left).unwrap();
    let new = &proposal.items[..];
    assert!(new.len() == 1 && new[0].value == "a,\"b" && new[0].site == "https://example.com:8443");
    let left = model::Left {
        differs: 2,
        address: 2,
        unusable: 2,
        details: 1,
        ..model::Left::default()
    };
    assert_eq!(proposal.left, left);

    let firefox = "\"url\",\"username\",\"password\",\"httpRealm\",\"formActionOrigin\",\"guid\",\"timeCreated\",\"timeLastUsed\",\"timePasswordChanged\"\n\
        \"https://example.net\",\"demo\",\"test\",,\"https://example.net\",\"{1}\",\"1\",\"1\",\"1\"\n";
    let file = exchange::csv(firefox.as_bytes()).unwrap();
    assert!(file.rows.len() == 1 && file.left == model::Left::default());
    let long = format!(
        "name,url,username,password\n{},https://example.org,demo,test\n ,https://example.net,demo,test\n",
        "あ".repeat(33)
    );
    let titles = exchange::csv(long.as_bytes()).unwrap();
    assert!(titles.rows.len() == 2 && titles.rows[0].name == "https://example.org");
    assert_eq!((titles.left.details, titles.left.missed()), (1, 1));
    for bad in [
        "url,password\nhttps://example.org,x",
        "url,username,password\nhttps://example.org,user,\"abc",
    ] {
        assert!(exchange::csv(bad.as_bytes()).is_err())
    }

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("export.csv");
    std::fs::write(&path, "changed since").unwrap();
    assert!(exchange::remove(&path, &file.digest).is_err() && path.exists());
    std::fs::write(&path, firefox).unwrap();
    assert!(exchange::remove(&path, &file.digest).is_ok() && !path.exists());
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
    attrs.insert("xdg:schema".into(), "org.freedesktop.Secret.Generic".into());
    assert!(store::owned(store::LABEL, &attrs));
    attrs.insert("application".into(), "org.example.Other".into());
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
        Outcome::Logins(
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

#[test]
fn empty_keyring_action_at_idle_deadline_resumes_once_after_unlock() {
    for id in ["add", "pick"] {
        let (_tmp, mut a) = setup(false);
        loaded(&mut a, &Document::default());
        a.last -= app::IDLE;
        click(&mut a, id);
        assert!(a.page == Page::Locked && a.data.is_none() && a.busy.is_none());
        click(&mut a, "open");
        receive(&mut a, Outcome::Vault(Err(store::Issue::Locked)));
        click(&mut a, "open");
        loaded(&mut a, &Document::default());
        if id == "add" {
            assert_eq!(a.page, Page::Add);
        } else {
            assert_eq!(a.working(), Some("Choose a file…"));
        }
        send(&mut a, Msg::Lock);
        loaded(&mut a, &Document::default());
        assert!(a.page == Page::Home && a.busy.is_none());
    }
}
