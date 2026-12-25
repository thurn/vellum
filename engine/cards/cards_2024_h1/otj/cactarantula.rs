// Generated from the card store by `just card header`: notes go below the end marker.
//! Cactarantula {4}{G}{G}
//! Creature — Plant Spider, 6/5
//!
//! This spell costs {1} less to cast if you control a Desert.
//! Reach
//! Whenever this creature becomes the target of a spell or ability an opponent controls, you may
//! draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cactarantula
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Desert),
            yours(),
        ])))),
        Ability::triggered(
            &Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::EachOpponent),
        )
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
