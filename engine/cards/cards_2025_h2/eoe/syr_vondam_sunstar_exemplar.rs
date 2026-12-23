// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Vondam, Sunstar Exemplar {W}{B}
//! Legendary Creature — Human Knight, 2/2
//!
//! Vigilance, menace
//! Whenever another creature you control dies or is put into exile, put a +1/+1 counter on Syr
//! Vondam and you gain 1 life.
//! When Syr Vondam dies or is put into exile while its power is 4 or greater, destroy up to one
//! target nonland permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SyrVondamSunstarExemplar
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::DiesOrExiled,
            Subject::Another(Filter::All(&[creature(), yours()])),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            gain_life(you(), 1),
        ])),
        Trigger::of(TriggerEvent::DiesOrExiled, Subject::This)
            .while_(&Condition::Compare(
                Amount::Power(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
    ])
    .card();
