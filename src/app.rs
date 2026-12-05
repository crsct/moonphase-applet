use std::borrow::Cow;
use std::time::Duration;

use chrono::{Local, Utc};
use cosmic::app::Core;
use cosmic::applet::padded_control;
use cosmic::iced::time;
use cosmic::iced::widget::{column, row};
use cosmic::iced::{Length, Limits, Rectangle, Subscription, window::Id};
use cosmic::surface;
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::widget::{divider, icon, text};
use cosmic::{Action, Element, Task, theme};
use rust_i18n::t;

use crate::moon::{Event, ICON_SVGS, MoonState, SECONDS_PER_DAY, icon_index, phase_key};

pub const APP_ID: &str = "com.github.crsct.cosmic-applet-moonphase";

/// How often the displayed state is refreshed. The popup shows the age to the minute.
const TICK: Duration = Duration::from_secs(60);
/// Demo mode (`MOONPHASE_DEMO=1`): fast-forward a quarter day every quarter second.
const DEMO_TICK: Duration = Duration::from_millis(250);
const DEMO_STEP: i64 = SECONDS_PER_DAY / 4;

pub struct Moonphase {
    core: Core,
    popup: Option<Id>,
    demo: bool,
    date_locale: chrono::Locale,
    state: MoonState,
    view: PopupText,
    icon: IconCache,
}

/// The panel icon handle, rebuilt only when the phase step changes (about once a day).
struct IconCache {
    index: usize,
    handle: icon::Handle,
}

impl IconCache {
    fn new(index: usize) -> Self {
        // Symbolic: libcosmic tints it with the panel's foreground colour, so it follows
        // the COSMIC theme (light/dark, custom themes) live.
        let handle = icon::from_svg_bytes(ICON_SVGS[index]).symbolic(true);
        Self { index, handle }
    }

    fn update(&mut self, index: usize) {
        if index != self.index {
            *self = Self::new(index);
        }
    }
}

#[derive(Clone, Debug)]
pub enum Message {
    PopupClosed(Id),
    Tick,
    Surface(surface::Action<Message>),
}

/// Popup strings, formatted once per tick instead of on every redraw.
#[derive(Default)]
struct PopupText {
    phase: String,
    tooltip: String,
    age: String,
    lunation: String,
    illumination: String,
    events: Vec<(String, String)>,
}

impl PopupText {
    fn new(state: &MoonState, date_locale: chrono::Locale) -> Self {
        let date_format = t!("date-format");
        let phase = t!(phase_key(state.phase)).into_owned();
        let illumination = format!("{:.0} %", state.fraction_illuminated * 100.0);
        Self {
            tooltip: format!("{phase} · {illumination}"),
            phase,
            illumination,
            age: crate::locale::format_age(state.age),
            lunation: format!("{:.1} %", state.fraction_of_lunation * 100.0),
            events: Event::ALL
                .iter()
                .map(|&event| {
                    (
                        t!(event.key()).into_owned(),
                        crate::moon::format_timestamp(
                            state.lunation.get(event),
                            &Local,
                            &date_format,
                            date_locale,
                        ),
                    )
                })
                .collect(),
        }
    }
}

impl Moonphase {
    fn refresh(&mut self, timestamp: i64) {
        self.state.advance(timestamp);
        self.view = PopupText::new(&self.state, self.date_locale);
        self.icon
            .update(icon_index(self.state.fraction_of_lunation));
    }
}

fn labelled<'a>(
    label: impl Into<Cow<'a, str>> + 'a,
    value: impl Into<Cow<'a, str>> + 'a,
) -> Element<'a, Message> {
    padded_control(row![
        text::body(label).width(Length::Fill),
        text::body(value)
    ])
    .into()
}

impl cosmic::Application for Moonphase {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Action<Self::Message>>) {
        let date_locale = crate::locale::init();
        let state = MoonState::at(Utc::now().timestamp());
        let view = PopupText::new(&state, date_locale);
        let icon = IconCache::new(icon_index(state.fraction_of_lunation));
        let app = Moonphase {
            icon,
            core,
            popup: None,
            demo: std::env::var_os("MOONPHASE_DEMO").is_some_and(|v| v != "0"),
            date_locale,
            state,
            view,
        };
        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn update(&mut self, message: Message) -> Task<Action<Self::Message>> {
        match message {
            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
            }
            Message::Tick => {
                let now = if self.demo {
                    self.state.timestamp + DEMO_STEP
                } else {
                    Utc::now().timestamp()
                };
                self.refresh(now);
            }
            Message::Surface(action) => {
                return cosmic::task::message(cosmic::action::surface(action));
            }
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        time::every(if self.demo { DEMO_TICK } else { TICK }).map(|_| Message::Tick)
    }

    fn view(&self) -> Element<'_, Message> {
        let popup = self.popup;
        let button = self
            .core
            .applet
            .icon_button_from_handle(self.icon.handle.clone())
            .on_press_with_rectangle(move |offset, bounds| {
                Message::Surface(match popup {
                    Some(id) => destroy_popup(id),
                    None => app_popup::<Moonphase>(
                        |_| Default::default(),
                        move |app: &mut Moonphase| {
                            let id = Id::unique();
                            app.popup = Some(id);
                            let mut settings = app.core.applet.get_popup_settings(
                                app.core.main_window_id().unwrap_or(Id::RESERVED),
                                id,
                                None,
                                None,
                                None,
                            );
                            // Anchor the popup to the button that opened it.
                            #[allow(clippy::cast_possible_truncation)]
                            {
                                settings.positioner.anchor_rect = Rectangle {
                                    x: (bounds.x - offset.x) as i32,
                                    y: (bounds.y - offset.y) as i32,
                                    width: bounds.width as i32,
                                    height: bounds.height as i32,
                                };
                            }
                            settings.positioner.size_limits = Limits::NONE
                                .min_width(300.0)
                                .max_width(500.0)
                                .min_height(200.0)
                                .max_height(1080.0);
                            settings
                        },
                        Some(Box::new(|app: &Moonphase| {
                            app.popup_content().map(cosmic::Action::App)
                        })),
                    ),
                })
            });
        self.core
            .applet
            .applet_tooltip(
                button,
                self.view.tooltip.clone(),
                self.popup.is_some(),
                Message::Surface,
                None,
            )
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        self.popup_content()
    }

    /// Transparent applet surface with the panel's text/icon colours, so the applet
    /// blends into the panel instead of painting the app background behind the icon.
    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl Moonphase {
    fn popup_content(&self) -> Element<'_, Message> {
        let spacing = theme::active().cosmic().spacing;
        let v = &self.view;

        let mut content = column![
            labelled(t!("moonphase"), v.phase.as_str()),
            labelled(t!("aom_message"), v.age.as_str()),
            labelled(t!("lunation"), v.lunation.as_str()),
            labelled(t!("illumination"), v.illumination.as_str()),
            padded_control(divider::horizontal::default())
                .padding([spacing.space_xxs, spacing.space_s]),
        ]
        .padding([8, 0]);
        for (label, date) in &v.events {
            content = content.push(labelled(label.as_str(), date.as_str()));
        }

        self.core
            .applet
            .popup_container(content)
            .min_width(300.)
            .into()
    }
}
