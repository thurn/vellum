// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Memories {2}{U}
//! Enchantment
//!
//! When this enchantment enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a Clue, target player mills three cards.
// End of the generated card header.
// Provisional (unread 7c22f6650fe6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::FleetingMemories
    .abilities(&[
        when_enters(&investigate()),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
                )
            },
        )
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 3)),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
