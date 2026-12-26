// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of Clear Skies {3}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying, ward {2}
//! Domain — Whenever this creature deals combat damage to a player, reveal the top X cards of your
//! library, where X is the number of basic land types among lands you control. An opponent
//! separates those cards into two piles. Put one pile into your hand and the other into your
//! graveyard. (Piles can be empty.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfClearSkies
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .where_x()
            .effect(&dig_looking(
                you(),
                Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Taken::OpponentSeparatesPiles,
                LibraryRest::Graveyard,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Domain")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
