// Generated from the card store by `just card header`: notes go below the end marker.
//! Hope-Ender Coatl {2}{U}
//! Creature — Eldrazi Snake, 2/2
//!
//! Devoid (This card has no color.)
//! Flash
//! When you cast this spell, counter target spell an opponent controls unless they pay {1}.
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static COUNTER: Effect = Effect::Counter(target());

pub static CARD: CardDef = Printed::HopeEnderCoatl
    .keywords(
        Keywords::DEVOID
            .union(Keywords::FLASH)
            .union(Keywords::FLYING),
    )
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Whose(&Players::EachOpponent),
        ))
        .effect(&Effect::Unless {
            effect: &COUNTER,
            player: Players::ControllerOf(Objects::Target(SpecIx::new(0))),
            cost: Cost::of(mana("{1}"), &[]),
        })])
    .card();
