// Generated from the card store by `just card header`: notes go below the end marker.
//! Kutzil, Malamet Exemplar {1}{G}{W}
//! Legendary Creature — Cat Warrior, 3/3
//!
//! Your opponents can't cast spells during your turn.
//! Whenever one or more creatures you control each with power greater than its base power deals
//! combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OPPONENTS_CANT_CAST: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

pub static CARD: CardDef = Printed::KutzilMalametExemplar
    .abilities(&[
        Ability::rule_change(&OPPONENTS_CANT_CAST).only_if(&Condition::TurnOf(Players::You)),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[creature(), yours(), power_above_base()]),
            Players::EachPlayer,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
