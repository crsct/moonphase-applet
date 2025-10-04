// Mandatory COSMIC imports
use cosmic::{
    app::Core,
    iced::{
        core::window,
        platform_specific::shell::commands::popup::{destroy_popup, get_popup},
        window::Id,
        Limits,
    },
    Action, Element, Task,
    surface, theme,
    cosmic_config::{Config, ConfigSet,CosmicConfigEntry},
    cosmic_theme::Spacing,
};

// Used Widgets
use cosmic::widget::{list_column, settings, text, toggler};

// ID
const ID: &str = "com.github.crsct.CosmicAppletMoonphase";

const FULL_MOON: &str = "com.github.crsct.CosmicAppletMoonphase.FullMoon";

#[derive(Default)]
pub struct Window {
    core: Core,
    popup: Option<Id>,
    is_enabled: bool,
}

#[derive(Clone, Debug)]
pub enum Message {
    TogglePopup, // Mandatory for open and close the applet
    PopupClosed(Id), // Mandatory for the applet to know if it's been closed
    EnableDisable(bool), // Our custom message to update the isEnabled field on the model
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

    /*
    *  The parameters are the Core and flags (again not sure what to do with these).
    *  The function returns our model struct initialized and an Option<Task<Action<Self::Message>>>, 
    * in this case there is no command so it returns a None value with the type of Task in its place.
    */
    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Action<Self::Message>>) {
        let window = Window {
            core, // Set the incoming core
            is_enabled: false, // Set out isEnabled field to false to start disabled
            ..Default::default() // Set everything else to the default values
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
    fn update(&mut self, message: Self::Message) -> Task<Action<Self::Message>> {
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
                        None
                    );

                    popup_settings.positioner.size_limits = Limits::NONE
                        .max_width(372.0)
                        .min_width(300.0)
                        .min_height(200.0)
                        .max_height(1080.0);

                    get_popup(popup_settings)
                }
            }
            // Unset the popup field after it's been closed
            Message::PopupClosed(popup_id) => {
                if self.popup.as_ref() == Some(&popup_id) {
                    self.popup = None;
                }
            }
            Message::EnableDisable(is_enabled) => self.is_enabled = is_enabled,
        }
        Task::none() // Again not doing anything that requires multi-threading here.
    }

    /*
    *  For an applet, the view function describes what an applet looks like. There's a
    *  secondary view function (view_window) that shows the widgets in the popup when it's
    *  opened.
    */
    fn view(&self) -> Element<Self::Message> {
        self.core
            .applet
            .icon_button(FULL_MOON) // Using a default button image
            .on_press(Message::TogglePopup)
            .into()
    }

    // The actual GUI window for the applet. It's a popup.
    fn view_window(&self, _id: Id) -> Element<Self::Message> {
        // A text box to show if we've enabled or disabled anything in the model
        let content_list = list_column()
            .padding(5)
            .spacing(0)
            // .add(text("how will this be rendered?"))
            .add(settings::item(
                "Is this enabled?",
                text(if self.is_enabled {
                    "It is enabled!"
                } else {
                    "It's not enabled!"
                }),
            ))
            .add(settings::item(
                "Enable/Disable",
                toggler(self.is_enabled).on_toggle(Message::EnableDisable),
            ));

        // Set the widget content list as the popup_container for the applet
        self.core.applet.popup_container(content_list).into()
    }
}
