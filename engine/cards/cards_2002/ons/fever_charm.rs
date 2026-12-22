// Generated from the card store by `just card header`: notes go below the end marker.
//! Fever Charm {R}
//! Instant
//!
//! Choose one —
//! • Target creature gains haste until end of turn.
//! • Target creature gets +2/+0 until end of turn.
//! • Fever Charm deals 3 damage to target Wizard creature.
// End of the generated card header.
// Phase draft 51ad8ff62749: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeverCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Wizard),
                    ]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
