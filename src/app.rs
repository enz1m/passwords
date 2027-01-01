use crate::{
    exchange,
    guard::{self, Guard},
    model::*,
    otp,
    store::{self, Issue, Snapshot},
};
use crate::{
    web_logins::{self, Change, Scope},
    web_ui::{self, Library},
};
use enzui_core::{
    portal::session_monitor,
    theme_file::integration::{ThemeEvent, ThemeIntegration},
};
use enzui_security::secret::SecretText;
use enzui_widgets::{
    modal_host::{ModalFocusLifecycle, ModalHostEvent},
    save_changes_dialog::{SaveChangesAction, SaveChangesEvent, save_changes_action_id},
    single_instance::SingleInstance,
    title_bar_gesture::WindowCommand,
    toast::ToastTone,
    toast_host::{ToastEvent, ToastHost, ToastSpec},
};
use iced::{
    Size, Subscription, Task,
    keyboard::{Key, key::Named},
    widget::text_editor,
    window,
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroize;

pub const SIZE: Size = Size::new(384., 556.);
pub const MIN: Size = Size::new(320., 408.);
pub const IDLE: i64 = 120;
const COPYING: &str = "Copying securely…";
pub const DRAFT_KEPT: &str = "Your unsaved item is kept and returns when you unlock.";
pub const DRAFT_DIALOG: &str = "passwords-unsaved";
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn boot() -> i64 {
    rustix::time::clock_gettime(rustix::time::ClockId::Boottime).tv_sec
}
async fn deadline(at: i64) {
    use rustix::time::{
        Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create,
        timerfd_settime,
    };
    let timer = timerfd_create(
        TimerfdClockId::Boottime,
        TimerfdFlags::CLOEXEC | TimerfdFlags::NONBLOCK,
    );
    if let Ok(fd) = timer
        && timerfd_settime(
            &fd,
            TimerfdTimerFlags::ABSTIME,
            &Itimerspec {
                it_interval: Timespec::default(),
                it_value: Timespec {
                    tv_sec: at,
                    tv_nsec: 0,
                },
            },
        )
        .is_ok()
        && let Ok(fd) = async_io::Async::new_nonblocking(fd)
        && fd.readable().await.is_ok()
    {
        return;
    }
    tokio::time::sleep(Duration::from_secs((at - boot()).max(0) as u64)).await
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Locked,
    Problem(Issue),
    Fatal,
    Home,
    Add,
    Editor,
    Detail,
    Delete,
    Publish,
    Tools,
    Pin,
    RemovePin,
    Export,
    ConfirmExport,
    Import,
    Review,
    Exported,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Name,
    Site,
    Account,
    Value,
    Seed,
    Filter,
    Old,
    New,
    Confirm,
    Code,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leave {
    Back,
    Close,
}
/// A browser's password export whose logins are imported.
pub struct Exported {
    pub path: PathBuf,
    pub digest: [u8; 32],
    /// Rows that hold something only this file has.
    pub missed: usize,
}
/// An unsaved item held out of sight while the app is locked.
struct Draft {
    edit: Entry,
    web: bool,
}
#[derive(Clone)]
pub enum Msg {
    Ask(SaveChangesEvent),
    AboutMenu(bool),
    AppAbout(enzui_widgets::about_dialog::AboutAction),
    NewPrivate,
    Publish,
    ReloadWeb,
    Regain,
    Toast(ToastEvent),
    Input(Field, Text),
    Toggle(Field),
    Note(text_editor::Action),
    /// Copies the selected part of the note, or cuts it.
    CopyNote {
        cut: bool,
    },
    /// `cut` holds the copied text when it is to be deleted.
    NoteCopied {
        cut: Option<SecretText>,
        copied: bool,
    },
    Create(Kind),
    Select(usize),
    Copy(Field),
    Go(Page),
    Back,
    Lock,
    Refresh,
    Activity,
    Mask,
    Desktop,
    Theme(Box<ThemeEvent>),
    Win(WindowCommand),
    Close,
    Resize(Size),
    Scrolled(f32),
    Session(session_monitor::SessionEvent),
    Open,
    Save,
    Generate,
    Delete,
    Pin,
    Pick,
    Review,
    Import,
    Export,
    ConfirmExport,
    DeleteExported,
    Search,
    Done(u64, Arc<Mutex<Option<Outcome>>>),
}
impl std::fmt::Debug for Msg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Passwords event")
    }
}
pub enum Outcome {
    Opened(Snapshot, web_logins::Result<web_logins::Snapshot>),
    Web(web_logins::Result<web_logins::Snapshot>, bool),
    Vault(std::result::Result<Snapshot, Issue>),
    PinAccepted,
    PinChanged(bool),
    File(PathBuf),
    Rows(Vec<Entry>),
    Logins(exchange::Logins),
    Deleted(Result<()>),
    Exported,
    Copied(bool),
    Notice(&'static str),
}
enum AfterUnlock {
    Add,
    Import,
}
pub struct App {
    pub scope: Option<Scope>,
    pub web: Option<Library>,
    pub about_menu: bool,
    pub about_open: bool,
    pub writing_web: bool,
    pub page: Page,
    pub size: Size,
    /// How far the current page is scrolled, and the item list behind it.
    pub scroll: f32,
    listed: f32,
    pub has_pin: bool,
    pub data: Option<Snapshot>,
    pub edit: Entry,
    pub selected: Option<usize>,
    pub revealed: Option<Field>,
    pub query: Text,
    pub old: Text,
    pub pass: Text,
    pub repeat: Text,
    pub note: Option<text_editor::Content>,
    pub import: Option<PathBuf>,
    pub proposal: Option<Proposal>,
    pub exported: Option<Exported>,
    pub token: Option<otp::Token>,
    pub time: u64,
    pub message: Option<&'static str>,
    /// Short confirmations, which never move the page.
    pub toasts: ToastHost,
    pub busy: Option<&'static str>,
    pub last: i64,
    pub asking: Option<(Leave, ModalFocusLifecycle)>,
    held: Option<Draft>,
    after_unlock: Option<AfterUnlock>,
    closing: bool,
    pub generation: u64,
    cancel: Option<iced::task::Handle>,
    desktop: SingleInstance,
    guard: Guard,
    themes: ThemeIntegration,
    system_prompt: bool,
}
pub fn input(field: Field, s: String) -> Msg {
    Msg::Input(field, text(s))
}
fn focus(id: &'static str) -> Task<Msg> {
    iced::advanced::widget::operate(enzui_core::focus::focus_and_reveal_id(
        iced::advanced::widget::Id::new(id),
    ))
}
pub(crate) fn events(
    event: iced::Event,
    status: iced::event::Status,
    _: window::Id,
) -> Option<Msg> {
    use iced::{Event, keyboard::Event::KeyPressed, window::Event as W};
    match event {
        Event::Window(W::Focused) => Some(Msg::Regain),
        Event::Window(W::Unfocused) => Some(Msg::Mask),
        Event::Window(W::CloseRequested) => Some(Msg::Close),
        Event::Window(W::Resized(s)) => Some(Msg::Resize(s)),
        Event::Keyboard(KeyPressed {
            key,
            modifiers,
            repeat: false,
            ..
        }) if modifiers.control() && !modifiers.alt() && !modifiers.logo() => match key {
            Key::Character(k) => Some(match k.to_ascii_lowercase().as_str() {
                "q" => Msg::Close,
                "l" => Msg::Lock,
                "n" => Msg::Go(Page::Add),
                "f" => Msg::Search,
                _ => Msg::Activity,
            }),
            _ => Some(Msg::Activity),
        },
        Event::Keyboard(KeyPressed {
            key: Key::Named(Named::Escape),
            ..
        }) if status == iced::event::Status::Ignored => Some(Msg::Back),
        Event::Keyboard(KeyPressed { .. })
        | Event::Mouse(
            iced::mouse::Event::ButtonPressed(_) | iced::mouse::Event::WheelScrolled { .. },
        )
        | Event::Touch(iced::touch::Event::FingerPressed { .. }) => Some(Msg::Activity),
        _ => None,
    }
}
impl App {
    pub fn base(desktop: SingleInstance, dark: Option<bool>, guard: Guard) -> (Self, Task<Msg>) {
        let (mut themes, t) = ThemeIntegration::boot();
        if let Some(d) = dark {
            themes.set_mode_override(Some(if d {
                enzui_theme::EnzThemeMode::Dark
            } else {
                enzui_theme::EnzThemeMode::Light
            }));
        }
        let mut a = Self {
            scope: Scope::current(),
            web: None,
            about_menu: false,
            about_open: false,
            writing_web: false,
            page: Page::Locked,
            size: SIZE,
            scroll: 0.,
            listed: 0.,
            has_pin: false,
            data: None,
            edit: Entry::default(),
            selected: None,
            revealed: None,
            query: text(""),
            old: text(""),
            pass: text(""),
            repeat: text(""),
            note: None,
            import: None,
            proposal: None,
            exported: None,
            token: None,
            time: now(),
            message: None,
            toasts: ToastHost::new().id_prefix("passwords-toast"),
            busy: None,
            last: boot(),
            asking: None,
            held: None,
            after_unlock: None,
            closing: false,
            generation: 0,
            cancel: None,
            desktop,
            guard,
            themes,
            system_prompt: false,
        };
        a.refresh_gate();
        (a, t.map(|v| Msg::Theme(Box::new(v))))
    }
    pub fn new(desktop: SingleInstance, dark: Option<bool>, guard: Guard) -> (Self, Task<Msg>) {
        let (mut s, t) = Self::base(desktop, dark, guard);
        let open = if s.page == Page::Locked && !s.has_pin {
            s.connect()
        } else if s.asks_pin() {
            focus("pin-old")
        } else {
            Task::none()
        };
        (s, Task::batch([t, open]))
    }
    fn refresh_gate(&mut self) {
        match self.guard.enabled() {
            Ok(has) => self.has_pin = has,
            Err(_) => {
                self.has_pin = true;
                self.page = Page::Fatal
            }
        }
    }
    pub fn theme(&self) -> iced::Theme {
        self.themes.iced_theme()
    }
    pub fn private(&self) -> &[Entry] {
        self.data.as_ref().map_or(&[], |s| &s.doc.entries)
    }
    pub fn entries(&self) -> Vec<&Entry> {
        self.private()
            .iter()
            .chain(self.web.iter().flat_map(|b| b.rows.iter()))
            .collect()
    }
    pub fn public_index(&self, i: usize) -> bool {
        i.checked_sub(self.private().len())
            .is_some_and(|i| self.web.as_ref().is_some_and(|b| i < b.rows.len()))
    }
    pub fn shared(&self) -> bool {
        self.selected.is_some_and(|i| self.public_index(i))
    }
    pub fn item(&self) -> Option<&Entry> {
        self.entries().get(self.selected?).copied()
    }
    fn stale(&self) -> bool {
        self.scope
            .as_ref()
            .zip(self.web.as_ref())
            .is_some_and(|(scope, b)| !scope.valid(b.version))
    }
    fn website(&mut self, change: Change) -> Task<Msg> {
        let Some(scope) = self.scope.clone() else {
            return self.say("Website sharing unavailable on this desktop.");
        };
        let write = !matches!(change, Change::Read);
        let expected = if write {
            let Some(web) = self.web.as_ref() else {
                return self.say("Reload shared logins first.");
            };
            Some(web.version)
        } else {
            None
        };
        let until = self.last + IDLE;
        self.run(
            if write {
                "Saving shared login…"
            } else {
                "Refreshing shared logins…"
            },
            async move {
                Outcome::Web(
                    scope.transact(change, expected, || boot() < until).await,
                    write,
                )
            },
        )
    }
    fn publish(&mut self) -> Task<Msg> {
        let Some(e) = self.item() else {
            return Task::none();
        };
        if self.shared() || e.kind != Kind::Login {
            return Task::none();
        }
        let mut e = e.clone();
        e.otp.zeroize();
        match web_ui::to_row(&e, false) {
            Ok(row) => self.website(Change::Write(row)),
            Err(e) => self.say(e),
        }
    }
    pub fn ticking(&self) -> bool {
        self.page == Page::Detail && self.revealed == Some(Field::Code) && self.token.is_some()
    }
    pub fn sensitive(&self) -> bool {
        self.data.is_some() || self.busy.is_some() || !self.old.is_empty()
    }
    /// The form's contents, including a note that is still in its editor.
    fn typed(&self) -> Entry {
        let mut e = self.edit.clone();
        if let Some(buf) = &self.note {
            e.value.zeroize();
            e.value = buf.text();
        }
        e
    }
    pub fn has_unsaved_editor_draft(&self) -> bool {
        let e = self.typed();
        let blank = Entry::default();
        let saved = self.item().unwrap_or(&blank);
        self.page == Page::Editor
            && (e.name != saved.name
                || e.site != saved.site
                || e.account != saved.account
                || e.value.trim_end_matches('\n') != saved.value.trim_end_matches('\n')
                || e.otp != saved.otp)
    }
    fn can_save(&self) -> bool {
        let mut e = self.typed();
        self.page == Page::Editor
            && if self.writing_web {
                web_ui::to_row(&e, self.selected.is_some()).is_ok()
            } else {
                e.fresh().is_ok()
            }
    }
    pub fn subscriptions(&self) -> Subscription<Msg> {
        let mut s = vec![
            self.themes.subscription().map(|t| Msg::Theme(Box::new(t))),
            self.desktop.subscription(|_| Msg::Desktop),
            iced::event::listen_with(events),
        ];
        if self.sensitive() {
            s.push(session_monitor::subscription().map(Msg::Session));
            s.push(Subscription::run_with(self.last + IDLE, |&at| {
                iced::futures::stream::once(async move {
                    deadline(at).await;
                    Msg::Refresh
                })
            }));
        }
        if self.toasts.next_expiry().is_some() {
            s.push(
                iced::time::every(Duration::from_millis(250))
                    .map(|now| Msg::Toast(ToastEvent::Tick(now))),
            )
        }
        if self.ticking() {
            s.push(iced::time::every(Duration::from_secs(1)).map(|_| Msg::Refresh))
        }
        Subscription::batch(s)
    }
    fn mask(&mut self) {
        if let Some(buf) = self.note.take() {
            self.edit.value.zeroize();
            self.edit.value = buf.text();
        }
        self.revealed = None;
    }
    fn change(&mut self, p: Page) {
        if p != self.page {
            if self.page == Page::Home {
                self.listed = self.scroll
            }
            self.scroll = if p == Page::Home { self.listed } else { 0. }
        }
        self.mask();
        self.message = None;
        self.asking = None;
        if p != Page::Editor {
            self.edit = Entry::default();
            self.writing_web = false
        }
        if p != Page::Detail {
            self.token = None
        }
        if p != Page::ConfirmExport {
            self.old.zeroize();
            self.pass.zeroize();
            self.repeat.zeroize()
        }
        if p != Page::Import {
            self.import = None
        }
        if p != Page::Review {
            self.proposal = None
        }
        if !matches!(p, Page::Review | Page::Exported) {
            self.exported = None
        }
        if !matches!(
            p,
            Page::Editor | Page::Detail | Page::Delete | Page::Publish
        ) {
            self.selected = None
        }
        self.page = p;
        if p == Page::Detail {
            self.token = self
                .item()
                .filter(|e| !e.otp.is_empty())
                .and_then(|e| otp::parse(&e.otp).ok())
        }
    }
    fn lock(&mut self) {
        self.after_unlock = None;
        self.system_prompt = false;
        let applying = self.busy == Some(PIN_WORK);
        if !applying {
            if let Some(h) = self.cancel.take() {
                h.abort()
            }
            self.generation = self.generation.wrapping_add(1);
            self.busy = None;
        }
        self.closing = false;
        if self.has_unsaved_editor_draft() {
            self.mask();
            self.held = Some(Draft {
                edit: std::mem::take(&mut self.edit),
                web: self.writing_web,
            });
        }
        self.change(Page::Locked);
        self.query.zeroize();
        self.data = None;
        self.web = None;
        self.refresh_gate();
        self.note_draft()
    }
    fn note_draft(&mut self) {
        if self.held.is_some() {
            self.message = Some(DRAFT_KEPT)
        }
    }
    fn resume(&mut self) -> Task<Msg> {
        let action = self.after_unlock.take();
        let Some(draft) = self.held.take() else {
            return match action {
                Some(AfterUnlock::Add) => self.navigate(Page::Add),
                Some(AfterUnlock::Import) => self.pick(),
                None => Task::none(),
            };
        };
        let message = self.message;
        self.selected = self
            .entries()
            .iter()
            .position(|e| e.id == draft.edit.id)
            .filter(|&i| self.public_index(i) == draft.web);
        self.change(Page::Editor);
        self.edit = draft.edit;
        self.writing_web = draft.web;
        self.message = message;
        focus("name")
    }
    fn leave(&mut self, to: Leave) -> Task<Msg> {
        if self.held.is_some() || self.has_unsaved_editor_draft() {
            let action = if self.can_save() {
                SaveChangesAction::SaveAll
            } else {
                SaveChangesAction::Cancel
            };
            let (lifecycle, operation) = ModalFocusLifecycle::open_at(
                DRAFT_DIALOG,
                None,
                save_changes_action_id(DRAFT_DIALOG, action),
            );
            self.asking = Some((to, lifecycle));
            return iced::advanced::widget::operate(operation);
        }
        self.finish(to)
    }
    fn finish(&mut self, to: Leave) -> Task<Msg> {
        match to {
            Leave::Back => self.back(),
            Leave::Close => {
                self.lock();
                iced::exit()
            }
        }
    }
    fn answer(&mut self, event: SaveChangesEvent) -> Task<Msg> {
        let Some((to, lifecycle)) = self.asking.take() else {
            return Task::none();
        };
        let step = match event {
            SaveChangesEvent::Action(SaveChangesAction::Cancel) => return Task::none(),
            SaveChangesEvent::Action(SaveChangesAction::Discard) => return self.finish(to),
            SaveChangesEvent::Action(SaveChangesAction::SaveAll) => {
                if self.page == Page::Locked && self.has_pin {
                    return focus("pin-old");
                }
                if self.page != Page::Editor {
                    return self.update(Msg::Open);
                }
                let task = self.update(Msg::Save);
                self.closing = to == Leave::Close && self.busy.is_some();
                return task;
            }
            SaveChangesEvent::FocusNext => ModalHostEvent::FocusNext,
            SaveChangesEvent::FocusPrevious => ModalHostEvent::FocusPrevious,
        };
        let task = lifecycle.reduce(step).into_task();
        self.asking = Some((to, lifecycle));
        task
    }
    fn run(
        &mut self,
        label: &'static str,
        f: impl Future<Output = Outcome> + Send + 'static,
    ) -> Task<Msg> {
        self.mask();
        self.busy = Some(label);
        self.message = None;
        self.generation = self.generation.wrapping_add(1);
        let id = self.generation;
        let (task, h) =
            Task::perform(f, move |r| Msg::Done(id, Arc::new(Mutex::new(Some(r))))).abortable();
        self.cancel = Some(h);
        task
    }
    fn connect(&mut self) -> Task<Msg> {
        let prompt = self.system_prompt;
        let web = self.scope.clone();
        self.run("Opening Login…", async move {
            match (store::load(prompt).await, web) {
                (Ok(local), Some(scope)) => {
                    Outcome::Opened(local, scope.transact(Change::Read, None, || true).await)
                }
                (other, _) => Outcome::Vault(other),
            }
        })
    }
    fn commit(&mut self, d: Document) -> Task<Msg> {
        let Some(snap) = &self.data else {
            return Task::none();
        };
        let rev = snap.stamp;
        match d.encode() {
            Err(e) => self.say(e),
            Ok(raw) => self.run("Saving to Login…", async move {
                Outcome::Vault(store::commit(rev, raw).await)
            }),
        }
    }
    fn say(&mut self, line: &'static str) -> Task<Msg> {
        self.message = Some(line);
        Task::none()
    }
    fn confirm(&mut self, tone: ToastTone, line: &'static str) {
        self.toasts.push(
            ToastSpec::new(crate::i18n::tr(line))
                .tone(tone)
                .coalesce_key("confirmation"),
        );
    }
    /// The work that takes over the page. Copying leaves the page as it is.
    pub fn working(&self) -> Option<&'static str> {
        self.busy.filter(|label| *label != COPYING)
    }
    fn done(&mut self, value: Outcome) -> Task<Msg> {
        self.cancel = None;
        self.busy = None;
        let closing = std::mem::take(&mut self.closing);
        if closing && matches!(value, Outcome::Vault(Ok(_)) | Outcome::Web(Ok(_), _)) {
            self.edit = Entry::default();
            self.change(Page::Home);
            return self.finish(Leave::Close);
        }
        match value {
            Outcome::Opened(local, result) => {
                self.system_prompt = false;
                self.data = Some(local);
                self.change(Page::Home);
                match result {
                    Ok(s) => self.web = Some(s.into()),
                    Err(err) => {
                        self.web = None;
                        self.message = Some(err)
                    }
                }
                return self.resume();
            }
            Outcome::Web(Err(e), true) if self.page == Page::Editor => self.message = Some(e),
            Outcome::Web(result, write) => {
                self.change(Page::Home);
                self.query.zeroize();
                match result {
                    Ok(s) => {
                        self.web = Some(s.into());
                        if write {
                            self.confirm(ToastTone::Success, "Shared logins updated.")
                        }
                    }
                    Err(e) => {
                        self.web = None;
                        self.message = Some(e)
                    }
                }
            }
            Outcome::Vault(Err(e)) => {
                let action = self.after_unlock.take();
                self.lock();
                if e == Issue::Locked {
                    self.after_unlock = action;
                }
                if self.page != Page::Fatal {
                    self.change(Page::Problem(e));
                    self.note_draft()
                }
                self.system_prompt = e == Issue::Locked
            }
            Outcome::Vault(Ok(snapshot)) => {
                let changed = self.data.is_some();
                self.system_prompt = false;
                self.data = Some(snapshot);
                let exported = self.exported.take();
                self.change(Page::Home);
                self.query.zeroize();
                if exported.is_some() {
                    self.change(Page::Exported);
                    self.exported = exported;
                    return Task::none();
                }
                if changed {
                    self.confirm(ToastTone::Success, "Saved to Login.")
                }
                return self.resume();
            }
            Outcome::PinAccepted => return self.connect(),
            Outcome::PinChanged(enabled) => {
                self.has_pin = enabled;
                self.change(Page::Tools);
                self.confirm(
                    ToastTone::Success,
                    if enabled {
                        "App PIN updated."
                    } else {
                        "App PIN removed."
                    },
                )
            }
            Outcome::File(p) => {
                self.change(Page::Import);
                self.import = Some(p)
            }
            Outcome::Rows(rows) => {
                if let Some(d) = &self.data {
                    match d.doc.merge(rows, &[], Left::default()) {
                        Ok(v) if v.items.is_empty() => self.message = Some(NOTHING_NEW),
                        Ok(v) => {
                            self.change(Page::Review);
                            self.proposal = Some(v)
                        }
                        Err(e) => self.message = Some(e),
                    }
                }
            }
            Outcome::Logins(file) => {
                let shared = self.web.as_ref().map_or(&[][..], |web| &web.rows);
                if let (Some(d), Some(path)) = (&self.data, self.import.clone()) {
                    match d.doc.merge(file.rows, shared, file.left) {
                        Ok(v) => {
                            self.change(Page::Review);
                            self.exported = Some(Exported {
                                path,
                                digest: file.digest,
                                missed: v.left.missed(),
                            });
                            self.proposal = Some(v)
                        }
                        Err(e) => self.message = Some(e),
                    }
                }
            }
            Outcome::Deleted(result) => match result {
                Ok(()) => {
                    self.change(Page::Home);
                    self.confirm(ToastTone::Success, "The exported file was deleted.")
                }
                Err(e) => self.message = Some(e),
            },
            Outcome::Exported => {
                self.change(Page::Tools);
                self.confirm(ToastTone::Success, "Encrypted backup saved.")
            }
            Outcome::Copied(copied) => self.copied(copied),
            Outcome::Notice(e) => {
                self.old.zeroize();
                self.pass.zeroize();
                self.repeat.zeroize();
                if self.page == Page::ConfirmExport {
                    self.change(Page::Export)
                }
                self.message = Some(e)
            }
        }
        Task::none()
    }
    fn start_open(&mut self) -> Task<Msg> {
        if self.guard.enabled() != Ok(self.has_pin) {
            self.lock();
            return Task::none();
        }
        if !self.has_pin {
            return self.connect();
        }
        if !guard::valid_pin(&self.old) {
            return self.say("Enter 6 to 12 digits.");
        }
        let pin = std::mem::take(&mut self.old);
        let gate = self.guard.clone();
        self.run("Checking PIN…", async move {
            match tokio::task::spawn_blocking(move || gate.check(&pin, now())).await {
                Ok(Ok(())) => Outcome::PinAccepted,
                Ok(Err(e)) => Outcome::Notice(e),
                _ => Outcome::Notice("PIN check unavailable."),
            }
        })
    }
    fn change_pin(&mut self) -> Task<Msg> {
        let had = self.has_pin;
        let remove = self.page == Page::RemovePin;
        if !remove && (!guard::valid_pin(&self.pass) || self.pass != self.repeat) {
            return self.say("Enter matching PINs of 6 to 12 digits.");
        }
        let old = std::mem::take(&mut self.old);
        let new = (!remove).then(|| std::mem::take(&mut self.pass));
        self.repeat.zeroize();
        let guard = self.guard.clone();
        self.run(PIN_WORK, async move {
            match tokio::task::spawn_blocking(move || {
                guard.change(had, &old, new.as_ref().map(|p| p.as_str()), now())
            })
            .await
            {
                Ok(Ok(next)) => Outcome::PinChanged(next),
                Ok(Err(e)) => Outcome::Notice(e),
                _ => Outcome::Notice("Can't save private settings."),
            }
        })
    }
    fn save(&mut self, delete: bool) -> Task<Msg> {
        self.mask();
        if delete && self.shared() {
            let Some(e) = self.item() else {
                return Task::none();
            };
            return self.website(Change::Remove(e.id.clone()));
        }
        if self.writing_web && !delete {
            return match web_ui::to_row(&self.edit, self.selected.is_some()) {
                Ok(row) => self.website(Change::Write(row)),
                Err(e) => self.say(e),
            };
        }
        let Some(s) = &self.data else {
            return Task::none();
        };
        let mut d = s.doc.clone();
        if delete {
            if let Some(i) = self.selected.filter(|&i| i < d.entries.len()) {
                d.entries.remove(i);
            } else {
                return Task::none();
            }
        } else {
            let mut e = self.edit.clone();
            if let Err(err) = e.fresh() {
                return self.say(err);
            }
            // A save interrupted by a lock is found again by this id.
            self.edit.id.clone_from(&e.id);
            match self.selected {
                Some(i) if i < d.entries.len() => {
                    if e.id != d.entries[i].id {
                        return self.say("Reopen this item.");
                    }
                    d.entries[i] = e
                }
                None => d.entries.push(e),
                _ => return Task::none(),
            }
        }
        self.commit(d)
    }
    fn copied(&mut self, copied: bool) {
        if copied {
            self.confirm(
                ToastTone::Success,
                "Copied for up to 30 seconds. Other apps may retain a copy.",
            )
        } else {
            self.message =
                Some("Secure clipboard unavailable. Nothing was sent to a plain clipboard.")
        }
    }
    fn copy(&mut self, field: Field) -> Task<Msg> {
        let Some(e) = self.item() else {
            return Task::none();
        };
        let value = match field {
            Field::Account => e.account.clone(),
            Field::Value if e.kind != Kind::Code => e.value.clone(),
            Field::Code if self.ticking() => {
                let Some(token) = self.token.as_ref() else {
                    return Task::none();
                };
                let t = now();
                if token.period - t % token.period <= 2 {
                    self.confirm(ToastTone::Info, "Wait for the next code.");
                    return Task::none();
                }
                token.code(t).to_string()
            }
            _ => return Task::none(),
        };
        let write = write_secret(SecretText::new(value));
        self.run(COPYING, async move { Outcome::Copied(write.await) })
    }
    fn pick(&mut self) -> Task<Msg> {
        self.run("Choose a file…", async {
            match exchange::choose(false).await {
                Ok(p) => Outcome::File(p),
                Err(e) => Outcome::Notice(e),
            }
        })
    }
    fn preview(&mut self) -> Task<Msg> {
        let Some(path) = self.import.clone() else {
            return Task::none();
        };
        let csv = self.is_csv();
        let pass = std::mem::take(&mut self.pass);
        self.run("Checking file…", async move {
            let result = tokio::task::spawn_blocking(move || {
                let bytes = exchange::read(&path)?;
                if csv {
                    exchange::csv(&bytes).map(Outcome::Logins)
                } else {
                    exchange::unpack(&bytes, &pass).map(|d| Outcome::Rows(d.entries))
                }
            })
            .await;
            match result {
                Ok(Ok(v)) => v,
                Ok(Err(e)) => Outcome::Notice(e),
                Err(_) => Outcome::Notice("Couldn't read this file."),
            }
        })
    }
    fn delete_exported(&mut self) -> Task<Msg> {
        let Some(file) = &self.exported else {
            return Task::none();
        };
        let (path, digest) = (file.path.clone(), file.digest);
        self.run("Deleting the file…", async move {
            let result = tokio::task::spawn_blocking(move || exchange::remove(&path, &digest));
            Outcome::Deleted(result.await.unwrap_or(Err(exchange::KEPT)))
        })
    }
    pub fn is_csv(&self) -> bool {
        self.import
            .as_ref()
            .and_then(|p| p.extension())
            .is_some_and(|s| s.eq_ignore_ascii_case("csv"))
    }
    fn export(&mut self) -> Task<Msg> {
        if !exchange::passphrase(&self.pass) || self.pass != self.repeat {
            return self.say("Choose the same password twice.");
        }
        let pass = std::mem::take(&mut self.pass);
        self.repeat.zeroize();
        let Some(rev) = self.data.as_ref().map(|s| s.stamp) else {
            return Task::none();
        };
        self.run("Choosing a backup file…", async move {
            let path = match exchange::choose(true).await {
                Ok(p) => p,
                Err(e) => return Outcome::Notice(e),
            };
            let saved = match store::load(false).await {
                Ok(d) => d,
                Err(e) => return Outcome::Vault(Err(e)),
            };
            if let Err(e) = saved.require(rev) {
                return Outcome::Vault(Err(e));
            }
            let blob = tokio::task::spawn_blocking(move || exchange::pack(&saved.doc, &pass)).await;
            let bytes = match blob {
                Ok(Ok(b)) => b,
                Ok(Err(e)) => return Outcome::Notice(e),
                _ => return Outcome::Notice("Encryption unavailable."),
            };
            match tokio::task::spawn_blocking(move || exchange::write(&path, &bytes)).await {
                Ok(Ok(())) => Outcome::Exported,
                Ok(Err(e)) => Outcome::Notice(e),
                Err(_) => Outcome::Notice(exchange::WRITE),
            }
        })
    }

