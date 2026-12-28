// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Torrent {4}{R}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Volcanic Torrent deals X damage to each creature and planeswalker your opponents control, where
//! X is the number of spells you've cast this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicTorrent
    .abilities(&[
        Ability::cascade(),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            amount: Amount::SpellsCast(Players::You),
        }),
    ])
    .card();
