// Mandatory COSMIC imports
use cosmic::{
    app::Core, applet::padded_control, cosmic_theme::Spacing, iced::{
        alignment::Horizontal::Left, core::window, platform_specific::shell::commands::popup::{destroy_popup, get_popup}, window::Id, Alignment, Length::{self, Fill}, Limits
    }, iced_widget::{column, row}, surface, theme, widget::{container, divider, text}, Action, Element, Task
};

macro_rules! EPL {
    ($x:expr) => {
        if $x == 1 { "" } else { "s" }
    };
}


pub fn fmt_phase_time(gm: &UTCDateTime) -> String {
    format!(
        "{:<9} {:>2}:{:0>2} UTC {:>2} {:<5} {}",
        gm.dayname().unwrap_or(""),
        gm.hour,
        gm.minute,
        gm.day,
        gm.monthname().unwrap_or(""),
        gm.year,
    )
}

// Used Widgets
use moontool::moon::{
    ForDateTime,
    MoonCalendar,
    MoonPhase, UTCDateTime
};

// ID
const ID: &str = "com.github.crsct.CosmicAppletMoonphase";

/*
*  Every COSMIC model must be a struct data type.
*  Mandatory fields for a COSMIC Applet are core and popup.
*  Core is the core settings that allow it to interact with COSMIC
*  and popup, as you'll see later, is the field that allows us to open
*  and close the applet.
*
*  Next we have our custom field that we will manipulate the value of based
*  on the message we send.
*/
pub struct Window {
    core: Core,
    popup: Option<Id>,
    phase: MoonPhase,
    cal: MoonCalendar
}

#[derive(Clone, Debug)]
pub enum Message {
    TogglePopup,         // Mandatory for open and close the applet
    PopupClosed(Id),     // Mandatory for the applet to know if it's been closed
}

impl Window {
    fn phase_icon_name(&self) -> &'static str {
        let age: i32 = self.phase.age.floor() as i32;
        return match age{
            0 => "wi-moon-new",
            1 => "wi-moon-waxing-crescent-1",
            2 => "wi-moon-waxing-crescent-2",
            3 => "wi-moon-waxing-crescent-3",
            4 => "wi-moon-waxing-crescent-4",
            5 => "wi-moon-waxing-crescent-5",
            6 => "wi-moon-waxing-crescent-6",
            7 => "wi-moon-first-quarter",
            8 => "wi-moon-waxing-gibbous-1",
            9 => "wi-moon-waxing-gibbous-2",
            10 => "wi-moon-waxing-gibbous-3",
            11 => "wi-moon-waxing-gibbous-4",
            12 => "wi-moon-waxing-gibbous-5",
            13 => "wi-moon-waxing-gibbous-6",
            14 => "wi-moon-full",
            15 => "wi-moon-waning-gibbous-1",
            16 => "wi-moon-waning-gibbous-2",
            17 => "wi-moon-waning-gibbous-3",
            18 => "wi-moon-waning-gibbous-4",
            19 => "wi-moon-waning-gibbous-5",
            20 => "wi-moon-waning-gibbous-6",
            21 => "wi-moon-third-quarter",
            22 => "wi-moon-waning-crescent-1",
            23 => "wi-moon-waning-crescent-2",
            24 => "wi-moon-waning-crescent-3",
            25 => "wi-moon-waning-crescent-4",
            26 => "wi-moon-waning-crescent-5",
            27 => "wi-moon-waning-crescent-6",
            _ => "wi-moon-new"
        };
    }
}

impl cosmic::Application for Window {
    /*
     *  Executors are a mandatory thing for both COSMIC Applications and Applets.
     *  They're basically what allows for multi-threaded async operations for things that
     *  may take too long and block the thread the GUI is running on. This is also where
     *  Tasks take place.
     */
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = (); // Honestly not sure what these are for.
    type Message = Message; // These are setting the application messages to our Message enum
    const APP_ID: &'static str = ID; // This is where we set our const above to the actual ID

    // Setup the immutable core functionality.
    fn core(&self) -> &Core {
        &self.core
    }

