// Generated from the card store by `just card header`: notes go below the end marker.
//! Abaddon the Despoiler {2}{U}{B}{R}
//! Legendary Creature — Astartes Warrior, 5/5
//!
//! Trample
//! Mark of Chaos Ascendant — During your turn, spells you cast from your hand with mana value X or
//! less have cascade, where X is the total amount of life your opponents have lost this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells you cast from your hand with mana value X or less have cascade, where X is the total
/// amount of life your opponents have lost this turn."
static MARK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantCastAbility {
        spells: Filter::All(&[
            Filter::InZone(Zone::Hand),
            Filter::stat(
                Stat::ManaValue,
                Comparison::AtMost,
                StatValue::Amount(&Amount::Tally(
                    Players::EachOpponent,
                    Tally::LifeLost,
                    Span::ThisTurn,
                )),
            ),
        ]),
        grant: GrantIx::new(0),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::AbaddonTheDespoiler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&MARK)
        .only_if(&Condition::TurnOf(Players::You))
        .where_x()])
    .grants(&[Ability::cascade()])
    .flavor_words(&[FlavorWord::new(0, "Mark of Chaos Ascendant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
