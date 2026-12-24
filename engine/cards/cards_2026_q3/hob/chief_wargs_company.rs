// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief Warg's Company {1}{B}{G}
//! Creature — Wolf, 5/3
//!
//! Trample
//! This creature can't attack unless you control two or more other Wolves.
//! At the beginning of your upkeep, create a 2/2 green Wolf creature token.
// End of the generated card header.
// Provisional (unread b93a30e4f697, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chief Warg's Company
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef =
    Printed::ChiefWargsCompany
        .keywords(Keywords::TRAMPLE)
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Attack {
                    attackers: Objects::This,
                    unless_defender_controls: None,
                },
                when: When::Never,
            })
            .only_if(&Condition::Not(&Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Wolf),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ])))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(you(), &WOLF, 1)),
        ])
        .card()
        .creating(&[&WOLF]);
