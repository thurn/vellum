// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Festival {1}{R}
//! Enchantment
//!
//! {2}: This enchantment deals 1 damage to any target. Flip a coin. If you lose the flip, choose
//! one of your opponents. That player gains control of this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFestival
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            flip_coin(you()),
            if_then(
                if_you_lose_the_flip(),
                &sequence(&[
                    choose_value(you(), ChosenKind::Opponent),
                    modify(
                        this(),
                        &[Modification::ControlBy(&Players::Chosen)],
                        Duration::Indefinite,
                    ),
                ]),
            ),
        ]))])
    .card();
