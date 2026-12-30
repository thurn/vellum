// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Handed Axe {2}{R}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, double its power until end of turn.
//! Equip {1}{R}
//!
//! Sweeping Cleave {1}{R}
//! Instant — Adventure
//!
//! Target creature you control gains double strike until end of turn. (Then exile this card. You
//! may cast the artifact later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TwoHandedAxe,
    PrintedShape::TwoHandedAxe,
    &[
        Printed::TwoHandedAxe.abilities(&[
            Ability::triggered(
                &const {
                    Trigger::of(
                        vellum_card::TriggerEvent::Attacks,
                        vellum_card::Subject::AttachedTo,
                    )
                },
            )
            .effect(&modify(
                Objects::TriggeredOn,
                &[Modification::MultiplyPt {
                    factor: 2,
                    power: true,
                    toughness: false,
                }],
                Duration::EndOfTurn,
            )),
            Ability::equip(mana("{1}{R}")),
        ]),
        Printed::SweepingCleave.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ))]),
    ],
);
