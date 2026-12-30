// Generated from the card store by `just card header`: notes go below the end marker.
//! Tivit, Seller of Secrets {3}{W}{U}{B}
//! Legendary Creature — Sphinx Rogue, 6/6
//!
//! Flying, ward {3}
//! Council's dilemma — Whenever Tivit enters or deals combat damage to a player, starting with you,
//! each player votes for evidence or bribery. For each evidence vote, investigate. For each bribery
//! vote, create a Treasure token.
//! While voting, you may vote an additional time. (The votes can be for different choices or for
//! the same choice.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, TREASURE, investigate};

const EVIDENCE: u8 = 0;
const BRIBERY: u8 = 1;

const PER_VOTE: &[Effect] = &[
    Effect::for_each_vote(EVIDENCE, &investigate()),
    create_tokens_arriving(you(), &TREASURE, Amount::Votes(BRIBERY), Arrival::NONE),
];
const CARRY_OUT_VOTES: Effect = sequence(PER_VOTE);
const COUNCILS_DILEMMA: Effect = Effect::vote(&["evidence", "bribery"], &CARRY_OUT_VOTES);

static VOTE_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MayVoteAgain,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TivitSellerOfSecrets
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        when_enters(&COUNCILS_DILEMMA),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&COUNCILS_DILEMMA)
            .in_paragraph_before(),
        Ability::rule_change(&VOTE_AGAIN),
    ])
    .flavor_words(&[FlavorWord::new(1, "Council's dilemma")])
    .card()
    .creating(&[&CLUE, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TIVIT: &str = Card::TivitSellerOfSecrets;
    const CLUE: &str = "Clue Token";
    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Tivit's controller splits two votes and each vote counts")
            .battlefield(P0, &[TIVIT])
            .actions(&[
                ME.attacks_with(TIVIT),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.chooses_number(0),
                ME.chooses_number(1),
                THEM.chooses_number(1),
                ME.controls(CLUE, 1),
                ME.controls(TREASURE, 2),
            ]),
        Scenario::new("Tivit's controller declines the additional vote")
            .battlefield(P0, &[TIVIT])
            .actions(&[
                ME.attacks_with(TIVIT),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.chooses_number(0),
                ME.answers(DecisionKind::Mode, Pick::Done),
                THEM.chooses_number(0),
                ME.controls(CLUE, 2),
                ME.controls(TREASURE, 0),
            ]),
    ];
}
