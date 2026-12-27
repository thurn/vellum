// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Sleuth {1}{U}
//! Creature — Human Rogue, 2/1
//!
//! When you sacrifice a Clue, transform this creature.
//!
//! Bearer of Overwhelming Truths
//! Creature — Human Wizard, 3/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever this creature deals combat damage to a player, investigate. (Create a Clue token. It's
//! an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 27303b38920a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = card_with_shape(
    Card::DaringSleuth,
    PrintedShape::DaringSleuth,
    &[
        Printed::DaringSleuth.abilities(&[Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
                )
            },
        )
        .effect(&transform(this()))]),
        Printed::BearerOfOverwhelmingTruths.abilities(&[
            Ability::prowess(),
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&investigate()),
        ]),
    ],
)
.creating(&[&crate::tokens::CLUE]);
