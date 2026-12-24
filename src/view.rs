use crate::{
    app::{App, DRAFT_DIALOG, Field, Msg, Page, input},
    i18n,
    model::{Entry, Kind},
    store::Issue,
};
use enzui_widgets::{
    app_shell::{ShellLayout, ShellTokens, enz_app_shell},
    button::{ButtonKind as B, ButtonSize as BS, enz_button},
    icon::enz_icon,
    list_row_surface::enz_list_row_surface,
    modal_host::host_when_shown,
    save_changes_dialog::{EnzSaveChangesDialog, SaveChangesEvent, enz_save_changes_dialog},
    scroll_view::enz_scroll_view,
    search_field::enz_search_field,
    secure_field::enz_secure_field,
    text_area::enz_text_area,
    text_field::{TextFieldSize as FS, enz_text_field},
    theme_lookup::palette,
    title_bar::enz_title_bar,
    toast_host::{ToastOverlayPlacement, enz_toast_layer},
    toolbar_icon::enz_toolbar_icon,
};
use iced::{
    Alignment as Align, Color, Element, Fill, Font, Length, Padding,
    advanced::widget::Id,
    font,
    widget::{
        Column, Space, column, container, row, scrollable::AbsoluteOffset, svg, text,
        text_editor::Binding,
    },
};
type El<'a> = Element<'a, Msg>;
/// A text size of this app at the desktop text size.
fn px(size: f32) -> f32 {
    enzui_theme::text_scale::effective().apply_px(size)
}
/// The height of a row that holds a title and a line of text.
fn two_lines(height: f32) -> f32 {
    const TEXT: f32 = 40.;
    height + px(TEXT) - TEXT
}
const CENTER: Align = Align::Center;
fn title<'a>(s: impl Into<String>, size: f32) -> El<'a> {
    text(i18n::tr(&s.into()))
        .font(Font {
            weight: font::Weight::Semibold,
            ..Font::default()
        })
        .size(px(size))
        .wrapping(text::Wrapping::None)
        .ellipsis(text::Ellipsis::End)
        .into()
}
fn detail<'a>(s: impl Into<String>) -> El<'a> {
    text(i18n::tr(&s.into()))
        .size(px(13.))
        .style(|t| text::Style {
            color: Some(palette(t).text_muted),
        })
        .into()
}
fn line<'a>(s: impl Into<String>) -> El<'a> {
    cut(s, 12.)
}
fn cut<'a>(s: impl Into<String>, size: f32) -> El<'a> {
    text(i18n::tr(&s.into()))
        .size(px(size))
        .style(|t| text::Style {
            color: Some(palette(t).text_muted),
        })
        .wrapping(text::Wrapping::None)
        .ellipsis(text::Ellipsis::End)
        .into()
}
/// Lists longer than this build only the rows near the view.
const LONG: usize = 100;
/// Rows of one height, spacing included, starting less than `ABOVE` below the
/// top of the page.
fn long_list<'a>(a: &App, height: f32, count: usize, row: impl Fn(usize) -> El<'a>) -> El<'a> {
    const ABOVE: f32 = 400.;
    let first = ((a.scroll - ABOVE).max(0.) / height) as usize;
    let shown = ((a.size.height + 2. * ABOVE) / height) as usize + 1;
    // Moving in steps keeps the rows in place while scrolling.
    let first = (first / 10 * 10).min(count);
    let end = (first + shown + 10).min(count);
    let gap = |rows: usize| Space::new().height(rows as f32 * height).into();
    let mut rows = vec![("top".to_owned(), gap(first))];
    rows.extend((first..end).map(|i| (i.to_string(), row(i))));
    rows.push(("bottom".to_owned(), gap(count - end)));
    enzui_widgets::keyed_column::keyed_column(rows)
        .width(Fill)
        .into()
}
fn icon<'a>(name: &'static str, id: &'static str, tip: &'static str, m: Msg) -> El<'a> {
    let tip = i18n::tr(tip);
    enz_toolbar_icon(name, m)
        .size(32., 18.)
        .id(Id::new(id))
        .tooltip(match name {
            "arrow-left" | "refresh-cw" | "settings" | "eye" | "eye-off" => "",
            _ => &tip,
        })
        .aria_label(tip)
        .into_element()
}
fn button<'a>(s: &'static str, id: &'static str, m: Msg, style: B) -> El<'a> {
    enz_button(i18n::tr(s), m)
        .kind(style)
        .id(Id::new(id))
        .size(BS::Xl)
        .into_element()
}
fn action<'a>(s: &str, id: &'static str, m: Msg) -> El<'a> {
    enz_button(i18n::tr(s), m)
        .kind(B::Accent)
        .id(Id::new(id))
        .size(BS::Xl)
        .fill_width(true)
        .into_element()
}
/// The one step on a centred page, only as wide as its label.
fn step<'a>(s: &'static str, id: &'static str, m: Msg) -> El<'a> {
    enz_button(i18n::tr(s), m)
        .kind(B::Accent)
        .id(Id::new(id))
        .size(BS::Xl)
        .into_element()
}
fn card<'a>(content: impl Into<El<'a>>) -> El<'a> {
    container(content)
        .width(Fill)
        .padding(12)
        .style(|t| {
            let p = palette(t);
            container::Style {
                background: Some(p.surface_elevated.into()),
                border: iced::border::rounded(16.)
                    .width(1.)
                    .color(Color::from_rgba8(125, 138, 156, 0.2)),
                ..Default::default()
            }
        })
        .into()
}
fn mark<'a>(glyph: &'static str) -> El<'a> {
    let hue = match glyph {
        "key-round" => (185, 110, 0),
        "notebook" => (17, 132, 96),
        "timer" => (140, 86, 216),
        "globe" => (38, 113, 209),
        _ => (18, 123, 147),
    };
    let glyph = enz_icon(glyph)
        .size(19.)
        .tint_resolved(move |t| {
            let c = Color::from_rgb8(hue.0, hue.1, hue.2);
            if palette(t).is_dark() {
                Color::from_rgb(c.r * 0.55 + 0.43, c.g * 0.55 + 0.43, c.b * 0.55 + 0.43)
            } else {
                c
            }
        })
        .into_element();
    container(glyph)
        .center_x(36)
        .center_y(36)
        .style(move |_| container::Style {
            background: Some(Color::from_rgba8(hue.0, hue.1, hue.2, 0.13).into()),
            border: iced::border::rounded(11.),
            ..Default::default()
        })
        .into()
}
fn choice<'a>(
    glyph: &'static str,
    name: &str,
    description: &str,
    id: impl Into<String>,
    m: Msg,
) -> El<'a> {
    let name = i18n::tr(name);
    let r = row![
        mark(glyph),
        column![title(name.clone(), 15.), line(description)]
            .spacing(2)
            .width(Fill),
        enz_icon("chevron-right")
            .size(15.)
            .tint_resolved(|t| palette(t).text_muted)
            .into_element()
    ]
    .spacing(11)
    .align_y(CENTER);
    enz_list_row_surface(r, m)
        .label(format!("{name}, {}", i18n::tr(description)))
        .row_height(two_lines(57.))
        .outer_gutter(0.)
        .content_padding(5.)
        .id(Id::from(id.into()))
        .into_element()
}
fn field<'a>(
    label: &'static str,
    hint: &'static str,
    id: &'static str,
    v: &'a str,
    f: Field,
) -> El<'a> {
    enz_text_field(i18n::tr(label), i18n::tr(hint), v, move |s| input(f, s))
        .size(FS::Lg)
        .id(Id::new(id))
        .into_element()
}
fn secret<'a>(
    a: &App,
    label: &'static str,
    hint: &'static str,
    id: &'static str,
    v: &'a str,
    f: Field,
) -> El<'a> {
    let submit = match a.page {
        // Enter never removes anything, so not on the page that removes the PIN.
        Page::Pin => Some(Msg::Pin),
        Page::Export => Some(Msg::Export),
        Page::Import => Some(Msg::Review),
        _ => None,
    };
    let field = enz_secure_field(
        v,
        move |s| input(f, s),
        a.revealed == Some(f),
        Msg::Toggle(f),
    )
    .label(i18n::tr(label))
    .placeholder(i18n::tr(hint))
    .size(FS::Lg)
    .id(Id::new(id));
    match submit {
        Some(submit) => field.on_submit(submit),
        None => field,
    }
    .into_element()
}
fn emblem<'a>() -> El<'a> {
    svg(svg::Handle::from_memory(
        &include_bytes!("../assets/dev.enzim.Passwords.svg")[..],
    ))
    .width(68)
    .height(68)
    .into()
}
pub fn root(a: &App) -> El<'_> {
    let page = host_when_shown(
        main_view(a),
        a.asking.as_ref().map(|(_, focus)| (unsaved(a), focus)),
        |(dialog, focus), page| dialog.into_modal_host(page).scoped_to(focus).into_element(),
        |event| Msg::Ask(SaveChangesEvent::from_host(event)),
    );
    enz_toast_layer(
        crate::about::INFO.host(a.about_open, page, Msg::AppAbout),
        (!a.toasts.is_empty()).then(|| a.toasts.view().map(Msg::Toast)),
        ToastOverlayPlacement::default().centred(),
    )
}
fn unsaved(a: &App) -> EnzSaveChangesDialog<'_, Msg> {
    let editing = a.page == Page::Editor;
    let dialog = enz_save_changes_dialog(
        i18n::tr("Save this item?"),
        i18n::tr(if editing {
            "If you don’t save it, what you typed is lost."
        } else {
            "Unlock Passwords to save this item. If you close it now, what you typed is lost."
        }),
        Msg::Ask,
    )
    .id_prefix(DRAFT_DIALOG)
    .width((a.size.width - 32.).min(400.));
    if editing {
        dialog
    } else {
        dialog.save_label(i18n::tr("Open"))
    }
}
fn main_view(a: &App) -> El<'_> {
    let shell = enz_app_shell(move || body(a))
        .tokens(ShellTokens::default().gap(0.))
        .layout(ShellLayout::TitlebarContent)
        .titlebar(move || {
            let name = match a.page {
                Page::Add => "Add an item",
                Page::Publish => "Share login",
                Page::Editor => match (a.edit.kind, a.selected.is_some()) {
                    (Kind::Login, false) => "New login",
                    (Kind::Login, true) => "Edit login",
                    (Kind::Key, false) => "New key",
                    (Kind::Key, true) => "Edit key",
                    (Kind::Note, false) => "New secure note",
                    (Kind::Note, true) => "Edit secure note",
                    (Kind::Code, false) => "New authenticator",
                    (Kind::Code, true) => "Edit authenticator",
                },
                Page::Tools => "Settings",
                Page::Pin | Page::RemovePin => "App PIN",
                Page::Export | Page::ConfirmExport => "Backup",
                Page::Import | Page::Review | Page::Exported => "Import",
                Page::Detail => "Item",
                Page::Delete => "Delete item",
                _ => "Passwords",
            };
            let mut bar = enz_title_bar()
                .title(i18n::tr(name))
                .fluid_content(0.)
                .id("passwords-title");
            if a.data.is_some() {
                if a.page != Page::Home && a.working().is_none() {
                    bar = bar.leading(icon("arrow-left", "back", "Back", Msg::Back))
                }
                let mut actions = row![].align_y(CENTER).spacing(2);
                if a.page == Page::Home && a.working().is_none() {
                    if a.scope.is_some() {
                        actions = actions.push(icon(
                            "refresh-cw",
                            "reload-web",
                            "Refresh shared logins",
                            Msg::ReloadWeb,
                        ))
                    }
                    actions = actions.push(icon(
                        "settings",
                        "settings",
                        "Settings, import and backup",
                        Msg::Go(Page::Tools),
                    ))
                }
                bar = bar.push(actions.push(icon("lock", "lock", "Lock now (Ctrl+L)", Msg::Lock)))
            }
            bar.actions(
                vec![crate::about::INFO.action(Msg::AppAbout(
                    enzui_widgets::about_dialog::AboutAction::Show,
                ))],
                Msg::AboutMenu(!a.about_menu),
            )
            .action_inline_limit(0)
            .overflow_open(a.about_menu)
            .action_dismiss(Msg::AboutMenu(false))
            .action_menu_id_prefix("passwords-actions")
            .into_element()
        })
        .on_close(Msg::Close)
        .on_window_gesture(Msg::Win);
    shell.into_element()
}
fn body(a: &App) -> El<'_> {
    let mut c = Column::new().width(Fill);
    if let Some(label) = a.working() {
        c = c
            .spacing(14)
            .push(Space::new().height(60))
            .push(container(emblem()).center_x(Fill))
            .push(container(title(label, 16.)).center_x(Fill));
    } else {
        // Always pushed: a page that moves in the tree loses its caret.
        c = c.push(match a.message {
            Some(note) => container(card(text(i18n::tr(note)).size(px(13.))))
                .padding(Padding::ZERO.bottom(14))
                .into(),
            None => El::from(Space::new()),
        });
        c=c.push(match a.page{
 Page::Locked|Page::Fatal|Page::Problem(_)=>locked(a),
 Page::Home=>home(a),Page::Add=>add(a), Page::Detail=>item(a),Page::Editor=>editor(a),
 Page::Publish=>column![title("Share a separate copy?",21.),card(column![title(a.item().map_or("",|e|e.name.as_str()),16.),detail(a.item().map_or("",|e|e.site.as_str())),detail(a.item().map_or("",|e|e.account.as_str()))].spacing(5)),detail("Copy the website, title, account and password to the shared Login store. Codes stay private. The original stays separate, so later changes to it won’t sync."),detail("The default Enzim Browser profile can use the shared login without the app PIN."),action("Create shared copy","publish",Msg::Publish),button("Cancel","cancel",Msg::Back,B::Ghost)].spacing(14).into(),
 Page::Delete=>column![title("Delete this item?",21.),card(title(a.item().map_or("",|e|e.name.as_str()),16.)),detail(if a.shared(){"Removes this login from Passwords and the linked browser. This cannot be undone."}else{"The item, including any verification key, will be removed from Login. This can’t be undone."}),row![button("Cancel","cancel",Msg::Back,B::Primary),Space::new().width(Fill),button("Delete","delete",Msg::Delete,B::Destructive)]].spacing(14).into(),
 Page::Tools=>tools(a),Page::Pin|Page::RemovePin=>pin(a),Page::Export|Page::ConfirmExport=>export(a),Page::Import|Page::Review=>import(a),Page::Exported=>exported(a),
 })
    }
    let content = container(c)
        .padding(Padding::from([12, 15]).bottom(20))
        .width(Length::Fill.max(476.));
    let body = container(content).center_x(Fill);
    let id = Id::from(format!("sheet-{:?}", a.page));
    enz_scroll_view(body)
        .id(id)
        .initial_offset(AbsoluteOffset { x: 0., y: a.scroll })
        .on_vertical_scroll(|v| Msg::Scrolled(v.absolute_offset().y))
        .width(Fill)
        .height(Fill)
        .insets(0., 4., 0., 0.)
        .into_element()
}
fn locked(a: &App) -> El<'_> {
    let (head, desc) = match a.page {
        Page::Problem(e) => (e.heading(), e.advice()),
        Page::Fatal => (
            "Settings unavailable",
            "Check the private settings folder. No records were requested.",
        ),
        _ if a.has_pin => ("Welcome back", "Enter your app PIN to open Passwords."),
        _ => (
            "Passwords is locked",
            "Open your Login keyring. Other apps with keyring access may also read these items.",
        ),
    };
    let desc = i18n::tr(desc);
    let mut c = column![
        Space::new().height(if a.size.height < 460. { 20. } else { 52. }),
        emblem(),
        title(head, 21.),
        text(desc).size(px(14.)).align_x(CENTER)
    ]
    .align_x(CENTER)
    .spacing(15)
    .width(Fill);
    if a.page == Page::Locked && a.has_pin {
        c = c.push(
            enz_text_field("", i18n::tr("App PIN"), &a.old, |s| input(Field::Old, s))
                .id(Id::new("pin-old"))
                .secure(true)
                .size(FS::Lg)
                .submit_action(i18n::tr("Open"), Msg::Open)
                .submit_action_id(Id::new("pin-open"))
                .into_element(),
        );
    } else if a.page != Page::Fatal {
        c = c.push(step(
            match a.page {
                Page::Problem(Issue::Locked) => "Unlock with desktop",
                Page::Problem(_) => "Try again",
                _ => "Open Login",
            },
            "open",
            Msg::Open,
        ))
    }
    c.into()
}
fn home(a: &App) -> El<'_> {
    let mut matches: Vec<_> = a
        .entries()
        .into_iter()
        .enumerate()
        .filter(|(_, e)| e.matches(&a.query))
        .collect();
    matches.sort_by_cached_key(|(_, e)| e.name.to_lowercase());
    let total = matches.len();
    let mut c = Column::new().spacing(12).width(Fill);
    if a.entries().is_empty() {
        return column![
            Space::new().height(35),
            emblem(),
            title(
                if a.scope.is_some() {
                    "Your Login keyring"
                } else {
                    "Your private items"
                },
                21.
            ),
            text(i18n::tr(
                "Save passwords, keys, notes and verification codes in the Login keyring."
            ))
            .size(px(14.))
            .align_x(CENTER),
            step("Add an item", "add", Msg::Go(Page::Add)),
            button("Import a file", "pick", Msg::Pick, B::Ghost)
        ]
        .align_x(CENTER)
        .spacing(14)
        .into();
    }
    let search = enz_search_field(&a.query, |s| input(Field::Filter, s))
        .id(Id::new("search"))
        .placeholder(i18n::tr("Search items"))
        .on_clear(input(Field::Filter, String::new()))
        .size(FS::Lg)
        .width(Fill)
        .into_element();
    c = c.push(search).push(
        row![
            title(
                if a.query.trim().is_empty() {
                    "All items"
                } else {
                    "Results"
                },
                19.
            ),
            detail(i18n::format(
                "passwords-item-count",
                &[("count", (total as u64).into())],
            )),
            Space::new().width(Fill),
            enz_button(i18n::tr("New"), Msg::Go(Page::Add))
                .icon("plus")
                .id(Id::new("add"))
                .size(BS::Lg)
                .kind(B::Accent)
                .into_element()
        ]
        .spacing(7)
        .align_y(CENTER),
    );
    if total == 0 {
        return c
            .push(detail(
                "No matching items. Try a title, account or website.",
            ))
            .into();
    }
    let row = |(i, e): (usize, &Entry)| {
        let shared = a.public_index(i);
        let place = e.place();
        let subtitle = if shared {
            i18n::format("passwords-shared-site", &[("site", place.into())])
        } else if e.kind == Kind::Login && a.scope.is_some() {
            i18n::format("passwords-private-site", &[("site", place.into())])
        } else {
            i18n::tr(&place)
        };
        choice(
            if shared { "globe" } else { e.kind.glyph() },
            &e.name,
            &subtitle,
            format!("item-{i}"),
            Msg::Select(i),
        )
    };
    c.push(if total > LONG {
        long_list(a, two_lines(57.) + 2., total, |i| {
            container(row(matches[i]))
                .height(two_lines(57.) + 2.)
                .into()
        })
    } else {
        Column::with_children(matches.into_iter().map(row))
            .spacing(2)
            .into()
    })
    .into()
}
fn add(a: &App) -> El<'static> {
    let mut c = column![title("What are you saving?", 20.)].spacing(8);
    if a.scope.is_some() {
        if a.web.is_some() {
            c = c.push(choice(
                "globe",
                "Website login",
                "Shared with Enzim Browser",
                "kind-login",
                Msg::Create(Kind::Login),
            ))
        } else {
            c = c.push(detail(
                "Shared logins unavailable. Refresh from the main list.",
            ))
        }
        c = c.push(choice(
            "lock-keyhole",
            "Private login",
            "Only in Passwords · optional code",
            "kind-private",
            Msg::NewPrivate,
        ))
    } else {
        c = c.push(choice(
            "globe",
            "Login",
            "Website, password and optional code",
            "kind-login",
            Msg::Create(Kind::Login),
        ))
    }
    c.push(
        column![
            choice(
                "key-round",
                "Key",
                "API token or software license",
                "kind-key",
                Msg::Create(Kind::Key)
            ),
            choice(
                "notebook",
                "Secure note",
                "Private text across multiple lines",
                "kind-note",
                Msg::Create(Kind::Note)
            ),
            choice(
                "timer",
                "Authenticator",
                "Time-based verification codes",
                "kind-code",
                Msg::Create(Kind::Code)
            )
        ]
        .spacing(9),
    )
    .into()
}
fn editor(a: &App) -> El<'_> {
    let e = &a.edit;
    let kind = e.kind;
    let mut c = column![field(
        "Title",
        "Give it a name",
        "name",
        &e.name,
        Field::Name
    )]
    .spacing(10);
    if kind == Kind::Login {
        c = c.push(field(
            "Website · saves the HTTPS origin",
            "https://example.org",
            "site",
            &e.site,
            Field::Site,
        ))
    }
    if kind != Kind::Note {
        c = c.push(field(
            if kind == Kind::Key {
                "Reference"
            } else {
                "Account"
            },
            "Optional",
            "account",
            &e.account,
            Field::Account,
        ))
    }
    if matches!(kind, Kind::Login | Kind::Key) {
        c = c.push(secret(
            a,
            if kind == Kind::Key {
                "Key or token"
            } else {
                "Password"
            },
            "",
            "value",
            &e.value,
            Field::Value,
        ));
        if kind == Kind::Login {
            c = c.push(
                enz_button(
                    i18n::tr(if e.value.is_empty() {
                        "Generate password"
                    } else {
                        "Generate replacement"
                    }),
                    Msg::Generate,
                )
                .kind(B::Ghost)
                .icon("refresh-cw")
                .id(Id::new("generate"))
                .size(BS::Lg)
                .into_element(),
            )
        }
    } else if kind == Kind::Note {
        if let Some(buf) = &a.note {
            c = c
                .push(
                    enz_text_area(buf, Msg::Note)
                        .id(Id::new("note"))
                        .label(i18n::tr("Note · visible while editing"))
                        .area_height(166.)
                        .max_length(16384)
                        .key_binding(|key| match Binding::<Msg>::from_key_press(key)? {
                            Binding::Copy => Some(Binding::Custom(Msg::CopyNote { cut: false })),
                            Binding::Cut => Some(Binding::Custom(Msg::CopyNote { cut: true })),
                            _ => None,
                        })
                        .into_element(),
                )
                .push(button(
                    "Hide note",
                    "mask-note",
                    Msg::Toggle(Field::Value),
                    B::Ghost,
                ))
        } else {
            c = c.push(card(
                column![
                    detail(if e.value.is_empty() {
                        "The editor shows your note while you type."
                    } else {
                        "Note hidden"
                    }),
                    button(
                        if e.value.is_empty() {
                            "Write note"
                        } else {
                            "Reveal to edit"
                        },
                        "write-note",
                        Msg::Toggle(Field::Value),
                        B::Primary
                    )
                ]
                .spacing(10),
            ))
        }
    }
    if a.writing_web {
        c=c.push(detail("Shared with the default Enzim Browser profile. The app PIN doesn’t block Browser. Keep codes in Authenticator."))
    } else if matches!(kind, Kind::Login | Kind::Code) {
        c = c.push(secret(
            a,
            if kind == Kind::Code {
                "Setup key"
            } else {
                "Verification key · optional"
            },
            "Base32 or otpauth://totp/…",
            "seed",
            &e.otp,
            Field::Seed,
        ));
        if kind == Kind::Code || !e.otp.is_empty() {
            c=c.push(detail("A code kept with its login is not a separate factor. Keep recovery codes elsewhere."))
        }
    }
    c.push(action(
        if a.writing_web {
            "Save shared login"
        } else {
            "Save to Login"
        },
        "save",
        Msg::Save,
    ))
    .into()
}
fn value_row<'a>(a: &App, e: &'a Entry) -> El<'a> {
    let visible = a.revealed == Some(Field::Value);
    let head = match e.kind {
        Kind::Key => "Key",
        Kind::Note => "Note",
        _ => "Password",
    };
    let controls = row![
        title(head, 14.),
        Space::new().width(Fill),
        icon(
            if visible { "eye-off" } else { "eye" },
            "reveal",
            if visible { "Hide" } else { "Reveal" },
            Msg::Toggle(Field::Value)
        ),
        icon(
            "copy",
            "copy",
            "Copy for 30 seconds",
            Msg::Copy(Field::Value)
        )
    ]
    .align_y(CENTER)
    .spacing(4);
    let val = if visible {
        e.value.as_str()
    } else {
        "••••••••••••"
    };
    card(
        column![
            controls,
            text(val)
                .size(px(15.))
                .wrapping(text::Wrapping::WordOrGlyph)
        ]
        .spacing(4),
    )
}
fn item(a: &App) -> El<'_> {
    let Some(e) = a.item() else {
        return detail("Reopen this item.");
    };
    let mut c = column![
        row![
            mark(e.kind.glyph()),
            column![
                title(&e.name, 19.),
                line(if a.shared() {
                    "Shared · Enzim Browser"
                } else if e.kind == Kind::Login {
                    "Private login"
                } else {
                    e.kind.name()
                })
            ]
            .spacing(2)
            .width(Fill),
            button("Edit", "edit", Msg::Go(Page::Editor), B::Primary)
        ]
        .spacing(10)
        .align_y(CENTER)
    ]
    .spacing(13);
    if !e.site.is_empty() {
        c = c.push(column![detail("Website"), text(e.site.as_str()).size(px(15.))].spacing(3))
    }
    if !e.account.is_empty() {
        c = c.push(
            row![
                column![detail("Account"), text(e.account.as_str()).size(px(15.))]
                    .spacing(3)
                    .width(Fill),
                icon(
                    "copy",
                    "copy-account",
                    "Copy account",
                    Msg::Copy(Field::Account)
                )
            ]
            .align_y(CENTER),
        )
    }
    if e.kind != Kind::Code {
        c = c.push(value_row(a, e))
    }
    if let Some(token) = &a.token {
        let show = a.ticking();
        let mut head = row![
            title("Verification code", 14.),
            Space::new().width(Fill),
            icon(
                if show { "eye-off" } else { "eye" },
                "show-code",
                "Show or hide code",
                Msg::Toggle(Field::Code)
            )
        ]
        .align_y(CENTER)
        .spacing(4);
        if show {
            head = head.push(icon(
                "copy",
                "copy-code",
                "Copy code",
                Msg::Copy(Field::Code),
            ))
        }
        let mut panel = column![head].spacing(6);
        if show {
            let code = token.code(a.time);
            let (x, y) = code.split_at(code.len() / 2);
            let remain = token.period - a.time % token.period;
            panel = panel
                .push(
                    row![
                        title(format!("{x} {y}"), 29.),
                        Space::new().width(Fill),
                        detail(i18n::seconds(remain))
                    ]
                    .align_y(CENTER),
                )
                .push(
                    iced::widget::progress_bar(0.0..=token.period as f32, remain as f32).girth(4),
                );
        } else {
            panel = panel.push(detail(i18n::code_details(
                token.algorithm(),
                token.digits,
                token.period,
            )))
        }
        c = c.push(card(panel))
    }
    if a.shared() {
        c = c.push(detail(
            "Edits and deletion apply in both apps. The app PIN does not block Browser.",
        ))
    } else if e.kind == Kind::Login && a.web.is_some() {
        c = c.push(button(
            "Share a separate copy…",
            "ask-publish",
            Msg::Go(Page::Publish),
            B::Primary,
        ))
    }
    c.push(button(
        "Delete item",
        "ask-delete",
        Msg::Go(Page::Delete),
        B::QuietDestructive,
    ))
    .into()
}

