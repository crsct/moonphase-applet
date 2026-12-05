//! Pure moon-phase logic, independent of the UI so it can be unit tested.

use chrono::{DateTime, TimeZone};
use moontool::moon::{ForDateTime, MoonCalendar, MoonPhase};

pub const SECONDS_PER_DAY: i64 = 86_400;

/// Unix epoch expressed as a Julian date.
const UNIX_EPOCH_JD: f64 = 2_440_587.5;

/// Declares the phase icons once: their names and their SVG data embedded in the binary,
/// so the applet needs no icon installation and can tint them with the panel theme.
macro_rules! phase_icons {
    ($($name:literal),* $(,)?) => {
        /// Phase icons in lunation order: one per ~1.05 days, starting at new moon.
        pub const ICON_NAMES: [&str; 28] = [$($name),*];
        /// SVG data for [`ICON_NAMES`], same order.
        pub static ICON_SVGS: [&[u8]; 28] = [
            $(include_bytes!(concat!("../resources/icons/phases/", $name, ".svg"))),*
        ];
    };
}

phase_icons![
    "wi-moon-new",
    "wi-moon-waxing-crescent-1",
    "wi-moon-waxing-crescent-2",
    "wi-moon-waxing-crescent-3",
    "wi-moon-waxing-crescent-4",
    "wi-moon-waxing-crescent-5",
    "wi-moon-waxing-crescent-6",
    "wi-moon-first-quarter",
    "wi-moon-waxing-gibbous-1",
    "wi-moon-waxing-gibbous-2",
    "wi-moon-waxing-gibbous-3",
    "wi-moon-waxing-gibbous-4",
    "wi-moon-waxing-gibbous-5",
    "wi-moon-waxing-gibbous-6",
    "wi-moon-full",
    "wi-moon-waning-gibbous-1",
    "wi-moon-waning-gibbous-2",
    "wi-moon-waning-gibbous-3",
    "wi-moon-waning-gibbous-4",
    "wi-moon-waning-gibbous-5",
    "wi-moon-waning-gibbous-6",
    "wi-moon-third-quarter",
    "wi-moon-waning-crescent-1",
    "wi-moon-waning-crescent-2",
    "wi-moon-waning-crescent-3",
    "wi-moon-waning-crescent-4",
    "wi-moon-waning-crescent-5",
    "wi-moon-waning-crescent-6",
];

/// Index into [`ICON_NAMES`] for a position in the lunation (0.0 = new, 0.5 = full).
#[must_use]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn icon_index(fraction_of_lunation: f64) -> usize {
    let fraction = fraction_of_lunation.rem_euclid(1.0);
    (fraction * ICON_NAMES.len() as f64).round() as usize % ICON_NAMES.len()
}

/// The eight named phases, matching moontool's naming.
pub use moontool::moon::Phase;

/// Named phase for an icon step: principal phases get exactly one step each.
#[must_use]
pub fn phase_for_icon(index: usize) -> Phase {
    match index {
        0 => Phase::NewMoon,
        1..=6 => Phase::WaxingCrescent,
        7 => Phase::FirstQuarter,
        8..=13 => Phase::WaxingGibbous,
        14 => Phase::FullMoon,
        15..=20 => Phase::WaningGibbous,
        21 => Phase::LastQuarter,
        _ => Phase::WaningCrescent,
    }
}

/// Translation key for a phase.
#[must_use]
pub fn phase_key(phase: Phase) -> &'static str {
    match phase {
        Phase::NewMoon => "new-moon",
        Phase::WaxingCrescent => "waxing-crescent",
        Phase::FirstQuarter => "first-quarter",
        Phase::WaxingGibbous => "waxing-gibbous",
        Phase::FullMoon => "full-moon",
        Phase::WaningGibbous => "waning-gibbous",
        Phase::LastQuarter => "last-quarter",
        Phase::WaningCrescent => "waning-crescent",
    }
}

#[allow(clippy::cast_possible_truncation)]
fn julian_to_unix(julian_date: f64) -> i64 {
    ((julian_date - UNIX_EPOCH_JD) * SECONDS_PER_DAY as f64).round() as i64
}