    fn back(&mut self) -> Task<Msg> {
        use Page::*;

        let target = match self.page {
            Home if !self.query.is_empty() => {
                self.query.zeroize();
                return Task::none();
            }
            Home | Locked | Problem(_) | Fatal => {
                self.lock();
                return Task::none();
            }
            Editor if self.selected.is_some() => Detail,
            Delete | Publish => Detail,
            Pin | RemovePin | Import | Review | Export => Tools,
            ConfirmExport => Export,
            _ => Home,
        };
        self.change(target);
        Task::none()
    }
    fn navigate(&mut self, p: Page) -> Task<Msg> {
        use Page::*;
        match (self.page, p) {
            (Home, Add | Tools) => self.change(p),
            (Detail, Editor) => {
                if let Some(item) = self.item() {
                    self.edit = item.clone();
                    self.writing_web = self.shared();
                    self.change(Editor)
                }
            }
            (Detail, Delete) => self.change(Delete),
            (Detail, Publish) if !self.shared() && self.web.is_some() => self.change(Publish),
            (Tools, Pin | Export) => self.change(p),
            (Pin, RemovePin) if self.has_pin => self.change(p),
            _ => {}
        }
        Task::none()
    }
    fn set(&mut self, f: Field, s: Text) -> Task<Msg> {
        let max = match f {
            Field::Filter => 128,
            Field::Name => 96,
            Field::Site => 1024,
            Field::Account => 160,
            Field::Value => 4096,
            Field::Seed => 1536,
            Field::Code => 0,
            Field::Old | Field::New | Field::Confirm => 1024,
        };
        if s.len() > max {
            return self.say("Too long. Use a shorter value.");
        }
        self.message = None;
        match (self.page, f) {
            (Page::Home, Field::Filter) => self.query = s,
            (Page::Editor, Field::Name) => {
                self.edit.name.zeroize();
                self.edit.name = s.to_string()
            }
            (Page::Editor, Field::Site) => {
                self.edit.site.zeroize();
                self.edit.site = s.to_string()
            }
            (Page::Editor, Field::Account) => {
                self.edit.account.zeroize();
                self.edit.account = s.to_string()
            }
            (Page::Editor, Field::Value) => {
                self.edit.value.zeroize();
                self.edit.value = s.to_string()
            }
            (Page::Editor, Field::Seed) => {
                self.edit.otp.zeroize();
                self.edit.otp = s.to_string()
            }
            (Page::Pin | Page::RemovePin | Page::Locked, Field::Old) => self.old = s,
            (Page::Export | Page::Pin | Page::Import, Field::New) => self.pass = s,
            (Page::Export | Page::Pin, Field::Confirm) => self.repeat = s,
            _ => {}
        }
        Task::none()
    }
    pub fn update(&mut self, m: Msg) -> Task<Msg> {
        let asked = self.asks_pin();
        let task = self.handle(m);
        if self.asks_pin() && !asked {
            return task.chain(focus("pin-old"));
        }
        task
    }
    /// Whether the locked page is ready for the PIN.
    fn asks_pin(&self) -> bool {
        self.page == Page::Locked && self.has_pin && self.busy.is_none() && self.asking.is_none()
    }
    fn handle(&mut self, m: Msg) -> Task<Msg> {
        use Page::*;
        let t = boot();
        self.time = now();
        let explicit_or_session = matches!(
            &m,
            Msg::Close | Msg::Win(WindowCommand::Close) | Msg::Session(_) | Msg::Lock
        );
        if self.sensitive() && t - self.last >= IDLE {
            self.lock();
            if !explicit_or_session
                && !matches!(&m, Msg::Theme(_) | Msg::Done(..) | Msg::Go(Add) | Msg::Pick)
            {
                return Task::none();
            }
        }
        match m {
            Msg::AboutMenu(open) => {
                self.about_menu = open;
                return Task::none();
            }
            Msg::AppAbout(event) => {
                self.about_menu = false;
                return event.update(&mut self.about_open);
            }
            Msg::Win(WindowCommand::Close) | Msg::Close => {
                if self.busy.is_some() && self.page == Editor {
                    self.closing = true;
                    return Task::none();
                }
                return self.leave(Leave::Close);
            }
            Msg::Ask(event) => {
                self.last = t;
                return self.answer(event);
            }
            Msg::Win(c) => {
                return window::latest()
                    .then(move |id| id.map_or_else(Task::none, |id| c.into_task(id)));
            }
            Msg::Desktop => return self.desktop.drain(None).1,
            Msg::Scrolled(to) => {
                self.scroll = to;
                return Task::none();
            }
            Msg::Theme(e) => return self.themes.update(*e).map(|e| Msg::Theme(Box::new(e))),
            Msg::Session(e) => {
                if e.screensaver_active || e.state != session_monitor::SessionState::Running {
                    self.lock()
                }
                return Task::none();
            }
            Msg::Mask => {
                self.mask();
                return Task::none();
            }
            Msg::Resize(v) => {
                self.size = v;
                return Task::none();
            }
            Msg::Lock => {
                self.lock();
                return Task::none();
            }
            Msg::Refresh => return Task::none(),
            Msg::Toast(event) => {
                self.toasts.update(event);
                return Task::none();
            }
            Msg::Done(id, r) => {
                if id == self.generation
                    && self.busy.is_some()
                    && let Ok(mut r) = r.lock()
                    && let Some(value) = r.take()
                {
                    if self.page == Locked && self.busy == Some(PIN_WORK) {
                        self.busy = None;
                        self.cancel = None;
                        self.refresh_gate();
                        return Task::none();
                    }
                    return self.done(value);
                }
                return Task::none();
            }
            _ => {}
        }
        if self.busy.is_some() {
            return Task::none();
        }
        if self.data.is_some()
            && (matches!(
                m,
                Msg::Regain
                    | Msg::Select(_)
                    | Msg::Copy(_)
                    | Msg::Toggle(_)
                    | Msg::Save
                    | Msg::Delete
                    | Msg::Publish
            ))
            && self.stale()
        {
            if self.page == Home {
                return self.website(Change::Read);
            }
            if self.shared() || self.writing_web || self.page == Publish {
                self.lock();
                return Task::none();
            }
        }
        if matches!(m, Msg::Regain) {
            return Task::none();
        }
        self.last = t;
        match m {
            Msg::Activity => Task::none(),
            Msg::Back if self.page == Editor => self.leave(Leave::Back),
            Msg::Back => self.back(),

            Msg::Open if matches!(self.page, Problem(_) | Locked) => {
                if self.page != Locked {
                    self.change(Locked);
                    if self.has_pin {
                        return focus("pin-old");
                    }
                }
                self.start_open()
            }
            Msg::Input(f, s) => self.set(f, s),
            Msg::Toggle(f) => {
                let was = self.revealed;
                self.mask();
                if was != Some(f) {
                    if self.edit.kind == Kind::Note && self.page == Editor && f == Field::Value {
                        self.note = Some(text_editor::Content::with_text(&self.edit.value))
                    }
                    self.revealed = Some(f)
                }
                Task::none()
            }
            // The idle timer can run between the press and the button action.
            Msg::Go(Add) if self.page == Locked => {
                self.after_unlock = Some(AfterUnlock::Add);
                Task::none()
            }
            Msg::Pick if self.page == Locked => {
                self.after_unlock = Some(AfterUnlock::Import);
                Task::none()
            }
            _ if self.data.is_none() => Task::none(),
            Msg::Search if self.page == Home => focus("search"),
            Msg::Go(p) => self.navigate(p),
            Msg::ReloadWeb if self.page == Home => self.website(Change::Read),
            Msg::Publish if self.page == Publish => self.publish(),
            Msg::NewPrivate if self.page == Add => {
                self.change(Editor);
                self.edit.kind = Kind::Login;
                self.writing_web = false;
                focus("name")
            }
            Msg::Create(kind) if self.page == Add => {
                if kind == Kind::Login && self.scope.is_some() && self.web.is_none() {
                    return self.say("Reload shared logins from the list first.");
                }
                self.change(Editor);
                self.edit.kind = kind;
                self.writing_web = kind == Kind::Login && self.web.is_some();
                focus("name")
            }
            Msg::Select(i) if self.page == Home && i < self.entries().len() => {
                self.selected = Some(i);
                self.change(Detail);
                Task::none()
            }
            Msg::Note(act) if self.page == Editor => {
                if let Some(content) = self.note.as_mut() {
                    let _ = content.perform(act);
                }
                Task::none()
            }
            Msg::CopyNote { cut } if self.page == Editor => {
                match self.note.as_ref().and_then(|note| note.selection()) {
                    Some(text) => {
                        let text = SecretText::new(text);
                        let cut = cut.then(|| text.clone());
                        Task::perform(write_secret(text), move |copied| Msg::NoteCopied {
                            cut,
                            copied,
                        })
                    }
                    None => Task::none(),
                }
            }
            Msg::NoteCopied { cut, copied } if self.page == Editor => {
                // The selection can change while the text is copied.
                if let Some(note) = self.note.as_mut()
                    && let Some(cut) = cut
                    && copied
                    && note.selection().as_deref() == Some(cut.expose_secret())
                {
                    note.perform(text_editor::Action::Edit(text_editor::Edit::Delete));
                }
                self.copied(copied);
                Task::none()
            }
            Msg::Generate if self.page == Editor && self.edit.kind == Kind::Login => {
                match generate() {
                    Ok(s) => {
                        self.edit.value.zeroize();
                        self.edit.value = s.to_string();
                        self.revealed = None;
                        self.message = None;
                        self.confirm(ToastTone::Success, "Generated a 32-character password.");
                        Task::none()
                    }
                    Err(e) => self.say(e),
                }
            }
            Msg::Save if self.page == Editor => self.save(false),
            Msg::Delete if self.page == Delete => self.save(true),
            Msg::Pin if matches!(self.page, Pin | RemovePin) => self.change_pin(),
            Msg::Pick if self.page == Tools || self.page == Home && self.entries().is_empty() => {
                self.pick()
            }
            Msg::Review if self.page == Import => self.preview(),
            Msg::Import if self.page == Review => {
                if let (Some(p), Some(data)) = (&self.proposal, &self.data)
                    && !p.items.is_empty()
                {
                    let mut d = data.doc.clone();
                    d.entries.extend_from_slice(&p.items);
                    self.commit(d)
                } else {
                    Task::none()
                }
            }
            Msg::Export if self.page == Export => {
                if !exchange::passphrase(&self.pass) || self.pass != self.repeat {
                    return self.say("Use matching passwords of at least 14 characters.");
                }
                if self.private().is_empty() {
                    return self
                        .say("No private items to back up. Shared logins are not included.");
                }
                self.change(ConfirmExport);
                Task::none()
            }
            Msg::ConfirmExport if self.page == ConfirmExport => self.export(),
            Msg::DeleteExported if self.page == Exported => self.delete_exported(),
            Msg::Copy(f) if self.page == Detail => self.copy(f),
            _ => Task::none(),
        }
    }
}
async fn write_secret(secret: SecretText) -> bool {
    let op = enzui_clipboard_runtime::write_sensitive_text_async(
        secret,
        Duration::from_secs(30),
        Duration::from_secs(2),
    )
    .await;
    matches!(op, Some(Ok(())))
}
const PIN_WORK: &str = "Updating PIN…";

