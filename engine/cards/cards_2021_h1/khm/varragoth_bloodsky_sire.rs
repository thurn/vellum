// Generated from the card store by `just card header`: notes go below the end marker.
//! Varragoth, Bloodsky Sire {2}{B}
//! Legendary Creature — Demon Rogue, 2/3
//!
//! Deathtouch
//! Boast — {1}{B}: Target player searches their library for a card, then shuffles and puts that
//! card on top. (Activate only if this creature attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread 83c12393063f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VarragothBloodskySire
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}")))
        .boast()
        .target(&TargetSpec::player())
        .effect(&search(
            target_player(),
            Filter::Any,
            Found::OnTopAfterShuffle,
        ))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
