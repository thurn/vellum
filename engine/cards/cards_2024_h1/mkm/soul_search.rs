// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Search {W}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. Exile that card. If the
//! card's mana value is 1 or less, create a 1/1 white and black Spirit creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Soul Search
static SPIRIT: CardDef = Token::SpiritTokenWb11.keywords(Keywords::FLYING).card();

/// The exiled card, if its mana value is 1 or less.
static CHEAP: Objects = Objects::Matching(&Objects::Those, mana_value_at_most(1));

pub static CARD: CardDef = Printed::SoulSearch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            // With no nonland card to exile, nothing here has a mana value of 1 or less.
            if_then(exists(&CHEAP), &create_tokens(you(), &SPIRIT, 1)),
        ]))])
    .card()
    .creating(&[&SPIRIT]);
