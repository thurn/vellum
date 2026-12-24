// Generated from the card store by `just card header`: notes go below the end marker.
//! Narset's Rebuke {4}{R}
//! Instant
//!
//! Narset's Rebuke deals 5 damage to target creature. Add {U}{R}{W}. If that creature would die
//! this turn, exile it instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarsetsRebuke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(1)),
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
            add_mana_of_kind(you(), ManaColor::White, Amount::Fixed(1)),
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
