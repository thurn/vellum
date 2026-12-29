// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophet of the Scarab {4}{U}
//! Creature — Zombie Wizard, 3/4
//!
//! Vigilance
//! When this creature enters, draw cards equal to the number of Zombies you control or the number
//! of Zombie cards in your graveyard, whichever is greater.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ZOMBIES_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Zombie),
    yours(),
])));
const ZOMBIE_CARDS_IN_GRAVEYARD: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &Players::You,
    filter: Filter::Subtype(Subtype::Zombie),
});

pub static CARD: CardDef = Printed::ProphetOfTheScarab
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&Effect::Draw {
        player: you(),
        count: Amount::If {
            condition: &Condition::Compare(
                ZOMBIES_YOU_CONTROL,
                Comparison::AtLeast,
                ZOMBIE_CARDS_IN_GRAVEYARD,
            ),
            then: &ZOMBIES_YOU_CONTROL,
            otherwise: &ZOMBIE_CARDS_IN_GRAVEYARD,
        },
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
