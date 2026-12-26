// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien's Arkbow {1}{G}
//! Legendary Artifact
//!
//! {X}, {T}, Discard a card: Look at the top X cards of your library. You may put a creature card
//! with mana value X or less from among them onto the battlefield. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViviensArkbow
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&dig_looking(
        you(),
        Amount::X,
        Taken::Choose(&Choose {
            count: 1,
            up_to: true,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
            to: PutTo::Battlefield { tapped: false },
            different: None,
        }),
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
