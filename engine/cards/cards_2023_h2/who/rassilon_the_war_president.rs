// Generated from the card store by `just card header`: notes go below the end marker.
//! Rassilon, the War President {3}{U}{B}
//! Legendary Creature — Time Lord Noble, 3/4
//!
//! At the beginning of your upkeep, you lose 2 life and exile the top card of your library. You may
//! play that card for as long as it remains exiled.
//! Each noncreature spell you cast from exile has conspire. (As you cast that spell, you may tap
//! two untapped creatures you control that share a color with it. When you do, copy it and you may
//! choose new targets for the copy.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RassilonTheWarPresident
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(you(), 2),
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::rule_change(&RuleChange::spells_cast_from_have_conspire(
            noncreature(),
            ZoneSet::EXILE,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
