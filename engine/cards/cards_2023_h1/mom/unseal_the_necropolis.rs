// Generated from the card store by `just card header`: notes go below the end marker.
//! Unseal the Necropolis {2}{B}
//! Instant
//!
//! Each player mills three cards. Then you return up to two creature cards from your graveyard to
//! your hand. (To mill three cards, a player puts the top three cards of their library into their
//! graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::UnsealTheNecropolis
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(each_player(), 3),
        sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                count: Amount::Fixed(2),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
            },
            return_to_hand(those()),
        ]),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
