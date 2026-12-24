// Generated from the card store by `just card header`: notes go below the end marker.
//! Sita Varma, Masked Racer {G}{U}
//! Legendary Creature — Human Rogue, 2/3
//!
//! Exhaust — {X}{G}{G}{U}: Put X +1/+1 counters on Sita Varma. Then you may have the base power and
//! toughness of each other creature you control become equal to Sita Varma's power until end of
//! turn. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SitaVarmaMaskedRacer
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{G}{G}{U}")))
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
            may(
                you(),
                &modify(
                    Objects::Other(&permanents(creature_you_control())),
                    &[Modification::SetBasePt(
                        &Amount::Power(Objects::This),
                        &Amount::Power(Objects::This),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))
        .exhaust()])
    .card();
