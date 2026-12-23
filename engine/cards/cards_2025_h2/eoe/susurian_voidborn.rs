// Generated from the card store by `just card header`: notes go below the end marker.
//! Susurian Voidborn {2}{B}
//! Creature — Vampire Soldier, 2/2
//!
//! Whenever this creature or another creature or artifact you control dies, target opponent loses 1
//! life and you gain 1 life.
//! Warp {B} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SusurianVoidborn
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        vellum_card::Subject::ThisOr(Filter::All(&[
            Filter::Types(Types::CREATURE.union(Types::ARTIFACT)),
            yours(),
        ])),
    ))
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        lose_life(target_player(), 1),
        gain_life(you(), 1),
    ]))])
    .casting(&[CastingOption::Warp(mana("{B}"))])
    .card();
