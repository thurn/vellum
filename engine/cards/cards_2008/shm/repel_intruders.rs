// Generated from the card store by `just card header`: notes go below the end marker.
//! Repel Intruders {3}{W/U}
//! Instant
//!
//! Create two 1/1 white Kithkin Soldier creature tokens if {W} was spent to cast this spell.
//! Counter up to one target creature spell if {U} was spent to cast this spell. (Do both if {W}{U}
//! was spent.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KITHKIN_SOLDIER: CardDef = Token::KithkinSoldierToken.card();

pub static CARD: CardDef = Printed::RepelIntruders
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(TargetKind::Spell, creature()))
        .effect(&sequence(&[
            if_then(
                Condition::SpentMana(mana("{W}")),
                &create_tokens(you(), &KITHKIN_SOLDIER, 2),
            ),
            if_then(Condition::SpentMana(mana("{U}")), &counter(target())),
        ]))])
    .card()
    .creating(&[&KITHKIN_SOLDIER]);
