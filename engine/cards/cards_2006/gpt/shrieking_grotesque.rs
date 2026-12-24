// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrieking Grotesque {2}{W}
//! Creature — Gargoyle, 2/1
//!
//! Flying
//! When this creature enters, if {B} was spent to cast it, target player discards a card.
// End of the generated card header.
// Provisional (unread 641d22e171bd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekingGrotesque
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::SpentMana(mana("{B}")))
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .card();
