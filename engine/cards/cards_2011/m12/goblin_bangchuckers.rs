// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Bangchuckers {2}{R}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! {T}: Flip a coin. If you win the flip, this creature deals 2 damage to any target. If you lose
//! the flip, this creature deals 2 damage to itself.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBangchuckers
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            flip_coin(you()),
            if_else(
                if_you_win_the_flip(),
                &deal_damage_to_any_target(2),
                &Effect::DealDamage {
                    to: Recipients::Permanents(this()),
                    amount: Amount::Fixed(2),
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
