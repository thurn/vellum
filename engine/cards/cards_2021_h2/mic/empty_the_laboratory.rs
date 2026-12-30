// Generated from the card store by `just card header`: notes go below the end marker.
//! Empty the Laboratory {X}{U}{U}
//! Sorcery
//!
//! Sacrifice X Zombies, then reveal cards from the top of your library until you reveal a number of
//! Zombie creature cards equal to the number of Zombies sacrificed this way. Put those cards onto
//! the battlefield and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ZOMBIE_CREATURE: Filter = Filter::All(&[creature(), Filter::Subtype(Subtype::Zombie)]);

pub static CARD: CardDef = Printed::EmptyTheLaboratory
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::SacrificeChosen {
            player: you(),
            filter: Filter::Subtype(Subtype::Zombie),
            count: Amount::X,
            distinct_types: Types::NONE,
            other: false,
        },
        Effect::RevealUntilCounted {
            player: you(),
            filter: ZOMBIE_CREATURE,
            count: Amount::ThatMany,
            then: &Revealed::new(
                PutTo::Battlefield { tapped: false },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
