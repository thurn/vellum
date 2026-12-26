// Generated from the card store by `just card header`: notes go below the end marker.
//! Chromium, the Mutable {4}{W}{U}{B}
//! Legendary Creature — Elder Dragon, 7/7
//!
//! Flash
//! This spell can't be countered.
//! Flying
//! Discard a card: Until end of turn, Chromium becomes a Human with base power and toughness 1/1,
//! loses all abilities, and gains hexproof. It can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromiumTheMutable
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Human),
                    Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                    Modification::LoseAllAbilities,
                    Modification::AddKeywords(Keywords::HEXPROOF),
                ],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
