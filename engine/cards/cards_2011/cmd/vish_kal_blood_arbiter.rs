// Generated from the card store by `just card header`: notes go below the end marker.
//! Vish Kal, Blood Arbiter {4}{W}{B}{B}
//! Legendary Creature — Vampire, 5/5
//!
//! Flying, lifelink
//! Sacrifice a creature: Put X +1/+1 counters on Vish Kal, where X is the sacrificed creature's
//! power.
//! Remove all +1/+1 counters from Vish Kal: Target creature gets -1/-1 until end of turn for each
//! +1/+1 counter removed this way.
// End of the generated card header.
// Provisional (unread 0dfa9190ace9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VishKalBloodArbiter
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .where_x()
        .effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        }),
        Ability::activated(Cost::of_parts(&[CostPart::remove_all(
            CounterKind::PlusOne,
        )]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(
                &Amount::Paid(PaidAmount::CountersPaid),
                &Amount::Paid(PaidAmount::CountersPaid),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
