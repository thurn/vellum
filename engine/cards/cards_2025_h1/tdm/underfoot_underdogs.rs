// Generated from the card store by `just card header`: notes go below the end marker.
//! Underfoot Underdogs {2}{R}
//! Creature — Goblin Warrior, 1/2
//!
//! When this creature enters, create a 1/1 red Goblin creature token.
//! {1}, {T}: Target creature you control with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Phase draft a94017f925ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Underfoot Underdogs
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::UnderfootUnderdogs
    .abilities(&[
        when_enters(&create_tokens(you(), &GOBLIN, 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&GOBLIN]);
