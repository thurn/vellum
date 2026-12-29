// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 11: Voter's Dilemma {2}{W}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — For each opponent, you create a 1/1 white Human Soldier creature token.
//! II, III — Each player secretly votes for up to one creature, then those votes are revealed. If
//! no creature got votes, each player draws a card. Otherwise, destroy each creature with the most
//! votes or tied for most votes.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vault 11: Voter's Dilemma
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::Vault11VotersDilemma
    .abilities(&[
        Ability::chapter(1).effect(&for_each_player(
            each_opponent(),
            &create_tokens(you(), &HUMAN_SOLDIER, 1),
        )),
        Ability::chapters::<2, 3>().effect(&sequence(&[
            Effect::secret_creature_vote(),
            if_else(
                Condition::Not(&Condition::Did),
                &draw(each_player(), 1),
                &destroy(those()),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&HUMAN_SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VAULT: &str = Card::Vault11VotersDilemma;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chapter one creates a 1/1 Human Soldier token for each opponent")
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Swamp, Card::Swamp])
            .hand(P0, &[VAULT])
            .actions(&[
                ME.casts(VAULT),
                Resolve,
                Resolve,
                ME.controls(Token::HumanSoldierToken.name, 1),
            ]),
        Scenario::new("Chapter two destroys the creature with the most secret votes")
            .permanents(P0, &[Permanent::new(VAULT).counters(CounterKind::Lore, 1)])
            .battlefield(P0, &[Card::GrizzlyBears])
            .battlefield(P1, &[Card::HillGiant])
            .at(3, P0, TurnStep::Draw)
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.picks_up_to(Card::HillGiant),
                THEM.picks_up_to(Card::HillGiant),
                ME.controls(Card::GrizzlyBears, 1),
                THEM.has(Zone::Graveyard, Card::HillGiant, 1),
            ]),
        Scenario::new("Chapter two destroys both creatures tied for most secret votes")
            .permanents(P0, &[Permanent::new(VAULT).counters(CounterKind::Lore, 1)])
            .battlefield(P0, &[Card::GrizzlyBears])
            .battlefield(P1, &[Card::HillGiant])
            .at(3, P0, TurnStep::Draw)
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.picks_up_to(Card::HillGiant),
                THEM.picks_up_to(Card::GrizzlyBears),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                THEM.has(Zone::Graveyard, Card::HillGiant, 1),
            ]),
        Scenario::new("Chapter two has each player draw when everyone abstains")
            .permanents(P0, &[Permanent::new(VAULT).counters(CounterKind::Lore, 1)])
            .battlefield(P0, &[Card::GrizzlyBears])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Swamp; 3])
            .at(3, P0, TurnStep::Draw)
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.done_picking(),
                THEM.done_picking(),
                ME.controls(Card::GrizzlyBears, 1),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 1),
            ]),
    ];
}
