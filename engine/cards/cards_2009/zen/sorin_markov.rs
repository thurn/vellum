// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin Markov {3}{B}{B}{B}
//! Legendary Planeswalker — Sorin, loyalty 4
//!
//! +2: Sorin Markov deals 2 damage to any target and you gain 2 life.
//! −3: Target opponent's life total becomes 10.
//! −7: You control target player during that player's next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorinMarkov
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(2),
                gain_life(you(), 2),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::opponent())
            .effect(&set_life(target_player(), Amount::Fixed(10))),
        Ability::activated(Cost::loyalty(-7))
            .target(&TargetSpec::player())
            .effect(&control_player(target_player())),
    ])
    .wordings(&[Wording::of(0)
        .refers(&[(0, Reference::Name)])
        .joined(&[Join::And])])
    .card();
