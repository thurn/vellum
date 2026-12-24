// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Souleater {5}
//! Artifact Creature — Phyrexian Insect, 3/3
//!
//! {B/P}: This creature gains infect until end of turn. ({B/P} can be paid with either {B} or 2
//! life. A creature with infect deals damage to creatures in the form of -1/-1 counters and to
//! players in the form of poison counters.)
// End of the generated card header.
// Provisional (unread 87fdfb59daea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilentSouleater
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B/P}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INFECT)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
