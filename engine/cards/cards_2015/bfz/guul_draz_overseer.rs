// Generated from the card store by `just card header`: notes go below the end marker.
//! Guul Draz Overseer {4}{B}{B}
//! Creature — Vampire, 3/4
//!
//! Flying
//! Landfall — Whenever a land you control enters, other creatures you control get +1/+0 until end
//! of turn. If that land is a Swamp, those creatures get +2/+0 until end of turn instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

const OTHER_CREATURES: Objects = Objects::Other(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::GuulDrazOverseer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .effect(&if_else(
            Condition::Is(that_card(), Filter::Subtype(Subtype::Swamp)),
            &modify(
                OTHER_CREATURES,
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            &modify(
                OTHER_CREATURES,
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
