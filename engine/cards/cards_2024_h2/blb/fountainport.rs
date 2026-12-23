// Generated from the card store by `just card header`: notes go below the end marker.
//! Fountainport
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice a token: Draw a card.
//! {3}, {T}, Pay 1 life: Create a 1/1 blue Fish creature token.
//! {4}, {T}: Create a Treasure token.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FISH, TREASURE};

pub static CARD: CardDef = Printed::Fountainport
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::sacrifice(Filter::Token)],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::Life(1)]))
            .effect(&create_tokens(you(), &FISH, 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[&FISH, &TREASURE]);
