// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornvault Forager {1}{G}
//! Creature — Squirrel Ranger, 2/2
//!
//! {T}: Add {G}.
//! {T}, Forage: Add two mana in any combination of colors. (To forage, exile three cards from your
//! graveyard or sacrifice a Food.)
//! {3}{G}, {T}: Search your library for a Squirrel card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornvaultForager
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::FORAGE]),
            &[Term::each_of(0b1_1111, 2)],
        ),
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::Subtype(Subtype::Squirrel),
            Found::RevealToHand,
        )),
    ])
    .card();
