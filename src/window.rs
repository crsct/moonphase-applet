use cosmic::{
    theme, Action, Element, Task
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

macro_rules! EPL {
    ($x:expr) => {
        if $x == 1 { "" } else { "s" }
    };
}

use moontool::moon::{
    ForDateTime,
    MoonCalendar,
    MoonPhase, UTCDateTime,
    Phase
};

// I
const ID: &str = "com.github.crsct.CosmicAppletMoonphase";
const DAY: i64 = 86400;
const DEMO: bool = false;

pub struct Window {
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

impl Window {
    fn phase_icon_name(timestamp: i64, phase: &Phase, cal: &MoonCalendar) -> String {
        let prefix = "wi-moon-";
        let phase = match phase {
            Phase::NewMoon => "new",
            Phase::FirstQuarter => "first-quarter",
            Phase::LastQuarter => "third-quarter",
            Phase::FullMoon => "full-moon",
            Phase::WaningCrescent => &Window::iterate_icon_name(timestamp, phase, cal, "waning-crescent-1".to_string()),
            Phase::WaningGibbous => &Window::iterate_icon_name(timestamp, phase, cal, "waning-gibbous-1".to_string()),
            Phase::WaxingCrescent => &Window::iterate_icon_name(timestamp, phase, cal, "waxing-crescent-1".to_string()),
            Phase::WaxingGibbous => &Window::iterate_icon_name(timestamp, phase, cal, "waxing-gibbous-1".to_string())
        };
        return prefix.to_owned() + phase;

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
        return dif as i32;
    }

    fn iterate_icon_name(timestamp: i64, phase: &Phase, cal: &MoonCalendar, icon_name: String) -> String {
        let vec: Vec<&str> = icon_name.matches(char::is_numeric).collect();
        let mut i;
        if let Some(n) = vec.get(0) {
            i = n.parse().unwrap();
            if i < 6 {
                i = Window::to_next_phase(timestamp, phase, cal);
                if i > 6 { i = 6 }
            } else { i = 6 }
            return icon_name.replace(n, &i.to_string());
        }
        return icon_name
    }

    // fn phase_icon_name(&self) -> &'static str {
    //     let age: i32 = self.phase.age.floor() as i32;
    //     let icon = match age{
    //         0 => "wi-moon-new",
    //         1 => "wi-moon-waxing-crescent-1",
    //         2 => "wi-moon-waxing-crescent-2",
    //         3 => "wi-moon-waxing-crescent-3",
    //         4 => "wi-moon-waxing-crescent-4",
    //         5..=6 => "wi-moon-waxing-crescent-5",
    //         7 => "wi-moon-first-quarter",
    //         8 => "wi-moon-waxing-gibbous-1",
    //         9 => "wi-moon-waxing-gibbous-2",
    //         10 => "wi-moon-waxing-gibbous-3",
    //         11 => "wi-moon-waxing-gibbous-4",
    //         12 => "wi-moon-waxing-gibbous-5",
    //         13 => "wi-moon-waxing-gibbous-6",
    //         14 => "wi-moon-full",
    //         15 => "wi-moon-waning-gibbous-1",
    //         16 => "wi-moon-waning-gibbous-2",
    //         17 => "wi-moon-waning-gibbous-3",
    //         18 => "wi-moon-waning-gibbous-4",
    //         19 => "wi-moon-waning-gibbous-5",
    //         20 => "wi-moon-waning-gibbous-6",
    //         21 => "wi-moon-third-quarter",
    //         22 => "wi-moon-waning-crescent-1",
    //         23 => "wi-moon-waning-crescent-2",
    //         24 => "wi-moon-waning-crescent-3",
    //         25 => "wi-moon-waning-crescent-4",
    //         26 => "wi-moon-waning-crescent-5",
    //         27 => "wi-moon-waning-crescent-6",
    //         _ => "wi-moon-new"
    //     };
    //     return icon;
    // }
}

impl cosmic::Application for Window {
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
        let icon_name = Window::phase_icon_name(timestamp, &phase.phase, &cal);

        let window = Window {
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
                    
                } else { self.phase = MoonPhase::now(); }
                self.icon_name = Window::phase_icon_name(self.timestamp, &self.phase.phase, &self.cal);
            }
        }
        Task::none()
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Self::Message> {
        let duration: Duration = Duration::new( if DEMO { 1 } else { 3600 }, 0);
        return time::every(duration).map(Message::UpdateMoonphase);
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
        
        let content_list = column![
            padded_control(
                row![
                    text::body("Moonphase").width(Length::Fill),
                    text::body(self.phase.phase.name())
                ]
            ).width(Length::Fill),
            padded_control(
                row![
                    text::body("Age of Moon").width(Length::Fill),
                    text::body(
                        format!("{} day{}, {} hour{}, {} minute{}", 
                            aom_d, EPL!(aom_d),
                            aom_h, EPL!(aom_h),
                            aom_m, EPL!(aom_m), 
                        )
                    )
                ]
            ).width(Length::Fill),
            padded_control(
                row![
                    text::body("Lunation").width(Length::Fill),
                    text::body(format!("{:.2}%", self.phase.fraction_of_lunation * 100.0))
                ]
            ),
            // padded_control(divider::horizontal::default()).padding([space_xxs, space_s]),
            // padded_control(
            //     container(
            //         row![
            //             "test",
            //             "test",
            //             text::body("test").align_x(Alignment::End)
            //         ].width(Fill)
            //     ).width(Fill)
            // )
            // padded_control(
            //     row![
            //         text::body(format!("{}", 
            //             lnm.dayname().unwrap_or(""))),
            //         text::body(format!("{:02}:{:02}",
            //             lnm.hour, lnm.minute)),
            //         text::body(format!("{} {} {}",
            //             lnm.day, lnm.monthname().unwrap_or(""), lnm.year))
            //     ]
            // ).width(Length::Fill),
        ].padding([8,0]);

        // Set the widget content list as the popup_container for the applet
        self.core.applet.popup_container(content_list).min_width(300.).into()
    }
}