// Generated from the card store by `just card header`: notes go below the end marker.
//! Dathon and Picard at El-Adrel {2}{G}
//! Instant
//!
//! Choose one —
//! • Temba, His Arms Wide — Target creature gets +3/+3 and gains trample until end of turn.
//! • Shaka, When the Walls Fell — Each opponent sacrifices a nontoken artifact or enchantment of
//! their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DathonAndPicardAtElAdrel
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Temba, His Arms Wide")),
        Mode::new(
            &sacrifice_chosen(
                each_opponent(),
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                    Filter::Not(&Filter::Token),
                ]),
                1,
            ),
            &[],
        )
        .costed(ManaCost::NONE, Some("Shaka, When the Walls Fell")),
    ]))])
    .card();
