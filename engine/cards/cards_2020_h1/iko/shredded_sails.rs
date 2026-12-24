// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredded Sails {1}{R}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Shredded Sails deals 4 damage to target creature with flying.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 4077aca7f7db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShreddedSails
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
        ])),
        Ability::cycling(mana("{2}")),
    ])
    .card();
