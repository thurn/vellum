//! Commander deck selection and legality before the kernel deals the game.

mod decks;
mod legality;

use vellum_module::{
    AssignedDeck, Assignment, CardFacts, DeckRoles, Format, FormatRules, Mode, Msg, Mulligan, Play,
    SeatRange, SetupInput, StartingLife, StartingPlayer, Teams, ZoneRule,
};

pub use legality::validate_with_color;

pub const MODES: &[Mode] = &[Mode {
    validate: Some(legality::validate),
    assign: Some(assign),
    ..Mode::new(
        "commander",
        || words::title().into(),
        Format::new(FormatRules {
            zones: ZoneRule::PerPlayer,
            mulligan: Mulligan::London,
            seats: SeatRange { min: 2, max: 6 },
            starting_life: StartingLife::Each(40),
            decks: DeckRoles::CommanderLibraryAndCompanion,
            minimum_deck: None,
            maximum_sideboard: 1,
            commander_damage: Some(21),
            poison: 10,
            starts: StartingPlayer::PlayOrDraw,
            teams: Teams::None,
        }),
        decks::DECKS,
    )
}];

fn assign(input: SetupInput<'_>, _: &dyn CardFacts) -> Result<Vec<Assignment>, Msg> {
    let Some(host) = input.seats.first().and_then(|seat| seat.deck) else {
        return Err(words::missing_deck().into());
    };
    let keys = input.decks.iter().map(|deck| deck.key);
    let host_index = keys
        .clone()
        .position(|key| key == host)
        .ok_or_else(|| words::unknown_deck(host))?;
    // Solo excludes the player's deck on every lap. In a room, start after the
    // host and include every deck on later laps. Human picks do not advance it.
    let mut solo = keys.clone().filter(|&key| key != host).cycle();
    let mut room = keys.cycle().skip(host_index + 1);
    Ok(input
        .seats
        .iter()
        .enumerate()
        .map(|(index, choice)| {
            let key = match input.play {
                Play::Solo if index == 0 => host,
                Play::Solo => solo.next().unwrap_or(host),
                Play::Room => choice.deck.unwrap_or_else(|| room.next().unwrap_or(host)),
            };
            Assignment {
                seat: choice.seat,
                deck: AssignedDeck::Offered(key.to_owned()),
            }
        })
        .collect())
}

/// Typed messages from this module's Fluent files.
pub mod words {
    use vellum_module as message_api;

    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}
