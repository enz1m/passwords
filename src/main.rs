#![forbid(unsafe_code)]
mod about;
mod app;
mod exchange;
mod guard;
mod i18n;
mod model;
mod otp;
mod store;
#[cfg(test)]
mod tests;
mod view;
mod web_logins;
mod web_ui;
const APP_ID: &str = "dev.enzim.Passwords";
fn main() -> iced::Result {
    use enzui_widgets::{
        app_shell::{DesktopApplicationIdentity, ShellLayout},
        single_instance::{InstanceStart, SingleInstance},
    };
    let localizer = i18n::from_environment();
    let mut dark = None;
    for arg in std::env::args_os().skip(1) {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!(
                    "{}",
                    localizer.text("passwords-cli-help").replace("\\n", "\n")
                );
                return Ok(());
            }
            Some("--version") => {
                println!("enzim-passwords {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            Some("--light") => dark = Some(false),
            Some("--dark") => dark = Some(true),
            Some("--check") => {
                if !otp::parse("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
                    .is_ok_and(|t| t.code(59).as_str() == "287082")
                {
                    std::process::exit(1)
                }
                println!("{}", localizer.text("passwords-cli-check"));
                return Ok(());
            }
            _ => {
                eprintln!("{}", localizer.text("passwords-cli-unsupported"));
                std::process::exit(2)
            }
        }
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_none()
        && std::env::var_os("WAYLAND_SOCKET").is_none()
        && !(cfg!(feature = "x11") && std::env::var_os("DISPLAY").is_some())
    {
        eprintln!("{}", localizer.text("passwords-cli-no-display"));
        std::process::exit(1)
    }
    if rustix::process::set_dumpable_behavior(rustix::process::DumpableBehavior::NotDumpable)
        .is_err()
    {
        eprintln!("{}", localizer.text("passwords-cli-no-dump"));
        std::process::exit(1)
    }
    let panic = localizer.text("passwords-cli-panic");
    std::panic::set_hook(Box::new(move |_| eprintln!("{panic}")));
    let desktop = match SingleInstance::start(APP_ID) {
        InstanceStart::Forwarded => return Ok(()),
        InstanceStart::Owner(owner, _) => owner,
    };
    let Some(dir) = dirs::config_dir().map(|d| d.join(APP_ID)) else {
        std::process::exit(1)
    };
    let Ok(_lock) = guard::secure_dir(&dir) else {
        eprintln!("{}", localizer.text("passwords-cli-settings"));
        std::process::exit(1)
    };
    let owner = std::sync::Mutex::new(Some(desktop));
    let identity = DesktopApplicationIdentity::new(APP_ID).expect("static id");
    let window = identity.apply_to_window_settings(iced::window::Settings {
        size: app::SIZE,
        min_size: Some(app::MIN),
        exit_on_close_request: false,
        ..identity.window_settings(ShellLayout::TitlebarContent)
    });
    enzui_widgets::app_setup::run_with_services(
        iced::application(
            move || {
                let desktop = owner
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take()
                    .unwrap_or_else(SingleInstance::standalone);
                app::App::new(desktop, dark, guard::Guard::at(dir.clone()))
            },
            app::App::update,
            view::root,
        )
        .title(|_: &app::App| i18n::tr("Passwords"))
        .theme(app::App::theme)
        .subscription(app::App::subscriptions)
        .window(window),
        enzui_widgets::app_setup::AppServices::default().localizer(i18n::from_environment()),
    )
}
