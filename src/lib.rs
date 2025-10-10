use cosmic::{
    iced, theme, Action, Element, Task
};
use cosmic::app::Core;
use cosmic::iced::{
    Length::{self, Fill},
    Limits, window::Id,
    core::window,
};
use cosmic::iced::time::{self, Instant};
use std::time::{Duration};
use cosmic::iced_widget::{column, row};
use cosmic::widget::{container, divider, text};
use cosmic::applet::padded_control;
use cosmic::cosmic_theme::Spacing;
use cosmic::iced::platform_specific::shell::commands::popup::{destroy_popup, get_popup};
use chrono::Utc;

use rust_i18n::t;

rust_i18n::i18n!("src/locales", fallback = "en");



macro_rules! EPL {
    ($x:expr) => {
        if $x == 1 { "" } else { "s" }
    };
}

pub fn run() -> cosmic::iced::Result {
    // localize::localize();

    cosmic::applet::run::<Moonphase>(())
}

use moontool::moon::{
    ForDateTime,
    MoonCalendar,
    MoonPhase, UTCDateTime,
    Phase
};

// use crate::localize::localize;

// I
const ID: &str = "com.github.crsct.CosmicAppletMoonphase";
const DAY: i64 = 86400;
const DEMO: bool = false;

pub struct Moonphase {
    core: Core,
    popup: Option<Id>,
    phase: MoonPhase,
    cal: MoonCalendar,
    icon_name: String,
    timestamp: i64
}

#[derive(Clone, Debug)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id), 
    UpdateMoonphase(Instant)
}

const PHANAME: [&str; 8] = [
    "new-moon",
    "waxing-crescent",
    "first-quarter",
    "waxing-gibbous",
    "full-moon",
    "waning-gibbous",
    "last-quarter",
    "waning-crescent"
];

impl Moonphase {
    pub fn name(phase: &Phase) -> &'static str {
        PHANAME[*phase as usize]
    }

    fn phase_icon_name(timestamp: i64, phase: &Phase, cal: &MoonCalendar) -> String {
        let prefix = "wi-moon-";
        let phase = match phase {
            Phase::NewMoon => "new",
            Phase::FirstQuarter => "first-quarter",
            Phase::LastQuarter => "third-quarter",
            Phase::FullMoon => "full-moon",
            Phase::WaningCrescent => &Moonphase::iterate_icon_name(timestamp, phase, cal, "waning-crescent-1".to_string()),
            Phase::WaningGibbous => &Moonphase::iterate_icon_name(timestamp, phase, cal, "waning-gibbous-1".to_string()),
            Phase::WaxingCrescent => &Moonphase::iterate_icon_name(timestamp, phase, cal, "waxing-crescent-1".to_string()),
            Phase::WaxingGibbous => &Moonphase::iterate_icon_name(timestamp, phase, cal, "waxing-gibbous-1".to_string())
        };
        prefix.to_owned() + phase
    }

    fn to_next_phase(timestamp: i64, phase: &Phase, cal: &MoonCalendar) -> i32 {
        let target = match phase {
            Phase::WaxingCrescent => cal.first_quarter_utc.to_timestamp().expect(""),
            Phase::WaxingGibbous => cal.full_moon_utc.to_timestamp().expect(""),
            Phase::WaningCrescent => cal.next_new_moon_utc.to_timestamp().expect(""),
            Phase::WaningGibbous => cal.last_quarter_utc.to_timestamp().expect(""),
            _ => cal.first_quarter_utc.to_timestamp().expect("")
        };

        // let now = Utc::now().timestamp() as f64;
        let now = timestamp;
        let time_to = target - now;
        let dif = 7 - (time_to / DAY);
        dif as i32
    }

    fn iterate_icon_name(timestamp: i64, phase: &Phase, cal: &MoonCalendar, icon_name: String) -> String {
        let vec: Vec<&str> = icon_name.matches(char::is_numeric).collect();
        let mut i;
        if let Some(n) = vec.get(0) {
            i = n.parse().unwrap();
            if i < 6 {
                i = Moonphase::to_next_phase(timestamp, phase, cal);
                if i > 6 { i = 6 }
            } else { i = 6 }
            return icon_name.replace(n, &i.to_string());
        }
        icon_name
    }
}

impl cosmic::Application for Moonphase {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = (); 
    type Message = Message;
    const APP_ID: &'static str = ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Action<Self::Message>>) {
        let phase = MoonPhase::now();
        let cal = MoonCalendar::for_datetime(&UTCDateTime::now());
        let timestamp = Utc::now().timestamp();
        let icon_name = Moonphase::phase_icon_name(timestamp, &phase.phase, &cal);

        let window = Moonphase {
            core,
            popup: None,
            phase,
            cal,
            timestamp,
            icon_name,
        };