/// Age of the moon split into whole days, hours and minutes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Age {
    pub days: u32,
    pub hours: u32,
    pub minutes: u32,
}

impl Age {
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn from_days(age_days: f64) -> Self {
        let total_minutes = (age_days.max(0.0) * 1440.0).floor() as u32;
        Self {
            days: total_minutes / 1440,
            hours: total_minutes / 60 % 24,
            minutes: total_minutes % 60,
        }
    }
}

/// The principal phases of one lunation, as Unix timestamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    LastNewMoon,
    FirstQuarter,
    FullMoon,
    LastQuarter,
    NextNewMoon,
}

impl Event {
    pub const ALL: [Event; 5] = [
        Event::LastNewMoon,
        Event::FirstQuarter,
        Event::FullMoon,
        Event::LastQuarter,
        Event::NextNewMoon,
    ];

    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Event::LastNewMoon => "last-new-moon",
            Event::FirstQuarter => "first-quarter",
            Event::FullMoon => "full-moon",
            Event::LastQuarter => "last-quarter",
            Event::NextNewMoon => "next-new-moon",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lunation {
    pub number: i64,
    /// Timestamps in [`Event::ALL`] order.
    pub events: [i64; 5],
}

impl Lunation {
    #[must_use]
    pub fn containing(timestamp: i64) -> Self {
        let cal = MoonCalendar::for_julian_date(unix_to_julian(timestamp));
        Self {
            number: cal.lunation,
            events: [
                julian_to_unix(cal.last_new_moon),
                julian_to_unix(cal.first_quarter),
                julian_to_unix(cal.full_moon),
                julian_to_unix(cal.last_quarter),
                julian_to_unix(cal.next_new_moon),
            ],
        }
    }

    #[must_use]
    pub fn contains(&self, timestamp: i64) -> bool {
        (self.events[0]..self.events[4]).contains(&timestamp)
    }

    #[must_use]
    pub fn get(&self, event: Event) -> i64 {
        self.events[event as usize]
    }

    /// Position in the lunation, interpolated piecewise between the principal phases so
    /// that each of them lands exactly on 0.0, 0.25, 0.5 and 0.75. Lunations vary in
    /// length by more than half a day, so a single mean month would drift off.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn fraction_at(&self, timestamp: i64) -> f64 {
        let quarter = self
            .events
            .windows(2)
            .position(|w| timestamp < w[1])
            .unwrap_or(3);
        let (start, end) = (self.events[quarter], self.events[quarter + 1]);
        let within = ((timestamp - start) as f64 / (end - start) as f64).clamp(0.0, 1.0);
        (quarter as f64 + within) / 4.0
    }
}

#[allow(clippy::cast_precision_loss)]
fn unix_to_julian(timestamp: i64) -> f64 {
    timestamp as f64 / SECONDS_PER_DAY as f64 + UNIX_EPOCH_JD
}

/// Everything the applet displays for one moment in time.
#[derive(Clone, Debug)]
pub struct MoonState {
    pub timestamp: i64,
    pub phase: Phase,
    pub age: Age,
    pub fraction_of_lunation: f64,
    pub fraction_illuminated: f64,
    pub lunation: Lunation,
}

impl MoonState {
    #[must_use]
    pub fn at(timestamp: i64) -> Self {
        Self::with_lunation(timestamp, Lunation::containing(timestamp))
    }

    #[allow(clippy::cast_precision_loss)]
    fn with_lunation(timestamp: i64, lunation: Lunation) -> Self {
        let fraction_of_lunation = lunation.fraction_at(timestamp);
        let age_days =
            (timestamp - lunation.get(Event::LastNewMoon)) as f64 / SECONDS_PER_DAY as f64;
        Self {
            timestamp,
            phase: phase_for_icon(icon_index(fraction_of_lunation)),
            age: Age::from_days(age_days),
            fraction_of_lunation,
            fraction_illuminated: MoonPhase::for_julian_date(unix_to_julian(timestamp))
                .fraction_illuminated,
            lunation,
        }
    }

