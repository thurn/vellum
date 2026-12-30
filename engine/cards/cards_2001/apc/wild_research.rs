// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Research {2}{R}
//! Enchantment
//!
//! {1}{W}: Search your library for an enchantment card and reveal that card. Put it into your hand,
//! then discard a card at random. Then shuffle.
//! {1}{U}: Search your library for an instant card and reveal that card. Put it into your hand,
//! then discard a card at random. Then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn research(types: Types) -> [Effect; 5] {
    [
        search(you(), Filter::Types(types), Found::KeepWithoutShuffle),
        reveal(those()),
        return_to_hand(those()),
        discard_at_random(you(), Amount::Fixed(1)),
        shuffle(you()),
    ]
}

static ENCHANTMENT: [Effect; 5] = research(Types::ENCHANTMENT);
static INSTANT: [Effect; 5] = research(Types::INSTANT);

pub static CARD: CardDef = Printed::WildResearch
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&sequence(&ENCHANTMENT)),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&sequence(&INSTANT)),
    ])
    .card();
