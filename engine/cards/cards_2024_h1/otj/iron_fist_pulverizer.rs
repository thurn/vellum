// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron-Fist Pulverizer {4}{R}
//! Creature — Giant Warrior, 4/5
//!
//! Reach
//! Whenever you cast your second spell each turn, this creature deals 2 damage to target opponent.
//! Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 1475dd602745, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronFistPulverizer
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        deal_damage_to(target_player(), 2),
        scry(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
