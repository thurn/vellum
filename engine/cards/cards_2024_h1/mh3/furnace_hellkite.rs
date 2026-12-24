// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Hellkite {5}{R}{R}
//! Artifact Creature — Dragon, 5/5
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread fdfa67126baa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
