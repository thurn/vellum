// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Transmuter {3}{U}
//! Artifact Creature — Human Artificer, 1/2
//!
//! {U}, {T}, Return an artifact you control to its owner's hand: You may put an artifact card from
//! your hand onto the battlefield.
// End of the generated card header.
// Provisional (unread cad89c8d90ba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterTransmuter
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[
            CostPart::TAP,
            CostPart::return_to_hand(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
        ],
    ))
    .effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Types(Types::ARTIFACT)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
    ]))])
    .card();
