mod window;

use crate::window::Window;

use moontool::moon::{ForDateTime, MoonPhase};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<Window>(())?;


    let phase = MoonPhase::now();
    // println!("{}", phase.phase.name());
    
    // let year = now.year();
    // let century = (year / 100) + 1;

    // let moon_phase = calculate_moon_phase(day.try_into().unwrap(), year.try_into().unwrap(), century.try_into().unwrap());
    // println!("The current moon phase is: {:?}", moon_phase);

    Ok(())
}

fn calculate_moon_phase(day: i32, year: i32, century: i32) -> i32 {
    let a = (14 - day) / 12;
    let b = (year - century) / 4;
    let c = (century - 1) / 4;
    let d = (5 * year) / 4;
    let e = (5 * century) / 4;
    let f = (day + 153 * a) / 5;
    let g = (10 * b) + c - d - e + f + 19;
    (g + 7) % 7
}