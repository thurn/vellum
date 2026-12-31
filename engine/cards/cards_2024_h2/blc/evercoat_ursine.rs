// Generated from the card store by `just card header`: notes go below the end marker.
//! Evercoat Ursine {4}{G}
//! Creature — Elemental Bear, 6/5
//!
//! Trample
//! Hideaway 3, hideaway 3 (When this creature enters, look at the top three cards of your library,
//! exile one face down, then put the rest on the bottom in a random order. Then do it again.)
//! Whenever this creature deals combat damage to a player, if there are cards exiled with it, you
//! may play one of them without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvercoatUrsine
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::hideaway(3),
        Ability::hideaway(3),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&exists(&Objects::ExiledWithThis))
            .effect(&may_play_one_free(you(), Objects::ExiledWithThis)),
    ])
    .card();
