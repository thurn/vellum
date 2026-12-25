// Generated from the card store by `just card header`: notes go below the end marker.
//! Mawloc {X}{R}{G}
//! Creature — Tyranid, 2/2
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Terror from the Deep — When this creature enters, it fights up to one target creature an
//! opponent controls. If that creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (unread e82d7e1a6707, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mawloc
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                fight(this(), target()),
                exile_instead_if_dies_this_turn(target()),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(2, "Terror from the Deep")])
    .card();
