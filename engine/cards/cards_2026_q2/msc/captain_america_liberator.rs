// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, Liberator {3}{W}{W}
//! Legendary Creature — Human Soldier Hero, 5/5
//!
//! When Captain America enters, you may search your library for an Equipment card with mana value 3
//! or less, put it onto the battlefield, then shuffle.
//! Whenever Captain America attacks, for each Equipment attached to him, create a 1/1 white Soldier
//! creature token.
// End of the generated card header.
// Provisional (unread d75d68e21592, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Captain America, Liberator
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::CaptainAmericaLiberator
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[Filter::Subtype(Subtype::Equipment), mana_value_at_most(3)]),
                Found::OntoBattlefield,
            ),
        )),
        whenever_attacks(&create_tokens_arriving(
            you(),
            &SOLDIER,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&Objects::This),
            ]))),
            Arrival::NONE,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card()
    .creating(&[&SOLDIER]);
