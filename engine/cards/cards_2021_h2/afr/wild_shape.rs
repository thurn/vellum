// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Shape {G}
//! Instant
//!
//! Choose one. Until end of turn, target creature you control has that base power and toughness,
//! becomes that creature type, and gains that ability.
//! • 1/3 Turtle with hexproof.
//! • 1/5 Spider with reach.
//! • 3/3 Elephant with trample.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: &[TargetSpec] = &[TargetSpec::permanent(creature_you_control())];

pub static CARD: CardDef = Printed::WildShape
    .abilities(&[Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(3)),
                        Modification::SetSubtype(Subtype::Turtle),
                        Modification::AddKeywords(Keywords::HEXPROOF),
                    ],
                    Duration::EndOfTurn,
                ),
                YOURS,
            ),
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(5)),
                        Modification::SetSubtype(Subtype::Spider),
                        Modification::AddKeywords(Keywords::REACH),
                    ],
                    Duration::EndOfTurn,
                ),
                YOURS,
            ),
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::SetSubtype(Subtype::Elephant),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
                YOURS,
            ),
    ]))])
    .card();
