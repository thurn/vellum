// Generated from the card store by `just card header`: notes go below the end marker.
//! Combat Calligrapher {3}{W}
//! Creature — Bird Cleric, 3/3
//!
//! Flying
//! Inklings can't attack you or planeswalkers you control.
//! Whenever a player attacks one of your opponents, that attacking player creates a tapped 2/1
//! white and black Inkling creature token with flying that's attacking that opponent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::CombatCalligrapher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYouOrYourPlaneswalkers(permanents(Filter::Subtype(
                Subtype::Inkling,
            ))),
            when: When::Never,
        }),
        Ability::triggered(&const { Trigger::attack_group_at_opponent(Filter::Any) }).effect(
            &create_tokens_arriving(
                ATTACKING_PLAYER,
                &INKLING,
                Amount::Fixed(1),
                Arrival::attacking_that_player(),
            ),
        ),
    ])
    .card()
    .creating(&[&INKLING]);
