// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloven Casting {5}{U}{R}
//! Enchantment
//!
//! Whenever you cast a multicolored instant or sorcery spell, you may pay {1}. If you do, copy that
//! spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (unread cf6a9e751037, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[instant_or_sorcery(), Filter::Multicolored]) },
);

pub static CARD: CardDef = Printed::ClovenCasting
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
    ]))])
    .card();
