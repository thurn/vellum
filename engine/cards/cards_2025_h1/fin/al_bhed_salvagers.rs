// Generated from the card store by `just card header`: notes go below the end marker.
//! Al Bhed Salvagers {2}{B}
//! Creature — Human Artificer Warrior, 2/3
//!
//! Whenever this creature or another creature or artifact you control dies, target opponent loses 1
//! life and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlBhedSalvagers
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
    .card();
