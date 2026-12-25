// Generated from the card store by `just card header`: notes go below the end marker.
//! Poison Dart Frog {1}{G}
//! Creature — Frog, 1/1
//!
//! Reach
//! {T}: Add one mana of any color.
//! {2}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread 8f542425407d, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonDartFrog
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
