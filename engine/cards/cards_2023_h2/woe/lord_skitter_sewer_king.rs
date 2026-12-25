// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord Skitter, Sewer King {2}{B}
//! Legendary Creature — Rat Noble, 3/3
//!
//! Whenever another Rat you control enters, exile up to one target card from an opponent's
//! graveyard.
//! At the beginning of combat on your turn, create a 1/1 black Rat creature token with "This token
//! can't block."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lord Skitter, Sewer King
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Rat),
        Filter::Whose(&Players::You),
    ])),
);
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::LordSkitterSewerKing
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::EachOpponent),
            ))
            .effect(&exile(target())),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&create_tokens(you(), &RAT, 1)),
    ])
    .card()
    .creating(&[&RAT]);
