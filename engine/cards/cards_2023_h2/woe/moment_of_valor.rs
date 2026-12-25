// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Valor {2}{W}
//! Instant
//!
//! Choose one —
//! • Untap target creature. It gets +1/+0 and gains indestructible until end of turn.
//! • Destroy target creature with power 4 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentOfValor
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    ],
                    Duration::EndOfTurn,
                ),
            ]),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                power_at_least(4),
            ]))],
        ),
    ]))])
    .card();
