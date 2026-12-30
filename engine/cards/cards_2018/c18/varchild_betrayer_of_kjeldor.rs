// Generated from the card store by `just card header`: notes go below the end marker.
//! Varchild, Betrayer of Kjeldor {2}{R}
//! Legendary Creature — Human Knight, 3/3
//!
//! Whenever Varchild deals combat damage to a player, that player creates that many 1/1 red
//! Survivor creature tokens.
//! Survivors your opponents control can't block, and they can't attack you or planeswalkers you
//! control.
//! When Varchild leaves the battlefield, gain control of all Survivors.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SURVIVOR: CardDef = Token::SurvivorToken.card();

const THEIR_SURVIVORS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Survivor),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::VarchildBetrayerOfKjeldor
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(that_player(), &SURVIVOR, Amount::Carried, Arrival::NONE),
        ),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(THEIR_SURVIVORS),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYouOrYourPlaneswalkers(THEIR_SURVIVORS),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&modify(
            permanents(Filter::Subtype(Subtype::Survivor)),
            &[Modification::Control],
            Duration::Indefinite,
        )),
    ])
    .card()
    .creating(&[&SURVIVOR]);
