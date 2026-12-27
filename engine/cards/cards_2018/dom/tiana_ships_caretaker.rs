// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiana, Ship's Caretaker {3}{R}{W}
//! Legendary Creature — Angel Artificer, 3/3
//!
//! Flying, first strike
//! Whenever an Aura or Equipment you control is put into a graveyard from the battlefield, you may
//! return that card to its owner's hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const AURA_OR_EQUIPMENT: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Subtype(Subtype::Equipment),
        ]),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TianaShipsCaretaker
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&AURA_OR_EQUIPMENT)
            .effect(&delay_with(1, that_card_from_your_graveyard())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&may(you(), &return_to_hand(carried_object()))),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
