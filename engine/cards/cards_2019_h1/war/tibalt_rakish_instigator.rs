// Generated from the card store by `just card header`: notes go below the end marker.
//! Tibalt, Rakish Instigator {2}{R}
//! Legendary Planeswalker — Tibalt, loyalty 5
//!
//! Your opponents can't gain life.
//! −2: Create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any
//! target."
// End of the generated card header.
// Provisional (unread 12910a8e7a27, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tibalt, Rakish Instigator
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::TibaltRakishInstigator
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &DEVIL, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&DEVIL]);
