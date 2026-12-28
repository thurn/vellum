// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolverine, Claws Out {3}{G}
//! Legendary Creature — Mutant Berserker Hero, 2/5
//!
//! You may have Wolverine assign his combat damage as though he weren't blocked.
//! Whenever a Mutant you control attacks, double its power until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MUTANT_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Mutant),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WolverineClawsOut
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(
            Objects::This,
            Assigns::AsThoughUnblocked,
        )),
        // CR 701.10c: a power below 0 gets -X/-0, X being how far below.
        Ability::triggered(&MUTANT_ATTACKS).effect(&modify(
            Objects::TriggeredOn,
            &[
                Modification::plus_pt_by(&Amount::Power(Objects::TriggeredOn), &Amount::Fixed(0)),
                Modification::minus_pt_by(
                    &Amount::Difference(&Amount::Fixed(0), &Amount::Power(Objects::TriggeredOn)),
                    &Amount::Fixed(0),
                ),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
