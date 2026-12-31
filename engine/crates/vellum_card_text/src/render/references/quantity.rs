//! An amount of something measured, with its unit: "3 life", "that much damage".

use super::super::Ctx;
use crate::effect::{Amount, Objects, PaidAmount, Players, Quality, Span, Tally};
use crate::mana::ManaColor;

impl Ctx {
    /// "The amount of unspent green mana you have".
    pub(super) fn unspent_of(&mut self, players: Players, color: ManaColor) -> String {
        let who = self.player(players);
        let color = crate::naming::mana_color(color);
        format!("the amount of unspent {color} mana {who} has")
    }

    /// An amount of something measured: "3 life", "X damage", "that much life", "2 damage
    /// for each card in your hand", "damage equal to its power".
    pub(in crate::render) fn quantity(&mut self, amount: Amount, unit: &str) -> String {
        if (self.where_x || self.carried_x || self.said_x.is_some()) && self.says_x(amount) {
            return format!("X {unit}");
        }
        if let Some(number) = super::super::amounts::fixed_product(amount) {
            return format!("{number} {unit}");
        }
        if amount == Amount::Carried
            && let Some(carried) = self.carried_as
        {
            return self.quantity(carried, unit);
        }
        match amount {
            Amount::Fixed(n) => format!("{n} {unit}"),
            Amount::X | Amount::TriggeringX => format!("X {unit}"),
            Amount::TwoToTheX => format!("2ˣ {unit}"),
            Amount::Plus(n, &Amount::X) if n > 0 => format!("X plus {n} {unit}"),
            Amount::Times(2, &Amount::X) => format!("twice X {unit}"),
            Amount::Times(3, &Amount::X) => format!("three times X {unit}"),
            // "Damage equal to that result".
            Amount::ThatMany if let Some(result) = self.result => {
                format!("{unit} equal to {result}")
            }
            Amount::ThatMany | Amount::Carried | Amount::DieResult | Amount::TriggeringTargets => {
                format!("that much {unit}")
            }
            Amount::Paid(PaidAmount::CountersPaid) if self.names_number_removed() => {
                format!("that much {unit}")
            }
            Amount::Times(n, Amount::Paid(PaidAmount::CountersPaid))
                if let Some(each) = self.for_each_removed() =>
            {
                format!("{n} {unit} {each}")
            }
            // "Loses 1 life for each card type among those cards": the cards of one batch.
            Amount::Distinct(Quality::CardType, &Objects::TriggeredOn) if unit == "life" => {
                format!("1 {unit} for each card type among those cards")
            }
            // "You gain life equal to the number of creature cards in your graveyard", where
            // another card says "you gain 1 life for each".
            Amount::Count(_) if unit == "life" && self.says_number_of() => {
                format!("{unit} equal to {}", self.amount(amount))
            }
            Amount::Count(objects) => {
                format!("1 {unit} for each {}", self.one_of_counted(*objects))
            }
            // "You gain 3 life for each harvest vote".
            Amount::Times(n, &Amount::Votes(option)) => {
                format!("{n} {unit} for each {}", self.vote_for(option))
            }
            Amount::Times(n, Amount::Count(objects)) => {
                format!("{n} {unit} for each {}", self.one_of_counted(**objects))
            }
            // Domain's "You gain 2 life for each basic land type among lands you control."
            Amount::Times(n, &Amount::Distinct(Quality::BasicLandType, objects)) => {
                let among = self.tallied(*objects);
                format!("{n} {unit} for each basic land type among {among}")
            }
            // "You gain 2 life for each creature in your party."
            Amount::Times(n, &Amount::Party(Players::You)) => {
                format!("{n} {unit} for each creature in your party")
            }
            Amount::Tally(players, Tally::ZoneMoves(moves), Span::ThisTurn) if unit == "life" => {
                self.for_each_moved(1, unit, players, moves)
            }
            Amount::Times(n, &Amount::Tally(players, Tally::ZoneMoves(moves), Span::ThisTurn)) => {
                self.for_each_moved(n, unit, players, moves)
            }
            Amount::PlayersWithMore(players, amount) => {
                format!(
                    "1 {unit} for each {}",
                    self.players_with_more(players, 1, *amount).0
                )
            }
            Amount::PlayersWithAtLeastMore(players, by, amount) => {
                format!(
                    "1 {unit} for each {}",
                    self.players_with_more(players, by, *amount).0
                )
            }
            Amount::PlayersWho(players, condition) => {
                format!(
                    "1 {unit} for each {}",
                    self.players_who(players, *condition).0
                )
            }
            // "You gain 1 life for each spell you've cast this turn."
            Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn) if unit == "life" => {
                format!("1 {unit} for each spell you've cast this turn")
            }
            Amount::Paid(PaidAmount::CrewersThisTurn) => {
                format!("1 {unit} for each creature that crewed it this turn")
            }
            Amount::Paid(PaidAmount::TimesKicked) => {
                format!("1 {unit} for each time it was kicked")
            }
            // "You gain 3 life plus an additional 3 life for each additional {1}{G} you paid."
            Amount::Plus(n, &Amount::Times(more, &Amount::Paid(PaidAmount::TimesPaid(index)))) => {
                format!(
                    "{n} {unit} plus an additional {more} {unit} for each additional {} you paid",
                    self.repeated_cost(index)
                )
            }
            Amount::Paid(PaidAmount::SacrificedForSpell) => {
                format!("1 {unit} for each creature sacrificed this way")
            }
            Amount::ChosenColorsOf(_) => format!("1 {unit} for each of the chosen colors it is"),
            // Ancient Cornucopia's "gain 1 life for each of that spell's colors".
            Amount::Times(n, Amount::ColorsOf(objects)) => {
                format!(
                    "{n} {unit} for each of {} colors",
                    self.objects_possessive(*objects)
                )
            }
            // "Loses 2 life for each spell or ability that caused one or more players to guess or to
            // group cards or permanents into a pile this turn."
            Amount::Times(
                n,
                &Amount::Tally(Players::EachPlayer, Tally::GuessesAndPiles, Span::ThisTurn),
            ) => format!(
                "{n} {unit} for each spell or ability that caused one or more players to guess or \
                 to group cards or permanents into a pile this turn"
            ),
            // "You gain 2 life for each green mana symbol in those cards' mana costs."
            Amount::Times(n, &Amount::ManaSymbols { objects, colors }) => {
                format!(
                    "{n} {unit} for each {}",
                    self.one_mana_symbol(objects, colors)
                )
            }
            Amount::Half {
                of: Amount::Life(_),
                ..
            }
            | Amount::Fraction {
                of: Amount::Life(_),
                ..
            } if unit == "life" => self.amount(amount),
            // "You draw a card and gain half X life, rounded down."
            Amount::Half {
                of: Amount::TriggeringX,
                round_up,
            } => {
                let direction = if round_up { "up" } else { "down" };
                format!("half X {unit}, rounded {direction}")
            }
            // "5 minus X damage", of a number the spell chose.
            Amount::Difference(&Amount::Fixed(n), &Amount::X) => format!("{n} minus X {unit}"),
            other @ (Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::ManaPaidThisWayBy(_)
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
            | Amount::Paid(
                PaidAmount::EmergeToughness
                | PaidAmount::CrewPaymentCount
                | PaidAmount::LifePaidToActivate(_)
                | PaidAmount::EntryLifePaid(_)
                | PaidAmount::TimesReplicated
                | PaidAmount::ColorsSpent
                | PaidAmount::ColorsSpentOf(_)
                | PaidAmount::ActivationColorsSpent
                | PaidAmount::ActivationManaFrom(_)
                | PaidAmount::ManaSpentFrom { .. }
                | PaidAmount::ManaSpentFromType { .. }
                | PaidAmount::SnowManaSpent
                | PaidAmount::UpkeepManaSpent(_)
                | PaidAmount::CountersPaid
                | PaidAmount::TotalPowerPaid
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorSpent(..)
                | PaidAmount::TimesKickedOf(_)
                | PaidAmount::TimesPaid(_)
                | PaidAmount::ManaSpent(_),
            )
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
            | Amount::CreatureTypesOf(_)
            | Amount::NotedTypes(_)
            | Amount::NameStickers { .. }
            | Amount::TypeWordCount(_)
            | Amount::GenericInCost(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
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
            | Amount::NotedOnSpell(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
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
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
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
            | Amount::WereAttached(_)
            | Amount::AttachedToRecipient(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)) => format!("{unit} equal to {}", self.amount(other)),
        }
    }

    /// "The amount of damage dealt to [victim] this turn by sources [by] controlled".
    pub(super) fn damage_taken_from(&mut self, victim: &'static Objects, by: Players) -> String {
        let victim = match *victim {
            Objects::This => self.name.clone(),
            other => self.objects(other),
        };
        let who = match by {
            Players::ThatPlayer => "they".to_owned(),
            Players::You => "you".to_owned(),
            other => self.player(other),
        };
        format!("the amount of damage dealt to {victim} this turn by sources {who} controlled")
    }

    /// "The amount of damage dealt to [victim] this turn by other sources [named ...]".
    pub(super) fn damage_from_others(
        &mut self,
        victim: &'static Objects,
        sources: &'static vellum_card::Filter,
    ) -> String {
        let victim = self.objects(*victim);
        let kind = crate::render::filters::Kind::Source;
        let sources = self.noun(*sources, kind).some_of_each(kind);
        format!("the amount of damage dealt to {victim} this turn by other {sources}")
    }
}

/// Both divisions among targets name their total in the same words.
pub(super) fn one_division(amount: Amount) -> Amount {
    match amount {
        Amount::DividedEvenly { spec, total } => Amount::Divided { spec, total },
        other => other,
    }
}
