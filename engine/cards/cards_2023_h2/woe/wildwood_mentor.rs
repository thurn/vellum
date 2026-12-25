// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildwood Mentor {2}{G}
//! Creature — Treefolk, 1/1
//!
//! Whenever a token you control enters, put a +1/+1 counter on this creature.
//! Whenever this creature attacks, another target attacking creature gets +X/+X until end of turn,
//! where X is this creature's power.
// End of the generated card header.
// Provisional (unread 4f57ff7a58b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
);

pub static CARD: CardDef = Printed::WildwoodMentor
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Power(Objects::This),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