        (window, Task::none())
    }
   
    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        // Pass the PopupClosed message to the update function
        Some(Message::PopupClosed(id))
    }

    fn update(&mut self, message: Message) -> Task<Action<Self::Message>> {
        // match on what message was sent
        match message {
            Message::TogglePopup => {
                return if let Some(popup_id) = self.popup.take() {
                    destroy_popup(popup_id)
                } else {
                    let new_id = Id::unique();
                    self.popup.replace(new_id);

                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );

                    popup_settings.positioner.size_limits = Limits::NONE
                        .max_width(500.0)
                        .min_width(300.0)
                        .min_height(200.0)
                        .max_height(1080.0);

                    get_popup(popup_settings)
                };
            }
            Message::PopupClosed(popup_id) => {
                if self.popup.as_ref() == Some(&popup_id) {
                    self.popup = None;
                }
            }
            Message::UpdateMoonphase(_) => {
                
                if DEMO {
                    self.timestamp += DAY;
                    self.cal = MoonCalendar::for_timestamp(self.timestamp).expect("");
                    self.phase = MoonPhase::for_timestamp(self.timestamp).expect("");
                    
                } else { 
                    self.timestamp = Utc::now().timestamp();
                    self.phase = MoonPhase::now(); 
                }

                if self.timestamp > self.cal.next_new_moon_utc.to_timestamp().expect("") {
                    self.cal = MoonCalendar::for_timestamp(self.timestamp).expect("")
                }
                self.icon_name = Moonphase::phase_icon_name(self.timestamp, &self.phase.phase, &self.cal);
            }
        }
        Task::none()
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Self::Message> {
        let duration: Duration = Duration::new( if DEMO { 1 } else { 60 }, 0);
        time::every(duration).map(Message::UpdateMoonphase)
    }
    
    /*
     *  For an applet, the view function describes what an applet looks like. There's a
     *  secondary view function (view_window) that shows the widgets in the popup when it's
     *  opened.
     */
    fn view(&self) -> Element<Message> {
        self.core
            .applet
            .icon_button(&self.icon_name)
            .on_press(Message::TogglePopup)
            .into()
    }



    // The actual GUI window for the applet. It's a popup.
    fn view_window(&self, _id: Id) -> Element<Message> {
        let Spacing {
            space_xxxs,
            space_xxs,
            space_s,
            ..
        } = theme::active().cosmic().spacing;

        let aom = &self.phase.age;
        let aom_d = (aom.trunc() as i32).unsigned_abs();
        let aom_h = ((24.0 * (aom - aom.floor())).trunc() as i32).unsigned_abs();
        let aom_m = ((1440.0 * (aom - aom.floor()) % 60.0).trunc() as i32).unsigned_abs();
        
        let lnm = &self.cal.last_new_moon_utc;
        let fq = &self.cal.first_quarter_utc;
        let fm = &self.cal.full_moon_utc;
        let lq = &self.cal.last_quarter_utc;
        let nnm = &self.cal.next_new_moon_utc;

        let moonphase = t!(Moonphase::name(&self.phase.phase));
        

        let content_list = column![
            padded_control(
                row![
                    text::body(t!("moonphase")).width(Length::Fill),
                    text::body(moonphase)
                ]
            ).width(Length::Fill),
            padded_control(
                row![
                    text::body(t!("aom_message")).width(Length::Fill),
                    text::body(
                        t!("aom", 
                            day     => aom_d,
                            hour    => aom_h,
                            minute  => aom_m) 
                    )
                ]
            ).width(Length::Fill),
            padded_control(
                row![
                    text::body(t!("lunation")).width(Length::Fill),
                    text::body(format!("{:.2}%", self.phase.fraction_of_lunation * 100.0))
                ]
            ),
            padded_control(divider::horizontal::default()).padding([space_xxs, space_s]),
            padded_control(
                row![
                    text::body(t!("last-new-moon")).width(Fill),
                    text::body(format!("{} {:02}:{:02} {:02}.{:02}.{}",
                    lnm.dayname().unwrap_or(""), lnm.hour, lnm.minute,
                    lnm.day, lnm.month, lnm.year))
                ]
            ),
            padded_control(
                row![
                    text::body(t!("first-quarter")).width(Fill),
                    text::body(format!("{} {:02}:{:02} {:02}.{:02}.{}",
                    fq.dayname().unwrap_or(""), fq.hour, fq.minute,
                    fq.day, fq.month, fq.year))
                ]
            ),
            padded_control(
                row![
                    text::body(t!("full-moon")).width(Fill),
                    text::body(format!("{} {:02}:{:02} {:02}.{:02}.{}",
                    fm.dayname().unwrap_or(""), fm.hour, fm.minute,
                    fm.day, fm.month, fm.year))
                ]
            ),
            padded_control(
                row![
                    text::body(t!("last-quarter")).width(Fill),
                    text::body(format!("{} {:02}:{:02} {:02}.{:02}.{}",
                    lq.dayname().unwrap_or(""), lq.hour, lq.minute,
                    lq.day, lq.month, lq.year))
                ]
            ),
            padded_control(
                row![
                    text::body(t!("next-new-moon")).width(Fill),
                    text::body(format!("{} {:02}:{:02} {:02}.{:02}.{}",
                    nnm.dayname().unwrap_or(""), nnm.hour, nnm.minute,
                    nnm.day, nnm.month, nnm.year))
                ]
            ),
        ].padding([8,0]);

        // Set the widget content list as the popup_container for the applet
        self.core.applet.popup_container(content_list).min_width(300.).into()
    }
}