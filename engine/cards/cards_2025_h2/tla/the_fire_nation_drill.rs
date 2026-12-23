// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fire Nation Drill {2}{B}{B}
//! Legendary Artifact — Vehicle, 6/3
//!
//! Trample
//! When The Fire Nation Drill enters, you may tap it. When you do, destroy target creature with
//! power 4 or less.
//! {1}: Permanents your opponents control lose hexproof and indestructible until end of turn.
//! Crew 2
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFireNationDrill
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &Effect::Tap(this())),
            reflexive(Condition::Did, 3),
        ])),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            permanents(Filter::Whose(&Players::EachOpponent)),
            &[Modification::LoseKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::crew(2),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                power_at_most(4),
            ])))
            .effect(&destroy(target())),
    ])
    .card();
