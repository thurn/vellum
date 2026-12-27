// Generated from the card store by `just card header`: notes go below the end marker.
//! Not Forgotten {1}{W}
//! Sorcery
//!
//! Put target card from a graveyard on your choice of the top or bottom of its owner's library.
//! Create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Not Forgotten
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::NotForgotten
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::Any))
        .effect(&sequence(&[
            one_of(&[
                put_into_library(target(), LibraryPosition::Top),
                put_into_library(target(), LibraryPosition::Bottom),
            ]),
            create_tokens(you(), &SPIRIT, 1),
        ]))])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIRIT_TOKEN: &str = "Spirit Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Not Forgotten puts an opponent's card on top of their library and its caster gets the Spirit",
    )
    .hand(P0, &[Card::NotForgotten])
    .battlefield(P0, &[Card::Plains, Card::Plains])
    .graveyard(P1, &[Prop::Vanilla])
    .library(P1, &[Card::Island, Card::Island])
    .actions(&[
        ME.casts(Card::NotForgotten),
        Resolve,
        ME.chooses_form(0),
        ME.controls(SPIRIT_TOKEN, 1),
        THEM.controls(SPIRIT_TOKEN, 0),
        THEM.has_cards(Zone::Graveyard, 0),
        // Neither player can act, so the game runs on to their draw, which takes the top card.
        THEM.has_cards(Zone::Hand, 1),
        THEM.library_top(&[Card::Island, Card::Island]),
    ])];
}
