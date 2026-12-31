// Generated from the card store by `just card header`: notes go below the end marker.
//! Apathy {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
//! At the beginning of the upkeep of enchanted creature's controller, that player may discard a
//! card at random. If the player does, untap that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Apathy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&sequence(&[
            may(
                that_player(),
                &discard_at_random(that_player(), Amount::Fixed(1)),
            ),
            if_then(Condition::Did, &Effect::Untap(Objects::AttachedTo)),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
