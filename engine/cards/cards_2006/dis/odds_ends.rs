// Generated from the card store by `just card header`: notes go below the end marker.
//! Odds {U}{R}
//! Instant
//!
//! Flip a coin. If it comes up heads, counter target instant or sorcery spell. If it comes up
//! tails, copy that spell and you may choose new targets for the copy.
//!
//! Ends {3}{R}{W}
//! Instant
//!
//! Target player sacrifices two attacking creatures of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ODDS: CoinFlips = CoinFlips {
    per_lose: &copy_spell(target()),
    ..CoinFlips::count_heads(1, &counter(target()))
};

pub static CARD: CardDef = card_with_shape(
    Card::OddsEnds,
    PrintedShape::Odds,
    &[
        Printed::Odds.abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
            .effect(&Effect::flip_coins(&ODDS))]),
        Printed::Ends.abilities(&[Ability::spell().target(&TargetSpec::player()).effect(
            &sacrifice_chosen(
                target_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                2,
            ),
        )]),
    ],
);
