// Generated from the card store by `just card header`: notes go below the end marker.
//! Prize Wall {1}{U}
//! Creature — Wall, 0/4
//!
//! Defender
//! {U}, {T}: You get {TK}.
//! {4}{U}, {T}: You may put a sticker on a nonland permanent you own. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PrizeWall
        .keywords(Keywords::DEFENDER)
        .abilities(&[
            Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
                .effect(&add_player_counters(you(), CounterKind::Ticket, 1)),
            Ability::activated(Cost::of(mana("{4}{U}"), &[CostPart::TAP]))
                .effect(&may_put_sticker(nonland_permanent_you_own()))
                .as_a_sorcery(),
        ])
        .card();
