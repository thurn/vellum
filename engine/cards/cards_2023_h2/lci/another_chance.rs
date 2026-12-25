// Generated from the card store by `just card header`: notes go below the end marker.
//! Another Chance {2}{B}
//! Instant
//!
//! You may mill two cards. Then return up to two creature cards from your graveyard to your hand.
//! (To mill two cards, put the top two cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnotherChance
    .abilities(&[Ability::spell().effect(&sequence(&[
        may(you(), &mill(you(), 2)),
        Effect::ChooseCards {
            player: you(),
            among: cards_in(Zone::Graveyard, &Players::You, creature()),
            count: Amount::Fixed(2),
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Choose),
        },
        return_to_hand(those()),
    ]))])
    .card();
