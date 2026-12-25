// Generated from the card store by `just card header`: notes go below the end marker.
//! Scribe of the Mindful {2}{U}
//! Creature — Human Cleric, 2/2
//!
//! {1}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread f15edcf3b402, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScribeOfTheMindful
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
