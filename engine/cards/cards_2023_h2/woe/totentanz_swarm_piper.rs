// Generated from the card store by `just card header`: notes go below the end marker.
//! Totentanz, Swarm Piper {1}{B}{R}
//! Legendary Creature — Human Warlock Bard, 2/3
//!
//! Whenever Totentanz or another nontoken creature you control dies, create a 1/1 black Rat
//! creature token with "This token can't block."
//! {1}{B}: Target attacking Rat you control gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread e7dffb02449a, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Totentanz, Swarm Piper
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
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

pub static CARD: CardDef = Printed::TotentanzSwarmPiper
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &RAT, 1)),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Rat),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&RAT]);
