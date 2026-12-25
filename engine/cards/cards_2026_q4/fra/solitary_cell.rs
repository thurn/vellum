// Generated from the card store by `just card header`: notes go below the end marker.
//! Solitary Cell {R}{W}
//! Artifact
//!
//! When this artifact enters, exile target nonland permanent an opponent controls with mana value 3
//! or less until this artifact leaves the battlefield.
//! {1}, {T}, Discard a legendary card: Draw a card.
// End of the generated card header.
// Provisional (unread 916a57e8cf17, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolitaryCell
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::discard(Filter::Supertypes(Supertypes::LEGENDARY)),
            ],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
