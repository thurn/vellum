// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Predicaments {3}{U}{U}
//! Creature — Sphinx, 4/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, choose a card in your hand. That player
//! guesses whether the card's mana value is greater than 4. If the player guessed wrong, you may
//! cast the card without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfPredicaments
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            guess_chosen_mana_value(that_player(), 4),
            if_then(Condition::Did, &may_cast_free(you(), those())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Master of Predicaments casts the chosen card free on a wrong guess")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[Card::MasterOfPredicaments])
            .hand(P0, &[Card::SerraAngel, Card::Island])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.attacks_with(Card::MasterOfPredicaments),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.picks(Card::SerraAngel),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.chooses(DecisionKind::CastOffer, Card::SerraAngel),
                Resolve,
                ME.controls(Card::SerraAngel, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                THEM.life(16),
            ]),
        Scenario::new("Master of Predicaments does not cast on a right guess")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[Card::MasterOfPredicaments])
            .hand(P0, &[Card::SerraAngel, Card::Island])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.attacks_with(Card::MasterOfPredicaments),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.picks(Card::SerraAngel),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.controls(Card::SerraAngel, 0),
                ME.has(Zone::Hand, Card::SerraAngel, 1),
                THEM.life(16),
            ]),
    ];
}
