// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Cache {1}{R}{R}
//! Enchantment
//!
//! At the beginning of each player's end step, put a charge counter on this enchantment for each
//! untapped land that player controls.
//! Remove a charge counter from this enchantment: Add {C}. Any player may activate this ability but
//! only during their turn before the end step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "For each untapped land that player controls", the player whose end step it is, counted as the
/// ability resolves.
static CHARGE: Effect = Effect::AddCounters {
    objects: this(),
    kind: CounterKind::Charge,
    count: Amount::Count(&permanents_controlled_by(
        &Players::ThatPlayer,
        Filter::All(&[Filter::Types(Types::LAND), Filter::Not(&Filter::Tapped)]),
    )),
};

pub static CARD: CardDef = Printed::ManaCache
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&CHARGE),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            ManaSet::one(ManaColor::Colorless),
        )
        .any_player()
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::End),
        }),
    ])
    .card();
