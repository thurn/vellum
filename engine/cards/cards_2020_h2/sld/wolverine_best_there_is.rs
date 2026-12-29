// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolverine, Best There Is {1}{R}{G}
//! Legendary Creature — Mutant Berserker Hero, 2/2
//!
//! Unrivaled Lethality — Double all damage Wolverine would deal.
//! At the beginning of each end step, if Wolverine dealt damage to another creature this turn, put
//! a +1/+1 counter on him.
//! {1}{G}: Regenerate Wolverine. (The next time he would be destroyed this turn, instead tap him,
//! remove him from combat, and heal all damage on him.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BY_THIS: DamageMatch = DamageMatch {
    source: Filter::OneOf(&Objects::This),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::WolverineBestThereIs
    .abilities(&[
        Ability::replacing(&damage_times(&BY_THIS, 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::DamagedAnotherCreatureThisTurn(this()))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this())),
    ])
    .wordings(&[Wording::of(0).says_double_all()])
    .card();
