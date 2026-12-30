//! Instructions in which every player reveals cards and some of them enter the battlefield, and
//! the sentences Oracle text says of them together.

use super::Ctx;
use super::filters::Kind;
use super::words;
use crate::effect::build::onto_battlefield;
use crate::effect::{Effect, Objects, Players, PutOnto};
use crate::{Amount, Comparison, Condition, Filter, PickLimit, Stat, StatValue, Types, Zone};

/// The top cards of every player's library, when `effect` reveals them: how many of each, and the
/// cards.
fn each_library_top(effect: &Effect) -> Option<(u8, Objects)> {
    let &Effect::Reveal(
        tops @ Objects::LibraryTop {
            players: Players::EachPlayer,
            count: Amount::Fixed(count),
        },
    ) = effect
    else {
        return None;
    };
    Some((*count, tops))
}

impl Ctx {
    /// The clauses of `effects` when they are one of these passages.
    pub(super) fn revealed_by_all(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.revealed_and_one_kind_enters(effects)
            .or_else(|| self.all_revealed_of_a_kind_enter(effects))
            .or_else(|| self.lowest_of_the_chosen_enters(effects))
    }

    /// "Each player reveals the top five cards of their library, puts all land cards revealed this
    /// way onto the battlefield tapped, and exiles the rest".
    fn revealed_and_one_kind_enters(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            reveal,
            Effect::PutOntoBattlefield(onto),
            Effect::Exile(Objects::LookedAt),
        ] = effects
        else {
            return None;
        };
        let (count, _) = each_library_top(reveal)?;
        let Objects::Matching(&Objects::LookedAt, filter) = onto.objects else {
            return None;
        };
        let entering = PutOnto {
            tapped: true,
            ..onto_battlefield(onto.objects)
        };
        if **onto != entering || count < 2 {
            return None;
        }
        let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
        Some(vec![format!(
            "each player reveals the top {} cards of their library, puts all {cards} revealed \
             this way onto the battlefield tapped, and exiles the rest",
            words::number(count)
        )])
    }

    /// "Each player reveals the top card of their library. If all cards revealed this way are
    /// creature cards, put those cards onto the battlefield under their owners' control".
    fn all_revealed_of_a_kind_enter(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            reveal,
            Effect::If {
                condition: Condition::Is(asked, filter),
                then: Effect::PutOntoBattlefield(onto),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let (count, tops) = each_library_top(reveal)?;
        if count != 1 || *asked != tops || **onto != onto_battlefield(tops) {
            return None;
        }
        let cards = self
            .noun(*filter, Kind::Card(None))
            .plural(Kind::Card(None));
        Some(vec![
            "each player reveals the top card of their library".to_owned(),
            format!(
                "if all cards revealed this way are {cards}, put those cards onto the \
                 battlefield under their owners' control"
            ),
        ])
    }

    /// "Each player chooses a card in their hand. Then each player reveals their chosen card. The
    /// owner of each creature card revealed this way with the lowest mana value puts it onto the
    /// battlefield".
    fn lowest_of_the_chosen_enters(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ForEachPlayer {
                players: Players::EachPlayer,
                starting_with_you: false,
                effect:
                    Effect::ChooseCards {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: Zone::Hand,
                                players: Players::ThatPlayer,
                                filter: Filter::Any,
                            },
                        count: Amount::Fixed(1),
                        limit: PickLimit::Exactly,
                        ..
                    },
            },
            Effect::Reveal(Objects::Those),
            Effect::PutOntoBattlefield(onto),
        ] = effects
        else {
            return None;
        };
        let Objects::Matching(&Objects::Those, Filter::All(parts)) = onto.objects else {
            return None;
        };
        let [
            kind @ Filter::Types(types),
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp: Comparison::AtMost,
                value: StatValue::Amount(Amount::Least(Stat::ManaValue, among)),
            },
        ] = parts
        else {
            return None;
        };
        if **onto != onto_battlefield(onto.objects)
            || *types != Types::CREATURE
            || !matches!(**among, Objects::Matching(&Objects::Those, revealed) if revealed == *kind)
        {
            return None;
        }
        let card = self
            .noun(*kind, Kind::Card(None))
            .singular(Kind::Card(None));
        Some(vec![
            "each player chooses a card in their hand".to_owned(),
            "then each player reveals their chosen card".to_owned(),
            format!(
                "the owner of each {card} revealed this way with the lowest mana value puts it \
                 onto the battlefield"
            ),
        ])
    }
}
