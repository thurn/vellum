// Generated from the card store by `just card header`: notes go below the end marker.
//! Quina, Qu Gourmet {2}{G}
//! Legendary Creature — Qu, 2/3
//!
//! If one or more tokens would be created under your control, those tokens plus a 1/1 green Frog
//! creature token are created instead.
//! {2}, Sacrifice a Frog: Put a +1/+1 counter on Quina.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Quina, Qu Gourmet
static FROG: CardDef = Token::FrogToken.card();

pub static CARD: CardDef = Printed::QuinaQuGourmet
    .abilities(&[
        Ability::replacing(&Replacement::plus_token(Players::You, &FROG)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Frog))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&FROG]);
