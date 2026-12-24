// Generated from the card store by `just card header`: notes go below the end marker.
//! Izoni, Thousand-Eyed {2}{B}{B}{G}{G}
//! Legendary Creature — Elf Shaman, 2/3
//!
//! Undergrowth — When Izoni enters, create a 1/1 black and green Insect creature token for each
//! creature card in your graveyard.
//! {B}{G}, Sacrifice another creature: You gain 1 life and draw a card.
// End of the generated card header.
// Phase draft cfb969624ee9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Izoni, Thousand-Eyed
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::IzoniThousandEyed
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .undergrowth()
            .effect(&create_tokens_arriving(
                you(),
                &INSECT,
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Arrival::NONE,
            )),
        Ability::activated(Cost::of(
            mana("{B}{G}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)])),
    ])
    .card()
    .creating(&[&INSECT]);
