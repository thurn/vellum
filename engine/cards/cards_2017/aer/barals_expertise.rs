// Generated from the card store by `just card header`: notes go below the end marker.
//! Baral's Expertise {3}{U}{U}
//! Sorcery
//!
//! Return up to three target artifacts and/or creatures to their owners' hands.
//! You may cast a spell with mana value 4 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (unread 88b44eb7171c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaralsExpertise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            may_cast_free(you(), cards_in(Zone::Hand, &you(), mana_value_at_most(4))),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
