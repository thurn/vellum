// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, Guildpact {W}{U}{B}{R}{G}
//! Legendary Creature — Dragon Avatar, 6/6
//!
//! Flying, hexproof from multicolored
//! Whenever Niv-Mizzet deals combat damage to a player, it deals X damage to any target, target
//! player draws X cards, and you gain X life, where X is the number of different color pairs among
//! permanents you control that are exactly two colors.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "The number of different color pairs among permanents you control that are exactly two
/// colors".
const COLOR_PAIRS: Amount = Amount::Distinct(Quality::ColorPair, &permanents(yours()));

pub static CARD: CardDef = Printed::NivMizzetGuildpact
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF_FROM_MULTICOLORED))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .where_x()
            .targeting(&[TargetSpec::any_target(), TargetSpec::player()])
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: COLOR_PAIRS,
                },
                Effect::Draw {
                    player: nth_target_player(1),
                    count: COLOR_PAIRS,
                },
                Effect::GainLife {
                    player: you(),
                    amount: COLOR_PAIRS,
                },
            ])),
    ])
    .card();
