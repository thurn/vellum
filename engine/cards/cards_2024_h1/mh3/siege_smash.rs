// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Smash {1}{R}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Choose one —
//! • Destroy target artifact.
//! • Target creature gets +3/+2 and gains trample until end of turn.
// End of the generated card header.
// Phase draft ac0e6ee2c4bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegeSmash
    .abilities(&[
        Ability::split_second(),
        Ability::modal(&Modal {
            tiered: false,
            choose: ModeCount::ONE,
            repeat: false,
            extra: None,
            modes: &[
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::Types(Types::ARTIFACT),
                    )],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[
                            Modification::ModifyPt(3, 2),
                            Modification::AddKeywords(Keywords::TRAMPLE),
                        ],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
            ],
            spree: false,
        }),
    ])
    .card();
