// Generated from the card store by `just card header`: notes go below the end marker.
//! Weed Strangle {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. Clash with an opponent. If you win, you gain life equal to that
//! creature's toughness. (Each clashing player reveals the top card of their library, then puts
//! that card on their choice of the top or bottom. A player wins if their card had a greater mana
//! value.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeedStrangle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            clash_with_an_opponent(),
            if_then(
                if_you_win_the_clash(),
                &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Toughness(target()),
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
