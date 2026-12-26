// Generated from the card store by `just card header`: notes go below the end marker.
//! Quakebringer {3}{R}{R}
//! Creature — Giant Berserker, 5/4
//!
//! Your opponents can't gain life.
//! At the beginning of your upkeep, Quakebringer deals 2 damage to each opponent. This ability
//! triggers only if Quakebringer is on the battlefield or if Quakebringer is in your graveyard and
//! you control a Giant.
//! Foretell {2}{R}{R}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Only if Quakebringer is on the battlefield or if Quakebringer is in your graveyard and you
/// control a Giant": not (off the battlefield and without a Giant).
const HERE_OR_WITH_A_GIANT: Condition = Condition::Not(&Condition::All(&[
    Condition::Not(&Condition::Is(this(), Filter::InZone(Zone::Battlefield))),
    Condition::Not(&exists(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Giant),
        Filter::Whose(&Players::You),
    ])))),
]));

pub static CARD: CardDef = Printed::Quakebringer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::GRAVEYARD))
            .triggers_while(&HERE_OR_WITH_A_GIANT)
            .effect(&Effect::DealDamage {
                to: Recipients::Players(Players::EachOpponent),
                amount: Amount::Fixed(2),
            }),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{2}{R}{R}"))])
    .card();
