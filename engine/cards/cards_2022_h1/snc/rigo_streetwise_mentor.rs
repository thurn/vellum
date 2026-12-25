// Generated from the card store by `just card header`: notes go below the end marker.
//! Rigo, Streetwise Mentor {G/W}{W}{W/U}
//! Legendary Creature — Cat Citizen, 2/2
//!
//! Rigo enters with a shield counter on it. (If it would be dealt damage or destroyed, remove a
//! shield counter from it instead.)
//! Whenever you attack a player or planeswalker with one or more creatures with power 1 or less,
//! draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RigoStreetwiseMentor
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[creature(), power_at_most(1)]),
            Declared::ANY.at_player_or_planeswalker(),
        ))
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
