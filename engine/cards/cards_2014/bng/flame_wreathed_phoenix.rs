// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame-Wreathed Phoenix {2}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Flying
//! Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, it gains haste and "When this creature dies,
//! return it to its owner's hand."
// End of the generated card header.
// Provisional (unread 232a4b85d50d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameWreathedPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::tribute(2),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .effect(&modify(
                this(),
                &[
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
        (4, Reference::It),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard()))
    ])
    .card();
