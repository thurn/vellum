// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornscape Master {2}{G}{G}
//! Creature — Human Wizard, 2/2
//!
//! {R}{R}, {T}: This creature deals 2 damage to target creature.
//! {W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread b10da7661f52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornscapeMaster
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
