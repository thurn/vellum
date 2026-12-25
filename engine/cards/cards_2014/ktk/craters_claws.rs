// Generated from the card store by `just card header`: notes go below the end marker.
//! Crater's Claws {X}{R}
//! Sorcery
//!
//! Crater's Claws deals X damage to any target.
//! Ferocious — Crater's Claws deals X plus 2 damage instead if you control a creature with power 4
//! or greater.
// End of the generated card header.
// Provisional (unread 8e4a5cf86717, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CratersClaws
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Plus(2, &Amount::X),
            },
            &Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_last(0, "Ferocious")])
    .card();
