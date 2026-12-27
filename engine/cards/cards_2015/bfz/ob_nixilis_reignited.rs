// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis Reignited {3}{B}{B}
//! Legendary Planeswalker — Nixilis, loyalty 5
//!
//! +1: You draw a card and you lose 1 life.
//! −3: Destroy target creature.
//! −8: Target opponent gets an emblem with "Whenever a player draws a card, you lose 2 life."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "Ob Nixilis Reignited Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&const { Trigger::draws(each_player()) }).effect(&lose_life(you(), 2))
    ])],
);

pub static CARD: CardDef = Printed::ObNixilisReignited
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-8))
            .target(&TargetSpec::opponent())
            .effect(&get_emblem(target_player(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&EMBLEM]);
