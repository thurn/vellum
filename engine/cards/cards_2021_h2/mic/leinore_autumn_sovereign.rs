// Generated from the card store by `just card header`: notes go below the end marker.
//! Leinore, Autumn Sovereign {2}{G}{W}
//! Legendary Creature — Human Noble, 0/4
//!
//! Coven — At the beginning of combat on your turn, put a +1/+1 counter on up to one target
//! creature you control. Then if you control three or more creatures with different powers, draw a
//! card.
// End of the generated card header.
// Provisional (unread 69dcd7831fcc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeinoreAutumnSovereign
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .coven()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                if_then(
                    Condition::Compare(
                        Amount::Distinct(
                            Quality::Power,
                            &permanents(Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ])),
                        ),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &draw(you(), 1),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
