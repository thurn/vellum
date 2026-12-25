// Generated from the card store by `just card header`: notes go below the end marker.
//! Shire Shirriff {1}{W}
//! Creature — Halfling Soldier, 2/2
//!
//! Vigilance
//! When this creature enters, you may sacrifice a token. When you do, exile target creature an
//! opponent controls until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (unread 678f8aae011b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShireShirriff
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &sacrifice_chosen(you(), Filter::Token, 1)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .card();