    /// Move to `timestamp`, recomputing the lunation calendar only when we leave it
    /// (forwards, or backwards after e.g. a clock change).
    pub fn advance(&mut self, timestamp: i64) {
        let lunation = if self.lunation.contains(timestamp) {
            self.lunation.clone()
        } else {
            Lunation::containing(timestamp)
        };
        *self = Self::with_lunation(timestamp, lunation);
    }

    #[must_use]
    pub fn icon_name(&self) -> &'static str {
        ICON_NAMES[icon_index(self.fraction_of_lunation)]
    }
}

/// Format a Unix timestamp in the given timezone with a chrono format string.
#[must_use]
pub fn format_timestamp<Tz: TimeZone>(
    timestamp: i64,
    tz: &Tz,
    format: &str,
    locale: chrono::Locale,
) -> String
where
    Tz::Offset: std::fmt::Display,
{
    DateTime::from_timestamp(timestamp, 0)
        .map(|utc| {
            utc.with_timezone(tz)
                .format_localized(format, locale)
                .to_string()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, Utc};

    fn ts(s: &str) -> i64 {
        DateTime::parse_from_rfc3339(s).unwrap().timestamp()
    }

    /// Published phases (USNO) for December 2024, in UTC.
    const NEW_MOON: &str = "2024-12-01T06:21:00Z";
    const FIRST_QUARTER: &str = "2024-12-08T15:26:00Z";
    const FULL_MOON: &str = "2024-12-15T09:01:00Z";
    const LAST_QUARTER: &str = "2024-12-22T22:18:00Z";
    const NEXT_NEW_MOON: &str = "2024-12-30T22:27:00Z";

    fn assert_close(actual: i64, expected: &str) {
        let diff = (actual - ts(expected)).abs();
        assert!(
            diff <= 20 * 60,
            "expected {expected}, got {} ({diff}s off)",
            DateTime::from_timestamp(actual, 0).unwrap()
        );
    }

    #[test]
    fn lunation_matches_published_phases() {
        let lunation = Lunation::containing(ts("2024-12-10T12:00:00Z"));
        assert_close(lunation.get(Event::LastNewMoon), NEW_MOON);
        assert_close(lunation.get(Event::FirstQuarter), FIRST_QUARTER);
        assert_close(lunation.get(Event::FullMoon), FULL_MOON);
        assert_close(lunation.get(Event::LastQuarter), LAST_QUARTER);
        assert_close(lunation.get(Event::NextNewMoon), NEXT_NEW_MOON);
    }

    #[test]
    fn principal_phases_get_their_own_icons() {
        assert_eq!(MoonState::at(ts(NEW_MOON)).icon_name(), "wi-moon-new");
        assert_eq!(
            MoonState::at(ts(FIRST_QUARTER)).icon_name(),
            "wi-moon-first-quarter"
        );
        assert_eq!(MoonState::at(ts(FULL_MOON)).icon_name(), "wi-moon-full");
        assert_eq!(
            MoonState::at(ts(LAST_QUARTER)).icon_name(),
            "wi-moon-third-quarter"
        );
    }

    #[test]
    fn icons_advance_monotonically_through_every_step() {
        let lunation = Lunation::containing(ts("2024-12-10T12:00:00Z"));
        let mut seen = vec![];
        let mut t = lunation.get(Event::LastNewMoon);
        while t < lunation.get(Event::NextNewMoon) {
            let i = icon_index(MoonState::at(t).fraction_of_lunation);
            if seen.last() != Some(&i) {
                seen.push(i);
            }
            t += 3600;
        }
        // Icons are rounded, so the new-moon icon is already back shortly before new moon.
        assert_eq!(seen, (0..ICON_NAMES.len()).chain([0]).collect::<Vec<_>>());
    }

    #[test]
    fn icon_index_wraps_around() {
        assert_eq!(icon_index(0.0), 0);
        assert_eq!(icon_index(0.999), 0);
        assert_eq!(icon_index(1.0), 0);
        assert_eq!(icon_index(-0.001), 0);
        assert_eq!(icon_index(0.5), 14);
    }

    #[test]
    fn every_icon_is_an_svg() {
        for (name, svg) in ICON_NAMES.iter().zip(ICON_SVGS) {
            let svg = std::str::from_utf8(svg).unwrap();
            assert!(
                svg.contains("<svg") && svg.contains("<path"),
                "{name} is not an SVG"
            );
        }
    }

    #[test]
    fn age_is_split_into_days_hours_minutes() {
        assert_eq!(
            Age::from_days(0.0),
            Age {
                days: 0,
                hours: 0,
                minutes: 0
            }
        );
        assert_eq!(
            Age::from_days(1.5),
            Age {
                days: 1,
                hours: 12,
                minutes: 0
            }
        );
        assert_eq!(
            Age::from_days(29.4),
            Age {
                days: 29,
                hours: 9,
                minutes: 36
            }
        );
        assert_eq!(
            Age::from_days(-0.1),
            Age {
                days: 0,
                hours: 0,
                minutes: 0
            }
        );
    }

    #[test]
    fn fraction_hits_principal_phases_exactly() {
        let lunation = Lunation::containing(ts("2024-12-10T12:00:00Z"));
        for (event, expected) in Event::ALL[..4].iter().zip([0.0, 0.25, 0.5, 0.75]) {
            assert!((lunation.fraction_at(lunation.get(*event)) - expected).abs() < 1e-9);
        }
    }

    #[test]
    fn phase_name_matches_icon() {
        assert_eq!(MoonState::at(ts(FULL_MOON)).phase, Phase::FullMoon);
        assert_eq!(
            MoonState::at(ts(FULL_MOON) + 3 * SECONDS_PER_DAY).phase,
            Phase::WaningGibbous
        );
        assert_eq!(
            MoonState::at(ts(NEW_MOON) + 3 * SECONDS_PER_DAY).phase,
            Phase::WaxingCrescent
        );
    }

    #[test]
    fn illumination_is_physical() {
        assert!(MoonState::at(ts(FULL_MOON)).fraction_illuminated > 0.99);
        assert!(MoonState::at(ts(NEW_MOON)).fraction_illuminated < 0.01);
    }

    #[test]
    fn age_is_zero_at_new_moon() {
        let age = MoonState::at(ts(NEW_MOON) + 60).age;
        assert_eq!((age.days, age.hours), (0, 0));
    }

    #[test]
    fn advance_keeps_lunation_within_it() {
        let mut state = MoonState::at(ts("2024-12-10T12:00:00Z"));
        let number = state.lunation.number;
        state.advance(ts("2024-12-20T12:00:00Z"));
        assert_eq!(state.lunation.number, number);
        assert_eq!(state.phase, Phase::WaningGibbous);
    }

    #[test]
    fn advance_recomputes_lunation_after_next_new_moon() {
        let mut state = MoonState::at(ts("2024-12-10T12:00:00Z"));
        let number = state.lunation.number;
        state.advance(ts("2024-12-31T12:00:00Z"));
        assert_eq!(state.lunation.number, number + 1);
        assert_close(state.lunation.get(Event::LastNewMoon), NEXT_NEW_MOON);
    }

    #[test]
    fn advance_recomputes_lunation_when_clock_goes_back() {
        let mut state = MoonState::at(ts("2024-12-10T12:00:00Z"));
        let number = state.lunation.number;
        state.advance(ts("2024-11-25T12:00:00Z"));
        assert_eq!(state.lunation.number, number - 1);
        assert!(state.lunation.contains(state.timestamp));
    }

    #[test]
    fn timestamps_are_shown_in_local_time() {
        let full = ts("2024-12-15T09:01:00Z");
        let berlin = FixedOffset::east_opt(3600).unwrap();
        let fmt = "%a %d.%m.%Y %H:%M";
        assert_eq!(
            format_timestamp(full, &Utc, fmt, chrono::Locale::en_US),
            "Sun 15.12.2024 09:01"
        );
        assert_eq!(
            format_timestamp(full, &berlin, fmt, chrono::Locale::de_DE),
            "So 15.12.2024 10:01"
        );
    }
}
