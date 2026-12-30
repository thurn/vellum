// Generated from the card store by `just card header`: notes go below the end marker.
//! Zndrsplt, Eye of Wisdom {4}{U}
//! Legendary Creature — Homunculus, 1/4
//!
//! Partner with Okaun, Eye of Chaos (When this creature enters, target player may put Okaun into
//! their hand from their library, then shuffle.)
//! At the beginning of combat on your turn, flip a coin until you lose a flip.
//! Whenever a player wins a coin flip, draw a card.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZndrspltEyeOfWisdom
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Okaun, Eye of Chaos")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Okaun, Eye of Chaos"),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&Effect::Choice(ChoiceEffect::FlipUntilLoss)),
        Ability::triggered(&Trigger::wins_coin_flip(Players::EachPlayer)).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A first flip that is lost draws nothing")
            .seed(2)
            .battlefield(P0, &[Card::ZndrspltEyeOfWisdom])
            .library(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Every won flip before the loss draws a card")
            .seed(1)
            .battlefield(P0, &[Card::ZndrspltEyeOfWisdom])
            .library(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
