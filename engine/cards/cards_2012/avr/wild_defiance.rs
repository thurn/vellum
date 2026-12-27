// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Defiance {2}{G}
//! Enchantment
//!
//! Whenever a creature you control becomes the target of an instant or sorcery spell, that creature
//! gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::WildDefiance
    .abilities(&[
        Ability::triggered(&Trigger::permanent_becomes_target_of_spell(
            Subject::A(creature_you_control()),
            &instant_or_sorcery(),
        ))
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
