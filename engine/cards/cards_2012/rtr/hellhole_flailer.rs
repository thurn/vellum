// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellhole Flailer {1}{B}{R}
//! Creature — Ogre Warrior, 3/2
//!
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
//! {2}{B}{R}, Sacrifice this creature: It deals damage equal to its power to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (unread 15dc5fad8723, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HellholeFlailer
    .abilities(&[
        Ability::UNLEASH[0],
        Ability::UNLEASH[1],
        Ability::activated(Cost::of(mana("{2}{B}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
