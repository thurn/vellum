// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Surgery {1}{U}
//! Enchantment
//!
//! Whenever an opponent shuffles their library, you may look at the top two cards of that library.
//! You may exile one of those cards. Then put the rest on top of that library in any order.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_PLAYER: Players = that_player();

pub static CARD: CardDef = Printed::PsychicSurgery
    .abilities(&[
        Ability::triggered(&Trigger::shuffles(Players::EachOpponent)).effect(&may(
            you(),
            &Effect::Dig {
                player: you(),
                library: Some(&THAT_PLAYER),
                look: Amount::Fixed(2),
                take: Taken::Choose(&Choose {
                    filter: Filter::Any,
                    count: 1,
                    up_to: true,
                    to: PutTo::Exile,
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Top,
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
