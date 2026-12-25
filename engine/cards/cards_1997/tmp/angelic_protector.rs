// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Protector {3}{W}
//! Creature — Angel, 2/2
//!
//! Flying
//! Whenever this creature becomes the target of a spell or ability, this creature gets +0/+3 until
//! end of turn.
// End of the generated card header.
// Provisional (unread e51fc5e9784e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicProtector
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
