// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Down {G}
//! Sorcery
//!
//! Choose one —
//! • Take Down deals 4 damage to target creature with flying.
//! • Take Down deals 1 damage to each creature with flying.
// End of the generated card header.
// Phase draft 3ce14beef615: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakeDown
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            )],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
                amount: Amount::Fixed(1),
            },
            &[],
        ),
    ]))])
    .card();
