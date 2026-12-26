// Generated from the card store by `just card header`: notes go below the end marker.
//! Reason {U}
//! Sorcery
//!
//! Scry 3.
//!
//! Believe {4}{G}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Look at the top card of your library. You may put it onto the battlefield if it's a creature
//! card. If you don't, put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_CARD: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::CREATURE),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};
static ONE: Choose = Choose::into_hand(1);

pub static CARD: CardDef = card_with_shape(
    Card::ReasonBelieve,
    PrintedShape::Reason,
    &[
        Printed::Reason.abilities(&[Ability::spell().effect(&scry(you(), 3))]),
        Printed::Believe
            .abilities(&[Ability::spell().effect(&dig(
                you(),
                1,
                Taken::ChooseElse(&CREATURE_CARD, &ONE),
                LibraryOrder::Random,
            ))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
