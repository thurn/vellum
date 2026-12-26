// Generated from the card store by `just card header`: notes go below the end marker.
//! Svella, Ice Shaper {1}{R}{G}
//! Legendary Snow Creature — Troll Warrior, 2/4
//!
//! {3}, {T}: Create a colorless snow artifact token named Icy Manalith with "{T}: Add one mana of
//! any color."
//! {6}{R}{G}, {T}: Look at the top four cards of your library. You may cast a spell from among them
//! without paying its mana cost. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Svella, Ice Shaper
static ICY_MANALITH: CardDef = Token::IcyManalith
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

/// The text sets no limit on the spell's mana value, and no card's mana value reaches this.
const ANY_SPELL: Amount = Amount::Fixed(u8::MAX);

pub static CARD: CardDef = Printed::SvellaIceShaper
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ICY_MANALITH,
            1,
        )),
        Ability::activated(Cost::of(mana("{6}{R}{G}"), &[CostPart::TAP])).effect(
            &dig_may_cast_free_below(
                you(),
                Amount::Fixed(4),
                &ANY_SPELL,
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ),
    ])
    .card()
    .creating(&[&ICY_MANALITH]);
