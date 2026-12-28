// Generated from the card store by `just card header`: notes go below the end marker.
//! Yomiji, Who Bars the Way {5}{W}{W}
//! Legendary Creature — Spirit, 4/4
//!
//! Whenever a legendary permanent other than Yomiji is put into a graveyard from the battlefield,
//! return that card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YomijiWhoBarsTheWay
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::Another(Filter::Supertypes(Supertypes::LEGENDARY)),
            )
        },
    )
    .effect(&return_to_hand(that_card()))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
