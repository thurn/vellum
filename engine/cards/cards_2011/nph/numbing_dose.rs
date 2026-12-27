// Generated from the card store by `just card header`: notes go below the end marker.
//! Numbing Dose {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! Enchanted permanent doesn't untap during its controller's untap step.
//! At the beginning of the upkeep of enchanted permanent's controller, that player loses 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NumbingDose
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&lose_life(that_player(), 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
