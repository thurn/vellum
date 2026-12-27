// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Punch {1}{G}
//! Sorcery
//!
//! Target creature you control fights target creature you don't control.
//! Ferocious — The creature you control gets +2/+2 until end of turn before it fights if you
//! control a creature with power 4 or greater.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavagePunch
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        creature(),
                        yours(),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ),
            fight(target(), nth_target(1)),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();
