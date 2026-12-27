// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline Medic {2}{W}
//! Creature — Human Cleric, 3/3
//!
//! Battalion — Whenever this creature and at least two other creatures attack, creatures you
//! control gain indestructible until end of turn.
//! Sacrifice this creature: Counter target spell with {X} in its mana cost unless its controller
//! pays {3}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontlineMedic
    .abilities(&[
        Ability::triggered(&Trigger::BATTALION)
            .battalion()
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::Spell, Filter::ManaCostHasX))
            .effect(&unless_its_controller_pays(
                &counter(target()),
                ManaCost::generic(3),
            )),
    ])
    .card();
