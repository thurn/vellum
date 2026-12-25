// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallia, Tragic Host {1}{B}
//! Legendary Creature — Zombie Satyr, 2/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {4}{B}, Exile another creature card from your graveyard: Return this card from your graveyard to
//! the battlefield tapped with a +1/+1 counter on her.
// End of the generated card header.
// Provisional (unread 0c113311a4f2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::GalliaTragicHost
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}{B}"),
        &[CostPart::exile_other(
            1,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .in_graveyard()
    .effect(&put_onto_battlefield(&PutOnto {
        objects: this(),
        under: None,
        tapped: true,
        linked: false,
        attacking: None,
        counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }))])
    .card();
