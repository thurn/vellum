// Generated from the card store by `just card header`: notes go below the end marker.
//! Syndicate Guildmage {W}{B}
//! Creature — Human Cleric, 2/2
//!
//! {1}{W}, {T}: Tap target creature with power 4 or greater.
//! {4}{B}, {T}: This creature deals 2 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread fb5b7efba90e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyndicateGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            ))
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{4}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
