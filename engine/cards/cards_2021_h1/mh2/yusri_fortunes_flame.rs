// Generated from the card store by `just card header`: notes go below the end marker.
//! Yusri, Fortune's Flame {1}{U}{R}
//! Legendary Creature — Efreet, 2/3
//!
//! Flying
//! Whenever Yusri attacks, choose a number between 1 and 5. Flip that many coins. For each flip you
//! win, draw a card. For each flip you lose, Yusri deals 2 damage to you. If you won five flips
//! this way, you may cast spells from your hand this turn without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may cast spells from your hand without paying their mana costs."
static FREE_SPELLS: RuleChange =
    RuleChange::cast_without_paying(Players::You, Filter::Any, Some(Zone::Hand));

pub static CARD: CardDef = Printed::YusriFortunesFlame
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&Effect::flip_coins(&CoinFlips {
        min: 1,
        max: 5,
        faces_only: false,
        per_win: &Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
        per_lose: &Effect::DealDamage {
            to: Recipients::Players(you()),
            amount: Amount::Times(2, &Amount::ThatMany),
        },
        if_all_won: Some((5, &change_rule(&FREE_SPELLS, Duration::EndOfTurn))),
    }))])
    .card();
