// Generated from the card store by `just card header`: notes go below the end marker.
//! The Raven Man {1}{B}
//! Legendary Creature — Human Wizard, 2/1
//!
//! At the beginning of each end step, if a player discarded a card this turn, create a 1/1 black
//! Bird creature token with flying and "This token can't block."
//! {3}{B}, {T}: Each opponent discards a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdTokenB
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::TheRavenMan
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CardsDiscarded, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &BIRD, 1)),
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&discard(each_opponent(), 1)),
    ])
    .card()
    .creating(&[&BIRD]);
