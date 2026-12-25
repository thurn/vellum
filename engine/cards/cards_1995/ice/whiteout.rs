// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiteout {1}{G}
//! Instant
//!
//! All creatures lose flying until end of turn.
//! Sacrifice a snow land: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 2c207934a648, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whiteout
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::SNOW),
        ]))]))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();
