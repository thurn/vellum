// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalking Assassin {1}{U}{B}
//! Creature — Human Assassin, 1/1
//!
//! {3}{U}, {T}: Tap target creature.
//! {3}{B}, {T}: Destroy target tapped creature.
// End of the generated card header.
// Provisional (unread 882f827b8efb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalkingAssassin
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
