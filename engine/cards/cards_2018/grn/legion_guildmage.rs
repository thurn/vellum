// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion Guildmage {R}{W}
//! Creature — Human Wizard, 2/2
//!
//! {5}{R}, {T}: This creature deals 3 damage to each opponent.
//! {2}{W}, {T}: Tap another target creature.
// End of the generated card header.
// Provisional (unread adad786390d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegionGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}{R}"), &[CostPart::TAP])).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(3),
            },
        ),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&Effect::Tap(target())),
    ])
    .card();
