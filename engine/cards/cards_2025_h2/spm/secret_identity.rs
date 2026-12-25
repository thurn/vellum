// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret Identity {U}
//! Instant
//!
//! Choose one —
//! • Conceal — Until end of turn, target creature you control becomes a Citizen with base power and
//! toughness 1/1 and gains hexproof.
//! • Reveal — Until end of turn, target creature you control becomes a Hero with base power and
//! toughness 3/4 and gains flying and vigilance.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretIdentity
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        shared: None,
        spree: false,
        escalate: ManaCost::NONE,
        modes: &[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::SetSubtype(Subtype::Citizen),
                        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                        Modification::AddKeywords(Keywords::HEXPROOF),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::permanent(Filter::All(&[creature(), yours()]))],
            )
            .costed(ManaCost::NONE, Some("Conceal")),
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::SetSubtype(Subtype::Hero),
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
                        Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::permanent(Filter::All(&[creature(), yours()]))],
            )
            .costed(ManaCost::NONE, Some("Reveal")),
        ],
    })])
    .card();
