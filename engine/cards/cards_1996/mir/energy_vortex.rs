// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Vortex {3}{U}{U}
//! Enchantment
//!
//! As this enchantment enters, choose an opponent.
//! At the beginning of your upkeep, remove all vortex counters from this enchantment.
//! At the beginning of the chosen player's upkeep, this enchantment deals 3 damage to that player
//! unless they pay {1} for each vortex counter on this enchantment.
//! {X}: Put X vortex counters on this enchantment. Activate only during your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnergyVortex
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::Counters(CounterEffect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::Vortex),
                count: Amount::Counters(this(), CounterKind::Vortex),
                up_to: false,
            }),
        ),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Chosen)).effect(&unless(
            &deal_damage_to(Players::Chosen, 3),
            Players::Chosen,
            Cost::part(&CostPart::GenericFor(&Amount::Counters(
                Objects::This,
                CounterKind::Vortex,
            ))),
        )),
        Ability::activated(Cost::mana(mana("{X}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Vortex,
                count: Amount::X,
            }),
    ])
    .card();
