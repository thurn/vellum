// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderbrine Trapper {W}
//! Creature — Merfolk Scout, 2/1
//!
//! {1}, {T}, Tap another untapped creature you control: Tap target creature an opponent controls.
// End of the generated card header.
// Provisional (unread b7eba51b8d68, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::WanderbrineTrapper
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: true,
                    measure: Measure::Count(1),
                },
            ),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))
    .effect(&Effect::Tap(target()))])
    .card();
