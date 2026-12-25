// Generated from the card store by `just card header`: notes go below the end marker.
//! Briar Patch {1}{G}{G}
//! Enchantment
//!
//! Whenever a creature attacks you, it gets -1/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 663f647d83fa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BriarPatch
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .attacking(Players::You)
        },
    )
    .effect(&modify(
        that_card(),
        &[Modification::ModifyPt(-1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
