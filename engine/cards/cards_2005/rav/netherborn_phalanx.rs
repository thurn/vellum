// Generated from the card store by `just card header`: notes go below the end marker.
//! Netherborn Phalanx {5}{B}
//! Creature — Horror, 2/4
//!
//! When this creature enters, each opponent loses 1 life for each creature they control.
//! Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NetherbornPhalanx
    .abilities(&[
        when_enters(&for_each_player(
            each_opponent(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Times(
                    1,
                    &Amount::Count(&permanents_controlled_by(
                        &Players::ThatPlayer,
                        Filter::Types(Types::CREATURE),
                    )),
                ),
            },
        )),
        Ability::transmute(mana("{1}{B}{B}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
