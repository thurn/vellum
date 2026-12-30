// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Humiliator {3}{U}
//! Creature — Vedalken Wizard, 3/4
//!
//! Metalcraft — Whenever this creature attacks, if you control three or more artifacts, creatures
//! your opponents control lose all abilities and have base power and toughness 1/1 until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenHumiliator
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