#[cfg(test)]
mod draft_tests {
    use super::*;

    #[test]
    fn a_typed_item_survives_back_close_and_lock() {
        let dir = tempfile::tempdir().unwrap();
        let guard = Guard::at(dir.path().join("pin"));
        let (mut app, _) = App::base(SingleInstance::standalone(), Some(true), guard);
        let vault = || store::Snapshot::decode(None).unwrap();
        app.data = Some(vault());
        app.change(Page::Add);

        let _ = app.update(Msg::NewPrivate);
        let _ = app.update(Msg::Back);
        assert_eq!((app.page, app.asking.is_none()), (Page::Home, true));

        app.change(Page::Add);
        let _ = app.update(Msg::NewPrivate);
        let _ = app.update(input(Field::Name, "Work email".into()));
        for (msg, to) in [(Msg::Back, Leave::Back), (Msg::Close, Leave::Close)] {
            let _ = app.update(msg);
            assert_eq!(app.asking.as_ref().map(|(to, _)| *to), Some(to));
            let cancel = SaveChangesEvent::Action(SaveChangesAction::Cancel);
            let _ = app.update(Msg::Ask(cancel));
            assert_eq!((app.page, &*app.edit.name), (Page::Editor, "Work email"));
        }

        app.last = boot() - IDLE;
        let _ = app.update(Msg::Refresh);
        assert_eq!(app.page, Page::Locked);
        assert!(app.data.is_none() && app.edit.name.is_empty());
        let _ = app.update(Msg::Close);
        assert!(app.asking.is_some());

        let _ = app.done(Outcome::Vault(Ok(vault())));
        assert_eq!((app.page, &*app.edit.name), (Page::Editor, "Work email"));
    }
}
