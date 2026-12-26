// Generated from the card store by `just card header`: notes go below the end marker.
//! Let the Galaxy Burn {X}{5}{R}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Let the Galaxy Burn deals X plus 2 damage to each creature that didn't enter this turn.
// End of the generated card header.
// Provisional (unread 320dd68249b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LetTheGalaxyBurn
    .abilities(&[
        Ability::cascade(),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::EnteredThisTurn),
            ]))),
            amount: Amount::Plus(2, &Amount::X),
        }),
    ])
    .card();
