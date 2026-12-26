// Generated from the card store by `just card header`: notes go below the end marker.
//! Break Ties {2}{W}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Exile target card from a graveyard.
//! Reinforce 1—{W} ({W}, Discard this card: Put a +1/+1 counter on target creature.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakTies
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
            ),
        ])),
        Ability::reinforce(1, mana("{W}")),
    ])
    .card();
