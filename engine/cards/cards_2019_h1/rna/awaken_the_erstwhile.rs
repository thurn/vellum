// Generated from the card store by `just card header`: notes go below the end marker.
//! Awaken the Erstwhile {3}{B}{B}
//! Sorcery
//!
//! Each player discards all the cards in their hand, then creates that many 2/2 black Zombie
//! creature tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Awaken the Erstwhile
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::AwakenTheErstwhile
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &sequence(&[
            discard_cards(hand_of(&Players::ThatPlayer)),
            create_tokens_arriving(that_player(), &ZOMBIE, Amount::ThatMany, Arrival::NONE),
        ]),
    ))])
    .card()
    .creating(&[&ZOMBIE]);
