// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch Hunter {2}{W}{W}
//! Creature — Human Cleric, 1/1
//!
//! {T}: This creature deals 1 damage to target player or planeswalker.
//! {1}{W}{W}, {T}: Return target creature an opponent controls to its owner's hand.
// End of the generated card header.
// Provisional (unread a47d5514b7f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchHunter
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of(mana("{1}{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
