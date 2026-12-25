// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Plant Worker {5}
//! Artifact Creature — Assembly-Worker, 4/4
//!
//! {3}: This creature gets +2/+2 until end of turn. If you control creatures named Mine Worker and
//! Tower Worker, put two +1/+1 counters on this creature instead. Activate only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerPlantWorker
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .once_each_turn()
        .effect(&if_else(
            Condition::All(&[
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Mine Worker"),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Tower Worker"),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ]),
            &add_counters(this(), CounterKind::PlusOne, 2),
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
