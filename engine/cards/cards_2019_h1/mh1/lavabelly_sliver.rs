// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavabelly Sliver {1}{R}{W}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have "When this creature enters, it deals 1 damage to target player
//! or planeswalker and you gain 1 life."
// End of the generated card header.
// Provisional (unread dc31683accb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavabellySliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            gain_life(you(), 1),
        ]))])
    .card();
