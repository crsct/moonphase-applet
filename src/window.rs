// Mandatory COSMIC imports
use cosmic::{
    app::Core, iced::{
        core::window,
        platform_specific::shell::commands::popup::{destroy_popup, get_popup},
        window::Id,
        Limits,
    }, widget::canvas::path::lyon_path::geom::euclid::num::Floor, Action, Element, Task
};

// Used Widgets
use cosmic::widget::{list_column, settings, text, toggler};
use moontool::moon::{
    ForDateTime,
    MoonCalendar,
    MoonPhase
};

// ID
const ID: &str = "com.github.crsct.CosmicAppletMoonphase";
const FULL_MOON: &str = "com.github.crsct.CosmicAppletMoonphase.FullMoon";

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
    phase: MoonPhase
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
                        .max_width(372.0)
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
        // A text box to show if we've enabled or disabled anything in the model
        let content_list = list_column()
            .padding(5)
            .spacing(0)
            .add(settings::item(
                "Moonphase: ",
                text(self.phase.phase.name())
            ));

        // Set the widget content list as the popup_container for the applet
        self.core.applet.popup_container(content_list).into()
    }
}