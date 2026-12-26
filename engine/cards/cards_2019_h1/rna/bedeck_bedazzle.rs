// Generated from the card store by `just card header`: notes go below the end marker.
//! Bedeck {B/R}{B/R}
//! Instant
//!
//! Target creature gets +3/-3 until end of turn.
//!
//! Bedazzle {4}{B}{R}
//! Instant
//!
//! Destroy target nonbasic land. Bedazzle deals 2 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread cbf5abca6d42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::BedeckBedazzle,
    PrintedShape::Bedeck,
    &[
        Printed::Bedeck.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(3, -3)],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Bedazzle.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                    ]),
                ),
                TargetSpec::one(
                    TargetKind::PermanentOrOpponent,
                    Filter::Types(Types::PLANESWALKER),
                ),
            ])
            .effect(&sequence(&[
                destroy(target()),
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(1)),
                    amount: Amount::Fixed(2),
                },
            ]))]),
    ],
);
