// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of the Ur-Dragon {W}{U}{B}{R}{G}
//! Legendary Creature — Dragon Avatar, 4/4
//!
//! Flying
//! {2}: Search your library for a Dragon permanent card and put it into your graveyard. If you do,
//! Scion of the Ur-Dragon becomes a copy of that card until end of turn. Then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScionOfTheUrDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&sequence(&[
            Effect::Search {
                player: you(),
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Dragon),
                    Filter::Types(Types::PERMANENT),
                ]),
                count: Amount::Fixed(1),
                found: Found::IntoGraveyard,
            },
            if_then(
                if_you_do(),
                &become_copy(this(), those(), Duration::EndOfTurn),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
