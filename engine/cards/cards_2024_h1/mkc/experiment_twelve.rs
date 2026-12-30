// Generated from the card store by `just card header`: notes go below the end marker.
//! Experiment Twelve {3}{G}
//! Creature — Elf Lizard Warrior, 4/4
//!
//! Trample
//! Whenever this creature or another creature you control is turned face up, put +1/+1 counters on
//! that creature equal to its power.
//! Disguise {4}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TURNED_UP: Trigger = Trigger::of(
    TriggerEvent::TurnedFaceUp,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ExperimentTwelve
    .keywords(Keywords::TRAMPLE)
    .abilities(
        &[Ability::triggered(&TURNED_UP).effect(&Effect::AddCounters {
            objects: that_card(),
            kind: CounterKind::PlusOne,
            count: Amount::Power(Objects::TriggeredOn),
        })],
    )
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{G}")))])
    .card();
