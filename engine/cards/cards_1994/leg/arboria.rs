// Generated from the card store by `just card header`: notes go below the end marker.
//! Arboria {2}{G}{G}
//! World Enchantment
//!
//! Creatures can't attack a player unless that player cast a spell or put a nontoken permanent onto
//! the battlefield during their last turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "That player [did this] during their last turn", of the player a creature would attack.
const fn did_last_turn(tally: Tally) -> Condition {
    Condition::Compare(
        Amount::Tally(Players::DefendingPlayer, tally, Span::LastOwnTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}

pub static CARD: CardDef = Printed::Arboria
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::PlayerBeAttacked,
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Any(&[
        did_last_turn(Tally::SpellsCast),
        did_last_turn(Tally::PutNontoken),
    ])))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Card::GrizzlyBears;
    const FOREST: &str = Card::Forest;

    // The scenario would stop at an attack it does not script, so reaching the end of turns 3 and 4
    // shows that neither player could attack in them.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A player who played a land in their last turn can be attacked, and not after an idle turn",
    )
    .battlefield(P0, &[Card::Arboria, BEARS])
    .battlefield(P1, &[BEARS])
    .hand(P0, &[FOREST])
    .library(P0, &[FOREST, FOREST, FOREST])
    .library(P1, &[FOREST, FOREST, FOREST])
    .actions(&[
        ME.plays(FOREST),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(BEARS),
        ME.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(3, TurnStep::End),
        ME.life(18),
        THEM.life(20),
        advance_to(4, TurnStep::End),
        ME.life(18),
    ])];
}
