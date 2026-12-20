// Generated from the card store by `just card header`: notes go below the end marker.
//! Incinerating Blast {4}{R}
//! Sorcery
//!
//! Incinerating Blast deals 6 damage to target creature.
//! You may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft cb7e7c65478a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncineratingBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ]))])
    .card();
