// Generated from the card store by `just card header`: notes go below the end marker.
//! Gev, Scaled Scorch {B}{R}
//! Legendary Creature — Lizard Mercenary, 3/2
//!
//! Ward—Pay 2 life.
//! Other creatures you control enter with an additional +1/+1 counter on them for each opponent who
//! lost life this turn.
//! Whenever you cast a Lizard spell, Gev deals 1 damage to target opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHER_CREATURES: Filter = Filter::All(&[creature(), yours()]);

static FOR_EACH_WHO_LOST: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &Condition::LostLifeThisTurn(Players::You),
);

pub static CARD: CardDef = Printed::GevScaledScorch
    .abilities(&[
        Ability::ward(Cost::part(&CostPart::Life(2))),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &OTHER_CREATURES,
            CounterKind::PlusOne,
            &FOR_EACH_WHO_LOST,
        )),
        Ability::triggered(
            &const { Trigger::casts(Players::You, Filter::Subtype(Subtype::Lizard)) },
        )
        .target(&TargetSpec::opponent())
        .effect(&deal_damage_to(target_player(), 1)),
    ])
    .card();
