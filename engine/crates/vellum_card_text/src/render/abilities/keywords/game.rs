//! The keyword lines of day and night, and of a player's speed.

use super::Ability;

/// A keyword that gives the game or a player a state of its own: daybound and nightbound (day
/// and night), and start your engines! (a player's speed).
pub(super) fn game_keyword(ability: &Ability, reminder: bool) -> Option<String> {
    day_night(ability, reminder)
        .or_else(|| start_your_engines(ability, reminder))
        .or_else(|| living_metal(ability, reminder))
}

/// Living metal (CR 702.161a), with Oracle's reminder text.
fn living_metal(ability: &Ability, reminder: bool) -> Option<String> {
    ability.is_living_metal().then(|| {
        if reminder {
            "Living metal (During your turn, this Vehicle is also a creature.)".to_owned()
        } else {
            "Living metal".to_owned()
        }
    })
}

/// Daybound's or nightbound's whole ability (CR 702.145b, CR 702.145e), with Oracle's
/// reminder text.
fn day_night(ability: &Ability, reminder: bool) -> Option<String> {
    let daybound = ability.is_daybound();
    if !daybound && !ability.is_nightbound() {
        return None;
    }
    Some(match (daybound, reminder) {
        (true, true) => "Daybound (If a player casts no spells during their own turn, it \
                         becomes night next turn.)"
            .to_owned(),
        (false, true) => "Nightbound (If a player casts at least two spells during their own \
                          turn, it becomes day next turn.)"
            .to_owned(),
        (true, false) => "Daybound".to_owned(),
        (false, false) => "Nightbound".to_owned(),
    })
}

/// Start your engines! (CR 702.179a), with Oracle's reminder text.
fn start_your_engines(ability: &Ability, reminder: bool) -> Option<String> {
    if !ability.is_start_your_engines() {
        return None;
    }
    Some(if reminder {
        "Start your engines! (If you have no speed, it starts at 1. It increases once on each of \
         your turns when an opponent loses life. Max speed is 4.)"
            .to_owned()
    } else {
        "Start your engines!".to_owned()
    })
}
