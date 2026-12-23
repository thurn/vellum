// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Plots {1}{G}
//! Enchantment
//!
//! {1}{G}, Exile a creature card from your graveyard: Create a 1/1 green Saproling creature token.
//! Sacrifice two Saprolings: You gain 2 life and draw a card.
// End of the generated card header.
// Phase draft ebe2d6f6ba03: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Fungal Plots
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::FungalPlots
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&create_tokens(you(), &SAPROLING, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Saproling),
            2,
        )]))
        .effect(&sequence(&[gain_life(you(), 2), draw(you(), 1)])),
    ])
    .card()
    .creating(&[&SAPROLING]);
