// Generated from the card store by `just card header`: notes go below the end marker.
//! Absolving Lammasu {4}{W}
//! Creature — Lammasu, 4/3
//!
//! Flying
//! When this creature enters, all suspected creatures are no longer suspected.
//! When this creature dies, you gain 3 life and suspect up to one target creature an opponent
//! controls. (A suspected creature has menace and can't block.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNSUSPECT_ALL: Effect = Effect::Keyword(&KeywordEffect::Designation(
    DesignationEffect::Unsuspect(permanents(Filter::All(&[Filter::Suspected, creature()]))),
));

pub static CARD: CardDef = Printed::AbsolvingLammasu
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&UNSUSPECT_ALL),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&sequence(&[
                gain_life(you(), 3),
                Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                    target(),
                ))),
            ])),
    ])
    .card();
