//! The text of a companion ability: "Companion — Each permanent card in your starting deck has
//! mana value 2 or less."

use super::{Ctx, Kind, sentence, with_article};
use crate::ability::{Ability, DeckCondition, DeckRule};
use crate::characteristics::Types;
use crate::filter::{Filter, StatValue};
use crate::render::words::number;

impl Ctx {
    /// The paragraph of a companion ability, or none for any other.
    pub(super) fn companion(&mut self, ability: &Ability) -> Option<String> {
        let condition = if let Some(condition) = ability.companion_condition() {
            self.deck_condition(condition)
        } else {
            self.deck_rule(ability.companion_deck_rule()?)
        };
        Some(format!("Companion — {}", sentence(&condition)))
    }

    /// A companion's condition on the deck as a whole: "each nonland card in your starting deck
    /// has a different name".
    fn deck_rule(&mut self, rule: &DeckRule) -> String {
        let kind = Kind::Card(None);
        match *rule {
            DeckRule::ExtraCards(more) => format!(
                "your starting deck contains at least {} cards more than the minimum deck size",
                number(more)
            ),
            DeckRule::UniqueNames(filter) => format!(
                "each {} in your starting deck has a different name",
                self.noun(filter, kind).singular(kind)
            ),
            DeckRule::SharedCardType(filter) => format!(
                "each {} in your starting deck shares a card type",
                self.noun(filter, kind).singular(kind)
            ),
            DeckRule::NoDuplicateManaSymbols => "no card in your starting deck has more than one \
                                                 of the same mana symbol in its mana cost"
                .to_owned(),
        }
    }

    /// A companion's condition: "each permanent card in your starting deck has mana value 2
    /// or less". What every card must pass is said after "has" when it is only words after
    /// the noun ("card with mana value 2 or less"), and as "is a [noun]" otherwise.
    ///
    /// Where they are odd or even: "your starting deck contains only cards with odd mana values
    /// and land cards", the lands said only where the condition leaves them out.
    fn deck_condition(&mut self, condition: &DeckCondition) -> String {
        let parity = match condition.has {
            Filter::Stat { stat, value, .. } if value.is_parity() => Some((stat, value)),
            _ => None,
        };
        let and_lands = match condition.each {
            Filter::Any => Some(""),
            Filter::Not(Filter::Types(Types::LAND)) => Some(" and land cards"),
            _ => None,
        };
        if let (Some((stat, value)), Some(and_lands)) = (parity, and_lands) {
            let which = if value == StatValue::Odd {
                "odd"
            } else {
                "even"
            };
            return format!(
                "your starting deck contains only cards with {which} {}s{and_lands}",
                stat.name()
            );
        }
        let kind = Kind::Card(None);
        let each = self.noun(condition.each, kind).singular(kind);
        let has = self.noun(condition.has, kind).singular(kind);
        let has = match has.strip_prefix("card with ") {
            Some(rest) => format!("has {rest}"),
            None => format!("is {}", with_article(&has)),
        };
        format!("each {each} in your starting deck {has}")
    }
}
