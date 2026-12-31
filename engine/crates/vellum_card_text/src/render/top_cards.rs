//! "The top N cards of a library", of a fixed count, an announced X or an amount said after
//! the library as X.

use super::Ctx;
use super::filters::Kind;
use super::words::number;
use crate::continuous::Duration;
use crate::effect::{
    Amount, CastTerms, Comparison, Condition, Effect, Objects, PaidAmount, Players, Taken,
};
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

    /// "Put target creature into its owner's library just beneath the top X cards of that
    /// library, where X is the number of Plains you control."
    pub(super) fn beneath_top(&mut self, objects: Objects, library: &str, count: Amount) -> String {
        let put = |said: String| format!(" into {library} just beneath the top {said}");
        let said = if let Amount::Fixed(n) = count {
            put(format!("{} cards of that library", number(n)))
        } else {
            let amount = self.amount(count);
            put(format!("X cards of that library, where X is {amount}"))
        };
        self.acts(("put", "puts"), objects, &said)
    }

    /// "Each player reveals the top card of their library. You may put the revealed cards into
    /// their owners' graveyards. If you don't, each player draws a card."
    pub(super) fn each_reveals_group(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Reveal(Objects::LibraryTop {
                players: &Players::EachPlayer,
                count: &Amount::Fixed(1),
            }),
            Effect::May {
                player: Players::You,
                effect: &Effect::PutIntoGraveyard(Objects::Those),
            },
            Effect::If {
                condition: Condition::Not(&Condition::Did),
                then,
                otherwise: None,
            },
            ..,
        ] = effects
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let mut clauses = vec![
            "each player reveals the top card of their library".to_owned(),
            "you may put the revealed cards into their owners' graveyards".to_owned(),
        ];
        let mut after = self.effect(then);
        if let Some(first) = after.first_mut() {
            first.insert_str(0, "if you don't, ");
        }
        clauses.extend(after);
        Some(clauses)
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
        // "Exile cards from the top of your library equal to the excess damage dealt to that
        // creature this way".
        if let Amount::ExcessDamage(dealt) = count {
            let whose = self.possessive(player);
            let dealt = self.objects(dealt);
            return format!(
                "cards from the {end} of {whose} library equal to the excess damage dealt to \
                 {dealt} this way"
            );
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
        // So is a domain count, a power or a sacrificed creature's mana value, where the
        // ability calls it X: "the top X cards of your library, where X is its power"
        // (Necrosynthesis).
        if let Amount::Distinct(..) | Amount::Power(_) | Amount::ManaValue(Objects::Sacrificed) =
            count
            && self.where_x
        {
            let whose = self.possessive(player);
            let mut amount = self.amount(count);
            // An instruction's sacrifice, unlike a cost's, makes it "that creature".
            if let Amount::ManaValue(_) = count
                && self.sacrificers.is_some()
            {
                amount = amount.replacen("the sacrificed", "that", 1);
            }
            return format!("the {end} X cards of {whose} library, where X is {amount}");
        }
        // A counted number is said after the library, as X.
        if let Amount::Count(_)
        | Amount::Tally(..)
        | Amount::Times(2, &Amount::Count(_))
        | Amount::Counters(..)
        | Amount::Greatest(..)
        | Amount::Least(..)
        | Amount::Paid(PaidAmount::ManaSpent(_))
        | Amount::ManaValue(Objects::All { .. }) = count
        {
            let whose = self.possessive(player);
            let amount = self.amount(count);
            return format!("the {end} X cards of {whose} library, where X is {amount}");
        }
        // "The top card of your library for each present vote".
        if let Amount::Votes(option) = count {
            let whose = self.possessive(player);
            let vote = self.vote_for(option);
            return format!("the {end} card of {whose} library for each {vote}");
        }
        let cards = match count {
            Amount::Fixed(1) => "card".to_owned(),
            Amount::Fixed(n) => format!("{} cards", number(n)),
            Amount::X => "X cards".to_owned(),
            other @ (Amount::ThatMany
            | Amount::Paid(
                PaidAmount::CountersPaid
                | PaidAmount::TotalPowerPaid
                | PaidAmount::CrewPaymentCount
                | PaidAmount::LifePaidToActivate(_)
                | PaidAmount::EntryLifePaid(_)
                | PaidAmount::TimesReplicated
                | PaidAmount::SacrificedForSpell
                | PaidAmount::EmergeToughness
                | PaidAmount::TimesPaid(_)
                | PaidAmount::TimesKicked
                | PaidAmount::TimesKickedOf(_)
                | PaidAmount::CrewersThisTurn
                | PaidAmount::ColorsSpent
                | PaidAmount::ColorsSpentOf(_)
                | PaidAmount::ActivationColorsSpent
                | PaidAmount::ActivationManaFrom(_)
                | PaidAmount::ManaSpentFrom { .. }
                | PaidAmount::ManaSpentFromType { .. }
                | PaidAmount::SnowManaSpent
                | PaidAmount::UpkeepManaSpent(_)
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorSpent(..)
                | PaidAmount::ManaSpent(_),
            )
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::GreatestMovedManaValue
            | Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::Votes(_)
            | Amount::VotesReceived
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::ManaPaidThisWayBy(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::Sum(..)
            | Amount::Quotient(..)
            | Amount::Greatest(..)
            | Amount::Least(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::StickerTotal { .. }
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::NotedTypes(_)
            | Amount::NameStickers { .. }
            | Amount::TypeWordCount(_)
            | Amount::GenericInCost(_)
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
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::ManaSymbols { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::LifeAsTurnBegan(_)
            | Amount::UntappedLandsAsTurnBegan(_)
            | Amount::LandsPlayedThisTurn(_)
            | Amount::CommanderCasts(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::IdentityColors(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::NotedOnSpell(_)
            | Amount::TwoToTheX
            | Amount::DamageTakenThisTurn(_)
            | Amount::TimesRegeneratedThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageTakenThisTurnFrom(..)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::LargestStoredResultGroup(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::DieResult
            | Amount::WereAttached(_)
            | Amount::AttachedToRecipient(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)) => format!("{} cards", self.amount(other)),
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

/// "Look at the top five cards of your library. As many times as you choose, you may pay 1
/// life ..." ([`crate::KeywordEffect::LookAgainForLife`]).
pub(super) fn looked_again(n: u8, life: u8) -> String {
    let n = super::words::number(n);
    format!(
        "look at the top {n} cards of your library. As many times as you choose, you may pay \
         {life} life, put those cards on the bottom of your library in any order, then look at \
         the top {n} cards of your library. Then shuffle and put the last cards you looked at \
         this way on top in any order"
    )
}
