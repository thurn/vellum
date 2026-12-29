// Generated from the card store by `just card header`: notes go below the end marker.
//! Champions of Minas Tirith {5}{W}
//! Creature — Human Soldier, 4/6
//!
//! When this creature enters, you become the monarch.
//! At the beginning of combat on each opponent's turn, if you're the monarch, that opponent may pay
//! {X}, where X is the number of cards in their hand. If they don't, they can't attack you this
//! combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PlayerDesignation;

static CANT_ATTACK_YOU: RuleChange = RuleChange {
    players: Players::ThatPlayer,
    what: Governed::AttackYou(permanents(creature())),
    when: When::Never,
};

pub static CARD: CardDef = Printed::ChampionsOfMinasTirith
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachOpponent,
        ))
        .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
        .effect(&sequence(&[
            may_pay_cost(
                that_player(),
                Cost::part(&CostPart::GenericFor(&Amount::Count(&hand_of(
                    &Players::ThatPlayer,
                )))),
            ),
            if_then(
                Condition::Not(&Condition::Did),
                &change_rule(&CANT_ATTACK_YOU, Duration::EndOfCombat),
            ),
        ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
