//! "The top N cards of a library", of a fixed count, an announced X or an amount said after
//! the library as X.

use super::Ctx;
use super::filters::Kind;
use super::words::number;
use crate::continuous::Duration;
use crate::effect::{Amount, CastTerms, Comparison, Condition, Effect, Objects, Players, Taken};
use crate::filter::{Filter, Stat, StatValue};

impl Ctx {
    /// "Until end of turn, you may play the card you own exiled this way and each other card
    /// exiled this way with lesser mana value than it without paying their mana costs."
    pub(super) fn play_those_under_yours(
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    ) -> Option<Vec<String>> {
        let Objects::Matching(
            &Objects::Those,
            Filter::AnyOf(
                &[
                    Filter::Owned(&Players::You),
                    Filter::Stat {
                        stat: Stat::ManaValue,
                        cmp: Comparison::LessThan,
                        value: StatValue::Amount(&Amount::ManaValue(yours)),
                    },
                ],
            ),
        ) = cards
        else {
            return None;
        };
        if player != Players::You
            || duration != Duration::EndOfTurn
            || terms != CastTerms::PLAIN.played().free()
            || yours != Objects::Matching(&Objects::Those, Filter::Owned(&Players::You))
        {
            return None;
        }
        Some(vec![
            "until end of turn, you may play the card you own exiled this way and each other \
             card exiled this way with lesser mana value than it without paying their mana costs"
                .to_owned(),
        ])
    }

    /// "Look at the top card of your library. If it's an artifact or creature card, you may
    /// reveal it and put it into your hand. If you put a card into your hand this way, ..."
    pub(super) fn look_and_take(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Dig {
                player: Players::You,
                library: None,
                look: Amount::Fixed(1),
                take: Taken::Choose(choose),
                top: 1,
                top_optional: false,
                ..
            },
            Effect::If {
                condition: Condition::Did,
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if !choose.is_may_reveal_into_hand() {
            return None;
        }
        let kind = Kind::Card(None);
        let card = self.noun(choose.filter, kind).indefinite(kind);
        let mut clauses = vec![
            "look at the top card of your library".to_owned(),
            format!("if it's {card}, you may reveal it and put it into your hand"),
        ];
        let mut after = self.effect(then);
        if let Some(first) = after.first_mut() {
            first.insert_str(0, "if you put a card into your hand this way, ");
        }
        clauses.extend(after);
        Some(clauses)
    }

    /// "The top card of your library", "the top four cards of target player's library", "the
    /// top X cards of your library, where X is one plus the mana value of the sacrificed
    /// artifact".
    pub(super) fn top_cards(&mut self, player: Players, count: Amount) -> String {
        self.library_cards(player, count, "top")
    }

    /// "The bottom card of your library", "that many cards from the bottom of your library".
    pub(super) fn bottom_cards(&mut self, player: Players, count: Amount) -> String {
        self.library_cards(player, count, "bottom")
    }

    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
    fn library_cards(&mut self, player: Players, count: Amount, end: &str) -> String {
        // A sum is said after the library, as X: "the top X cards of your library, where X is
        // one plus the mana value of the sacrificed artifact".
        if let Amount::Plus(n, amount) = count {
            let whose = self.possessive(player);
            // "The top X plus one cards", where X is the spell's own.
            if *amount == Amount::X {
                let n = number(n);
                return format!("the {end} X plus {n} cards of {whose} library");
            }
            let amount = if let Amount::ManaValue(objects) = *amount {
                format!("the mana value of {}", self.objects(objects))
            } else {
                self.amount(*amount)
            };
            return format!(
                "the {end} X cards of {whose} library, where X is {} plus {amount}",
                number(n)
            );
        }
        // "Look at that many cards from the top of your library" /
        // "exile that many cards from the bottom of your library".
        if let Amount::ThatMany | Amount::Carried = count {
            let whose = self.possessive(player);
            return format!("that many cards from the {end} of {whose} library");
        }
        // "Cards equal to its mana value from the top of target player's library".
        if let Amount::ManaValue(Objects::TriggeredOn) = count {
            let amount = self.amount(count);
            let whose = self.possessive(player);
            return format!("cards equal to {amount} from the {end} of {whose} library");
        }
        // "Look at twice X cards from the top of your library".
        if let Amount::Times(2, &Amount::X) = count {
            let whose = self.possessive(player);
            return format!("twice X cards from the {end} of {whose} library");
        }
        // "Where X is their total power": of the permanents the instruction before sacrificed.
        if let Amount::Power(Objects::Sacrificed) = count
            && self.plural
        {
            let whose = self.possessive(player);
            return format!("the {end} X cards of {whose} library, where X is their total power");
        }
        // So is a domain count or a power, where the ability calls it X: "the top X cards of
        // your library, where X is its power" (Necrosynthesis).
        if let Amount::Distinct(..) | Amount::Power(_) = count
            && self.where_x
        {
            let whose = self.possessive(player);
            let amount = self.amount(count);
            return format!("the {end} X cards of {whose} library, where X is {amount}");
        }
        // A counted number is said after the library, as X.
        if let Amount::Count(_)
        | Amount::Times(2, &Amount::Count(_))
        | Amount::Counters(..)
        | Amount::Greatest(..)
        | Amount::ManaSpent(_)
        | Amount::ManaValue(Objects::All { .. }) = count
        {
            let whose = self.possessive(player);
            let amount = self.amount(count);
            return format!("the {end} X cards of {whose} library, where X is {amount}");
        }
        let cards = match count {
            Amount::Fixed(1) => "card".to_owned(),
            Amount::Fixed(n) => format!("{} cards", number(n)),
            Amount::X => "X cards".to_owned(),
            other @ (Amount::ThatMany
            | Amount::CountersPaid
            | Amount::TotalPowerPaid
            | Amount::KeptOnTop
            | Amount::NontokensExiledThisWay
            | Amount::DestroyedThisWay
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::Sum(..)
            | Amount::Greatest(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::TimesMutated(_)
            | Amount::Divided { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::ChosenNumber
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::DamageTakenThisTurn(_)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ColorsSpentOf(_)
            | Amount::ActivationColorsSpent
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentFromType { .. }
            | Amount::SnowManaSpent
            | Amount::ManaSpentOnEntrants
            | Amount::WereAttached(_)
            | Amount::ColorSpent(..)
            | Amount::ManaSpent(_)) => format!("{} cards", self.amount(other)),
        };
        let whose = self.possessive(player);
        format!("the {end} {cards} of {whose} library")
    }
}

/// Adds to `clauses`, the first of which says that a player may cast or play a card (`several`
/// cards), that mana of any type can be spent on it: "until your next end step, you may play
/// those cards, and mana of any type can be spent to cast those spells".
pub(super) fn spend_any_mana(clauses: &mut Vec<String>, several: bool) {
    let until = " until your next end step";
    if several && let Some(cast) = clauses[0].strip_suffix(until) {
        clauses[0] = format!(
            "{}, {cast}, and mana of any type can be spent to cast those spells",
            until.trim_start()
        );
        return;
    }
    // "You may play those cards this turn, and mana of any type can be spent to cast them."
    if several && clauses[0].ends_with(" play those cards this turn") {
        clauses[0].push_str(", and mana of any type can be spent to cast them");
        return;
    }
    let spells = if several {
        "spells this way"
    } else {
        "that spell"
    };
    clauses.push(format!("mana of any type can be spent to cast {spells}"));
}
