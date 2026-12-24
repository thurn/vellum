// Generated from the card store by `just card header`: notes go below the end marker.
//! Crowd Favorites {6}{W}
//! Creature — Human Soldier, 4/4
//!
//! {3}{W}: Tap target creature.
//! {3}{W}: This creature gets +0/+5 until end of turn.
// End of the generated card header.
// Provisional (unread 64c68e1fd905, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrowdFavorites
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{W}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 5)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