    // Set up the mutable core functionality.
    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    // Initialize the applet
    /*
     *  The parameters are the Core and flags (again not sure what to do with these).
     *  The function returns our model struct initialized and an Option<Task<Action<Self::Message>>>,
     *  in this case there is no command so it returns a None value with the type of Task in its place.
     */
    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Action<Self::Message>>) {
        let window = Window {
            core,                 // Set the incoming core
            popup: None,
            phase: MoonPhase::now(),
            cal: MoonCalendar::for_datetime(&UTCDateTime::now())
        };

        (window, Task::none())
    }

    // Create what happens when the applet is closed
    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        // Pass the PopupClosed message to the update function
        Some(Message::PopupClosed(id))
    }

    // Here is the update function, it's the one that handles all of the messages that
    // are passed within the applet.
    fn update(&mut self, message: Message) -> Task<Action<Self::Message>> {
        // match on what message was sent
        match message {
            // Handle the TogglePopup message
            Message::TogglePopup => {
                // Close the popup
                return if let Some(popup_id) = self.popup.take() {
                    destroy_popup(popup_id)
                } else {
                    // Create and "open" the popup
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
            // Unset the popup field after it's been closed
            Message::PopupClosed(popup_id) => {
                if self.popup.as_ref() == Some(&popup_id) {
                    self.popup = None;
                }
            }
        }
        Task::none() // Again not doing anything that requires multi-threading here.
    }


    /*
     *  For an applet, the view function describes what an applet looks like. There's a
     *  secondary view function (view_window) that shows the widgets in the popup when it's
     *  opened.
     */
    fn view(&self) -> Element<Message> {
        self.core
            .applet
            .icon_button(self.phase_icon_name())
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
            padded_control(divider::horizontal::default()).padding([space_xxs, space_s]),
            padded_control(
                column![
                    text::body("Last new moon:").width(Length::Fill),
                    row![
                        text::body(format!("{}", 
                            lnm.dayname().unwrap_or(""))).width(Length::Fill),
                        text::body(format!("{:02}:{:02} \t {} {} {}", 
                            lnm.hour, lnm.minute,
                            lnm.day, lnm.monthname().unwrap_or(""), lnm.year))
                    ]
                    
                ]
            ).width(Length::Fill),
            padded_control(
                column![
                    text::body("First Quarter").width(Length::Fill),   
                    row![
                        text::body(format!("{}", 
                            fq.dayname().unwrap_or(""))).width(Length::Fill),
                        text::body(format!("{:02}:{:02} \t {} {} {}", 
                            fq.hour, fq.minute,
                            fq.day, fq.monthname().unwrap_or(""), fq.year))
                    ]
                ]
            ).width(Length::Fill),
            padded_control(
                column![
                    text::body("Full Moon").width(Length::Fill),
                    row![
                        text::body(format!("{}", 
                            fm.dayname().unwrap_or(""))).width(Length::Fill),
                        text::body(format!("{:02}:{:02} \t {} {} {}", 
                            fm.hour, fm.minute,
                            fm.day, fm.monthname().unwrap_or(""), fm.year))
                    ]
                ]
            ).width(Length::Fill),
            padded_control(
                column![
                    text::body("Last Quarter").width(Length::Fill),
                    row![
                        text::body(format!("{}", 
                            lq.dayname().unwrap_or(""))),
                        text::body(format!("{:02}:{:02}",  
                            lq.hour, lq.minute)),
                        text::body(format!("{:>2} {:>9} {}",
                            lq.day, lq.monthname().unwrap_or(""), lq.year))
                    ]
                ]
            ).width(Length::Fill),
            padded_control(
                column![
                    text::body("Next new moon").width(Length::Fill),
                    row![
                        text::body(format!("{}", 
                            nnm.dayname().unwrap_or(""))).width(Length::Fill),
                        text::body(format!("{:02}:{:02} \t {} {} {}", 
                            nnm.hour, nnm.minute,
                            nnm.day, nnm.monthname().unwrap_or(""), nnm.year))
                    ]
                ]
            ).width(Length::Fill),
        ].padding([8,0]);

        // Set the widget content list as the popup_container for the applet
        self.core.applet.popup_container(content_list).min_width(300.).into()
    }
}