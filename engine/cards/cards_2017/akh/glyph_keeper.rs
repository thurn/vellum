// Generated from the card store by `just card header`: notes go below the end marker.
//! Glyph Keeper {3}{U}{U}
//! Creature — Sphinx, 5/3
//!
//! Flying
//! Whenever this creature becomes the target of a spell or ability for the first time each turn,
//! counter that spell or ability.
//! Embalm {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: Create a token that's a copy
//! of it, except it's a white Zombie Sphinx with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (unread fca28cea1091, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlyphKeeper
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)
            .first_time_each_turn()
            .effect(&counter(that_card())),
        Ability::embalm(mana("{5}{U}{U}"), 0),
    ])
    .excepts(&[EMBALMED])
    .card();