fn tools(a: &App) -> El<'_> {
    column![title("Login keyring",20.),
 detail("The desktop controls access and encryption at rest. Use a password-protected Login collection."),
 choice("lock-keyhole","App PIN",if a.has_pin{"On · change or remove"}else{"Off · add a privacy gate"},"pin",Msg::Go(Page::Pin)),
 choice("file-down","Import","Encrypted backup or login CSV","pick",Msg::Pick),
 choice("file-lock","Encrypted backup","Private items only · .enzpw","backup",Msg::Go(Page::Export)),
 card(column![title("Privacy",15.),detail("Locks after 2 minutes idle. Reveals hide on focus loss. Secure copies expire after 30 seconds, but other apps can retain them."),detail(if a.scope.is_some(){"Shared website logins work in the linked default browser profile. The app PIN doesn’t block Browser. Backups include private items only."}else{"Only private items are available on this desktop."})].spacing(7))].spacing(11).into()
}
fn pin(a: &App) -> El<'_> {
    let remove = a.page == Page::RemovePin;
    let mut c=column![title(if remove{"Remove app PIN?"}else if a.has_pin{"Change app PIN"}else{"Set an app PIN"},21.),
 detail("Only locks this app’s screen. It does not encrypt the vault or block an authorized browser from using shared website logins.")].spacing(13);
    if a.has_pin {
        c = c.push(secret(a, "Current PIN", "", "pin-old", &a.old, Field::Old))
    }
    if remove {
        return c
            .push(button("Remove PIN", "submit-pin", Msg::Pin, B::Destructive))
            .into();
    }
    c = c
        .push(secret(
            a,
            "New PIN",
            "6 to 12 digits",
            "pin-new",
            &a.pass,
            Field::New,
        ))
        .push(secret(
            a,
            "Confirm PIN",
            "",
            "pin-repeat",
            &a.repeat,
            Field::Confirm,
        ))
        .push(action("Save PIN", "submit-pin", Msg::Pin));
    if a.has_pin {
        c = c.push(button(
            "Remove PIN",
            "remove-pin",
            Msg::Go(Page::RemovePin),
            B::QuietDestructive,
        ))
    }
    c.into()
}
fn export(a: &App) -> El<'_> {
    let n = a.private().len();
    if a.page == Page::ConfirmExport {
        return column![title("Save encrypted backup?",20.),detail(i18n::format(
                "passwords-backup-includes",
                &[("count", (n as u64).into())],
            )),
 card(detail("Keep the separate backup password safe. Neither your system login nor the app PIN can recover it.")),
 action("Choose a new file…","export-now",Msg::ConfirmExport),button("Cancel","cancel",Msg::Back,B::Ghost)].spacing(15).into();
    }
    column![title("Encrypted backup",21.),detail("Private items only. Shared logins are excluded. Use a separate password of 14 or more characters. It cannot be recovered."),
 secret(a,"Backup password","","passphrase",&a.pass,Field::New),
 secret(a,"Confirm password","","confirm",&a.repeat,Field::Confirm),
 action("Review backup","review-backup",Msg::Export),detail("XChaCha20-Poly1305 · Argon2id")].spacing(14).into()
}
fn import(a: &App) -> El<'_> {
    if let Some(p) = &a.proposal {
        let row = |e: &Entry| -> El<'_> {
            let mut summary = column![title(&e.name, 15.), cut(e.subtitle(), 13.)].width(Fill);
            if e.kind == Kind::Login && !e.account.is_empty() {
                summary = summary.push(cut(&e.account, 13.))
            }
            row![mark(e.kind.glyph()), summary]
                .align_y(CENTER)
                .spacing(10)
                .into()
        };
        let mut c = column![
            title("Review import", 21.),
            detail(i18n::import_summary(p.items.len(), p.left.rows())),
        ]
        .spacing(13);
        if a.exported.is_some() {
            let left: Vec<_> = [
                ("passwords-left-saved", p.left.saved),
                ("passwords-left-differs", p.left.differs),
                ("passwords-left-address", p.left.address),
                ("passwords-left-unusable", p.left.unusable),
                ("passwords-left-details", p.left.details),
            ]
            .into_iter()
            .filter(|(_, count)| *count > 0)
            .map(|(key, count)| detail(i18n::counted(key, count)))
            .collect();
            if !left.is_empty() {
                c = c.push(card(Column::with_children(left).spacing(4)))
            }
        }
        if !p.items.is_empty() {
            let add = if p.items.iter().all(|e| e.kind == Kind::Login) {
                "passwords-add-logins"
            } else {
                "passwords-add-items"
            };
            let add = i18n::counted(add, p.items.len());
            c = c.push(action(&add, "import", Msg::Import))
        }
        c = c.push(button("Cancel", "cancel", Msg::Back, B::Ghost));
        let height = px(54.) + 4.;
        return c
            .push(if p.items.len() > LONG {
                long_list(a, height, p.items.len(), |i| {
                    container(row(&p.items[i])).center_y(height).into()
                })
            } else {
                Column::with_children(p.items.iter().map(row))
                    .spacing(4)
                    .into()
            })
            .into();
    }
    let mut c = column![title(
        if a.is_csv() {
            "Import logins"
        } else {
            "Restore a backup"
        },
        20.
    )]
    .spacing(12);
    if let Some(name) = a.import.as_deref().and_then(file_name) {
        c = c.push(line(name))
    }
    if a.is_csv() {
        c = c.push(detail(
            "Works with password exports from Chrome and Firefox.",
        ))
    } else {
        c = c
            .push(detail(
                "Enter the original backup password. Nothing is saved before your review.",
            ))
            .push(secret(
                a,
                "Backup password",
                "",
                "passphrase",
                &a.pass,
                Field::New,
            ));
    }
    c.push(action("Preview items", "preview", Msg::Review))
        .into()
}
/// The name of a file, unless it could pass for something else.
fn file_name(path: &std::path::Path) -> Option<&str> {
    path.file_name().and_then(|s| s.to_str()).filter(|s| {
        s.len() <= 160
            && !s.chars().any(|c| {
                c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
    })
}
fn exported(a: &App) -> El<'_> {
    let mut c = column![title("Delete the exported file?", 21.)].spacing(14);
    if let Some(file) = &a.exported {
        if let Some(name) = file_name(&file.path) {
            c = c.push(card(line(name)))
        }
        c = c.push(detail(
            "Your logins are saved, but this file still holds your passwords in plain text.",
        ));
        if file.missed > 0 {
            c = c.push(detail(i18n::counted(
                "passwords-exported-missed",
                file.missed,
            )))
        }
    }
    c.push(row![
        button("Keep file", "keep", Msg::Back, B::Primary),
        Space::new().width(Fill),
        button(
            "Delete file",
            "delete-file",
            Msg::DeleteExported,
            B::Destructive
        )
    ])
    .into()
}
