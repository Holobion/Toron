use crate::{
    connection::{Connection, Effect, Event, LocalView},
    ipc::PageMessage,
    labels::{MENU_CHANGE_SERVER, MENU_QUIT, MENU_RELOAD, MENU_TITLE, WINDOW_TITLE},
    local_page::{LOCAL_PAGE, show_script},
    server_address::ServerAddress,
    server_probe::probe,
    settings::SettingsStore,
};
use muda::{
    Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
    accelerator::{Accelerator, Code, Modifiers},
};
use std::{path::PathBuf, thread};
use tao::{
    dpi::LogicalSize,
    event::{Event as TaoEvent, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy},
    platform::unix::WindowExtUnix,
    window::{Window, WindowBuilder},
};
use thiserror::Error;
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtUnix};

const INITIAL_SIZE: LogicalSize<f64> = LogicalSize::new(1000.0, 720.0);
const MINIMUM_SIZE: LogicalSize<f64> = LogicalSize::new(360.0, 480.0);

/// The reason the window cannot be shown.
#[derive(Debug, Error)]
pub enum WindowError {
    #[error("cannot create the window: {0}")]
    Window(#[from] tao::error::OsError),
    #[error("cannot create the menu: {0}")]
    Menu(#[from] muda::Error),
    #[error("cannot create the web view: {0}")]
    WebView(#[from] wry::Error),
    #[error("cannot fill the page: {0}")]
    Page(#[from] serde_json::Error),
    #[error("the window has no container for the web view")]
    MissingContainer,
}

#[derive(Debug)]
enum UserEvent {
    PageReady,
    Connection(Event),
    Quit,
}

struct LocalPage {
    web_view: WebView,
    view: LocalView,
    is_ready: bool,
}

struct MainWindow {
    local_page: Option<LocalPage>,
    server_page: Option<WebView>,
    connection: Connection,
    settings: SettingsStore,
    web_context: WebContext,
    proxy: EventLoopProxy<UserEvent>,
    _menu: Menu,
    window: Window,
}

/// Opens the window on `server`, or on the address form when there is none, and runs until the
/// user quits. Cookies and the local database are kept in `web_data_folder`.
///
/// Returns a [`WindowError`] when the window cannot be created.
pub fn run(
    server: Option<ServerAddress>,
    settings: SettingsStore,
    web_data_folder: PathBuf,
) -> Result<(), WindowError> {
    let event_loop: EventLoop<UserEvent> = EventLoopBuilder::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title(WINDOW_TITLE)
        .with_inner_size(INITIAL_SIZE)
        .with_min_inner_size(MINIMUM_SIZE)
        .build(&event_loop)?;
    let menu = build_menu(event_loop.create_proxy())?;
    menu.init_for_gtk_window(window.gtk_window(), window.default_vbox())?;
    let mut main_window = MainWindow {
        local_page: None,
        server_page: None,
        connection: Connection::new(server),
        settings,
        web_context: WebContext::new(Some(web_data_folder)),
        proxy: event_loop.create_proxy(),
        _menu: menu,
        window,
    };
    main_window.handle(Event::Started)?;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let result = match event {
            TaoEvent::UserEvent(UserEvent::PageReady) => main_window.mark_page_ready(),
            TaoEvent::UserEvent(UserEvent::Connection(event)) => main_window.handle(event),
            TaoEvent::UserEvent(UserEvent::Quit)
            | TaoEvent::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(error) = result {
            eprintln!("toron: {error}");
            *control_flow = ControlFlow::ExitWithCode(1);
        }
    })
}

impl MainWindow {
    fn handle(&mut self, event: Event) -> Result<(), WindowError> {
        for effect in self.connection.handle(event) {
            match effect {
                Effect::Show(view) => self.show(view)?,
                Effect::ReturnToServer => self.return_to_server()?,
                Effect::Probe { attempt, server } => self.check(attempt, server),
                Effect::Save(server) => {
                    if let Err(error) = self.settings.save(&server) {
                        eprintln!("toron: {error}");
                    }
                }
                Effect::Open(server) => self.open(server)?,
            }
        }
        Ok(())
    }

    fn check(&self, attempt: u64, server: ServerAddress) {
        let proxy = self.proxy.clone();
        thread::spawn(move || {
            let result = probe(&server);
            send(&proxy, Event::Probed { attempt, result });
        });
    }

    fn show(&mut self, new_view: LocalView) -> Result<(), WindowError> {
        if let Some(page) = &mut self.local_page {
            page.view = new_view;
            return self.fill_page();
        }
        if let Some(server_page) = &self.server_page {
            server_page.set_visible(false)?;
        }
        let container = self
            .window
            .default_vbox()
            .ok_or(WindowError::MissingContainer)?;
        let proxy = self.proxy.clone();
        let web_view = WebViewBuilder::new()
            .with_html(LOCAL_PAGE)
            .with_ipc_handler(move |request| match PageMessage::parse(request.body()) {
                Some(PageMessage::Ready) => {
                    let _ = proxy.send_event(UserEvent::PageReady);
                }
                Some(message) => {
                    if let Some(event) = message.into_event() {
                        send(&proxy, event);
                    }
                }
                None => {}
            })
            .build_gtk(container)?;
        self.local_page = Some(LocalPage {
            web_view,
            view: new_view,
            is_ready: false,
        });
        Ok(())
    }

    fn return_to_server(&mut self) -> Result<(), WindowError> {
        self.local_page = None;
        if let Some(server_page) = &self.server_page {
            server_page.set_visible(true)?;
            server_page.focus()?;
        }
        Ok(())
    }

    fn mark_page_ready(&mut self) -> Result<(), WindowError> {
        if let Some(page) = &mut self.local_page {
            page.is_ready = true;
        }
        self.fill_page()
    }

    fn fill_page(&self) -> Result<(), WindowError> {
        if let Some(LocalPage {
            web_view,
            view,
            is_ready: true,
        }) = &self.local_page
        {
            web_view.evaluate_script(&show_script(view)?)?;
        }
        Ok(())
    }

    fn open(&mut self, server: ServerAddress) -> Result<(), WindowError> {
        self.local_page = None;
        self.server_page = None;
        let url = server.to_string();
        let container = self
            .window
            .default_vbox()
            .ok_or(WindowError::MissingContainer)?;
        let web_view = WebViewBuilder::new_with_web_context(&mut self.web_context)
            .with_url(url)
            .with_navigation_handler(move |url| {
                let is_allowed = server.serves(&url) || url == "about:blank";
                if !is_allowed {
                    open_in_browser(&url);
                }
                is_allowed
            })
            .with_new_window_req_handler(|url, _| {
                open_in_browser(&url);
                NewWindowResponse::Deny
            })
            .build_gtk(container)?;
        self.server_page = Some(web_view);
        Ok(())
    }
}

fn send(proxy: &EventLoopProxy<UserEvent>, event: Event) {
    let _ = proxy.send_event(UserEvent::Connection(event));
}

fn open_in_browser(url: &str) {
    let is_web_or_mail = ["https://", "http://", "mailto:"]
        .iter()
        .any(|scheme| url.starts_with(scheme));
    if is_web_or_mail && let Err(error) = webbrowser::open(url) {
        eprintln!("toron: cannot open the browser: {error}");
    }
}

fn build_menu(proxy: EventLoopProxy<UserEvent>) -> Result<Menu, muda::Error> {
    let with_control = |code| Some(Accelerator::new(Some(Modifiers::CONTROL), code));
    let reload = MenuItem::new(MENU_RELOAD, true, with_control(Code::KeyR));
    let change = MenuItem::new(MENU_CHANGE_SERVER, true, None);
    let quit = MenuItem::new(MENU_QUIT, true, with_control(Code::KeyQ));
    let submenu = Submenu::with_items(
        MENU_TITLE,
        true,
        &[&reload, &change, &PredefinedMenuItem::separator(), &quit],
    )?;
    let (reload, change, quit) = (reload.id().clone(), change.id().clone(), quit.id().clone());
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == reload {
            send(&proxy, Event::ReloadRequested);
        } else if event.id == change {
            send(&proxy, Event::ChangeRequested);
        } else if event.id == quit {
            let _ = proxy.send_event(UserEvent::Quit);
        }
    }));
    Menu::with_items(&[&submenu])
}
