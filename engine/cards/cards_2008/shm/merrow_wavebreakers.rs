// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Wavebreakers {4}{U}
//! Creature — Merfolk Soldier, 3/3
//!
//! {1}{U}, {Q}: This creature gains flying until end of turn. ({Q} is the untap symbol.)
// End of the generated card header.
// Provisional (unread 3cf3257daf84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowWavebreakers
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::UNTAP])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
