// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladeback Sliver {1}{R}
//! Creature — Sliver, 2/2
//!
//! Hellbent — As long as you have no cards in hand, Sliver creatures you control have "{T}: This
//! creature deals 1 damage to target player or planeswalker."
// End of the generated card header.
// Provisional (unread af42144b9422, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladebackSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::grant(0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Hellbent")])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(1))])
    .card();
