// Generated from the card store by `just card header`: notes go below the end marker.
//! Spikefield Hazard {R}
//! Instant
//!
//! Spikefield Hazard deals 1 damage to any target. If a permanent dealt damage this way would die
//! this turn, exile it instead.
//!
//! Spikefield Cave
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::SpikefieldHazard,
    PrintedShape::SpikefieldHazard,
    &[
        Printed::SpikefieldHazard.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Fixed(1),
                },
                exile_instead_if_dies_this_turn(those()),
            ]))]),
        Printed::SpikefieldCave.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);
