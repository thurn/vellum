//! Conditions that compare a turn tally ([`Amount::Tally`]) with a number, as Oracle text
//! says them: "you gained 3 or more life this turn", "no spells were cast last turn", "a
//! player cast two or more spells last turn", "you descended this turn", "a creature died
//! this turn", "you've cast two or more spells this turn". Revolt's, void's and bloodthirst's
//! yes-or-no tallies read as their keywords' conditions do.

use crate::effect::{Amount, Comparison, Players, Span, Tally};
use crate::filter::Filter;

use super::super::amounts::{counters_of, has_done, span_words};
use super::super::dice::a_result;
use super::super::filters::Kind;
use super::super::words::{how_many, mana_color, with_article};
use super::Ctx;
use super::tally_phrases::{base_verb, entered_noun, happened_phrase, not_done_yet, their, whose};

/// Whether a comparison with `n` asks that the tally happened (`Some(true)`), that it didn't
/// (`Some(false)`), or neither.
const fn happened(comparison: Comparison, n: u8) -> Option<bool> {
    match (comparison, n) {
        (Comparison::AtLeast, 1) | (Comparison::MoreThan, 0) => Some(true),
        (Comparison::Equal | Comparison::AtMost, 0) | (Comparison::LessThan, 1) => Some(false),
        _ => None,
    }
}

impl Ctx {
    /// "You've cast another blue spell this turn", or that it isn't so
    /// ([`crate::Condition::CastAnother`]).
    pub(super) fn cast_another(&mut self, filter: &Filter, held: bool) -> String {
        let have = if held { "you've" } else { "you haven't" };
        let spell = self.noun(*filter, Kind::Spell).singular(Kind::Spell);
        format!("{have} cast another {spell} this turn")
    }

    /// A tally compared with a number, in the words cards use, or `None` for a shape no card
    /// says, which the general comparison renders.
    pub(super) fn tally_condition(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let Amount::Fixed(n) = right else {
            return None;
        };
        if let Amount::Tally(players, Tally::CardsPutIntoExile, span) = left {
            return Some(self.put_into_exile(players, span_words(span), comparison, n));
        }
        if let Amount::Tally(players, tally, span) = left {
            return self.tally_compared(players, tally, span, comparison, n);
        }
        // "A player cast two or more spells last turn": the most any of them cast, each read in
        // the place of "you" (`Amount::Most`).
        let Amount::Most(players @ (Players::EachPlayer | Players::EachOpponent), inner) = left
        else {
            return None;
        };
        let Amount::Tally(Players::You, tally, span) = *inner else {
            return None;
        };
        let who = if players == Players::EachPlayer {
            "a player"
        } else {
            "an opponent"
        };
        // "An opponent discarded a card this turn".
        if tally == Tally::CardsDiscarded && happened(comparison, n) == Some(true) {
            return Some(format!("{who} discarded a card {}", span_words(span)));
        }
        happened(comparison, n).is_none().then_some(())?;
        if let Tally::ZoneMoves(moves) = tally {
            return Some(self.most_moves_compared(who, moves, span_words(span), comparison, n));
        }
        self.tally_counted(who, false, tally, span, comparison, n)
    }

    /// "A card was put into exile this turn", "no card was put into exile this turn", or how many
    /// of one player's cards were.
    fn put_into_exile(
        &mut self,
        players: Players,
        when: &str,
        comparison: Comparison,
        n: u8,
    ) -> String {
        let happened = happened(comparison, n);
        if players == Players::EachPlayer {
            return match happened {
                Some(true) => format!("a card was put into exile {when}"),
                Some(false) => format!("no card was put into exile {when}"),
                None => {
                    let many = how_many(comparison, n);
                    format!("{many} cards were put into exile {when}")
                }
            };
        }
        let whose = self.possessive(players);
        let many = match happened {
            Some(true) => "one or more".to_owned(),
            Some(false) => "none".to_owned(),
            None => how_many(comparison, n),
        };
        format!("{many} of {whose} cards were put into exile {when}")
    }

    /// A tally of what a filter accepts compared with `n`, or `None` for any other tally.
    fn matching_compared(
        &mut self,
        players: Players,
        tally: Tally,
        span: Span,
        comparison: Comparison,
        n: u8,
    ) -> Option<String> {
        let when = span_words(span);
        Some(match tally {
            Tally::EnteredMatching(filter) => {
                self.matching_entered(players, *filter, span, comparison, n)
            }
            Tally::SacrificedMatching(filter) => {
                self.matching_sacrificed(players, *filter, when, comparison, n)
            }
            Tally::ZoneMoves(moves) => self.moves_compared(players, moves, when, comparison, n),
            Tally::CreatedMatching(filter) => {
                self.matching_created(players, *filter, when, comparison, n)
            }
            _ => return None,
        })
    }

    /// `tally` of `players` in `span` compared with `n`.
    #[allow(clippy::too_many_lines, reason = "one arm per tally")]
    fn tally_compared(
        &mut self,
        players: Players,
        tally: Tally,
        span: Span,
        comparison: Comparison,
        n: u8,
    ) -> Option<String> {
        let when = span_words(span);
        if let Some(said) = self.matching_compared(players, tally, span, comparison, n) {
            return Some(said);
        }
        match (tally, happened(comparison, n)) {
            (Tally::CardsLeftGraveyard, Some(true))
                if (self.wording).is_some_and(|wording| wording.names_one_or_more()) =>
            {
                let whose = self.possessive(players);
                return Some(format!("one or more cards left {whose} graveyard {when}"));
            }
            // "No permanents left the battlefield this turn": under anyone's control.
            (Tally::PermanentsLeft, Some(false))
                if players == Players::EachPlayer && span == Span::ThisTurn =>
            {
                return Some(format!("no permanents left the battlefield {when}"));
            }
            (Tally::PermanentsLeft, Some(yes)) if span == Span::ThisTurn => {
                return Some(self.left_battlefield(players, if yes { "a" } else { "no" }));
            }
            // "A nonland permanent left the battlefield this turn", "a spell was warped this
            // turn" (void): of every player.
            (Tally::NonlandsLeft, Some(yes)) if players == Players::EachPlayer => {
                let which = if yes { "a" } else { "no" };
                return Some(format!(
                    "{which} nonland permanent left the battlefield {when}"
                ));
            }
            (Tally::SpellsWarped, Some(yes)) if players == Players::EachPlayer => {
                let which = if yes { "a" } else { "no" };
                return Some(format!("{which} spell was warped {when}"));
            }
            (Tally::NonlandsLeft, Some(false)) => {
                let whose = self.possessive(players);
                return Some(format!(
                    "no nonland permanent left the battlefield under {whose} control {when}"
                ));
            }
            (Tally::DealtDamage, Some(yes)) if span == Span::ThisTurn => {
                return Some(self.dealt_damage(players, yes));
            }
            (Tally::PlayedFromElsewhere, Some(true)) if players == Players::You => {
                return Some(format!(
                    "you've played a land or cast a spell {when} from anywhere other than your hand"
                ));
            }
            // "You haven't activated an exhaust ability this turn", "you haven't been dealt combat
            // damage since your last turn".
            (_, Some(false))
                if players == Players::You
                    && let Some(what) = not_done_yet(tally, span) =>
            {
                return Some(format!("you haven't {what} {when}"));
            }
            // "No spells were cast last turn", "no creatures died this turn": of every player.
            (Tally::SpellsCast, Some(false)) if players == Players::EachPlayer => {
                return Some(format!("no spells were cast {when}"));
            }
            (Tally::CreaturesDied, Some(false)) if players == Players::EachPlayer => {
                return Some(format!("no creatures died {when}"));
            }
            (Tally::CreaturesAttacked, Some(false)) if players == Players::EachPlayer => {
                return Some(format!("no creatures attacked {when}"));
            }
            // "No land entered the battlefield under your control this turn".
            (
                Tally::LandsEntered | Tally::CreaturesEntered | Tally::ArtifactsEntered,
                Some(false),
            ) => {
                let whose = self.possessive(players);
                let what = entered_noun(tally);
                return Some(format!(
                    "no {what} entered the battlefield under {whose} control {when}"
                ));
            }
            // "No card left your graveyard this turn".
            (Tally::CardsLeftGraveyard, Some(false)) => {
                let whose = self.possessive(players);
                return Some(format!("no card left {whose} graveyard {when}"));
            }
            _ => {}
        }
        let you = players == Players::You;
        let who = match players {
            Players::You => "you".to_owned(),
            Players::EachPlayer => "a player".to_owned(),
            Players::EachOpponent => "an opponent".to_owned(),
            other @ (Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::EachOther(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::Who(..)) => self.player(other),
        };
        match happened(comparison, n) {
            Some(true) => Some(happened_phrase(&who, you, tally, span)),
            Some(false) if players == Players::EachPlayer => {
                Some(happened_phrase("no player", false, tally, span))
            }
            Some(false) if players == Players::EachOpponent => {
                Some(happened_phrase("no opponent", false, tally, span))
            }
            // "You didn't", "that player didn't".
            Some(false) => Some(format!("{who} didn't {} {when}", base_verb(tally)?)),
            None => self.tally_counted(&who, you, tally, span, comparison, n),
        }
    }

    /// "Two or more Vehicles entered the battlefield under your control this turn".
    fn matching_entered(
        &mut self,
        players: Players,
        filter: Filter,
        span: Span,
        comparison: Comparison,
        n: u8,
    ) -> String {
        let when = span_words(span);
        let noun = self.noun(filter, Kind::Permanent);
        let what = match happened(comparison, n) {
            Some(true) => with_article(&noun.singular(Kind::Permanent)),
            Some(false) => format!("no {}", noun.singular(Kind::Permanent)),
            None => format!(
                "{} {}",
                how_many(comparison, n),
                noun.some_of_each(Kind::Permanent)
            ),
        };
        let whose = self.possessive(players);
        format!("{what} entered the battlefield under {whose} control {when}")
    }

    /// "You sacrificed three or more Clues this turn", "you sacrificed no Clue this turn".
    fn matching_sacrificed(
        &mut self,
        players: Players,
        filter: Filter,
        when: &str,
        comparison: Comparison,
        n: u8,
    ) -> String {
        let noun = self.noun(filter, Kind::Permanent);
        let what = match happened(comparison, n) {
            Some(true) => with_article(&noun.singular(Kind::Permanent)),
            Some(false) => format!("no {}", noun.singular(Kind::Permanent)),
            None => format!(
                "{} {}",
                how_many(comparison, n),
                noun.some_of_each(Kind::Permanent)
            ),
        };
        let who = self.player(players);
        format!("{who} sacrificed {what} {when}")
    }

    /// "[Who] created a Treasure token this turn", "[who] created two or more Treasure tokens".
    fn matching_created(
        &mut self,
        players: Players,
        filter: Filter,
        when: &str,
        comparison: Comparison,
        n: u8,
    ) -> String {
        let kind = self.noun(filter, Kind::Permanent);
        let kind = kind.singular(Kind::Permanent);
        let what = match happened(comparison, n) {
            Some(true) => with_article(&format!("{kind} token")),
            Some(false) => format!("no {kind} token"),
            None => format!("{} {kind} tokens", how_many(comparison, n)),
        };
        let who = self.player(players);
        format!("{who} created {what} {when}")
    }

    /// "[Who] gained 3 or more life", "[who] cast two or more spells": a tally compared with a
    /// number other than 0 or 1.
    #[allow(clippy::unused_self)] // A method like its neighbours, for one call shape.
    #[allow(
        clippy::too_many_lines,
        reason = "one exhaustive match, an arm per tally"
    )]
    fn tally_counted(
        &self,
        who: &str,
        you: bool,
        tally: Tally,
        span: Span,
        comparison: Comparison,
        n: u8,
    ) -> Option<String> {
        let when = span_words(span);
        let many = how_many(comparison, n);
        // Life is counted in numerals: "3 or more life".
        let life = match comparison {
            Comparison::AtLeast => format!("{n} or more"),
            Comparison::AtMost => format!("{n} or less"),
            Comparison::Equal => format!("exactly {n}"),
            Comparison::MoreThan => format!("more than {n}"),
            Comparison::LessThan => format!("less than {n}"),
            Comparison::Prime => "a prime number of".to_owned(),
        };
        Some(match tally {
            Tally::SpellsCast => {
                let cast = has_done(you, span, "cast", "cast");
                format!("{who}{cast} {many} spells {when}")
            }
            Tally::SpellsCastFromHand => {
                let cast = has_done(you, span, "cast", "cast");
                format!(
                    "{who}{cast} {many} spells from {} hand {when}",
                    whose(who, you)
                )
            }
            Tally::InstantsAndSorceriesCast => {
                let cast = has_done(you, span, "cast", "cast");
                format!("{who}{cast} {many} instant and sorcery spells {when}")
            }
            Tally::CardsDrawn => {
                let drew = has_done(you, span, "drew", "drawn");
                // "More than one card", but "two or more cards".
                let cards = if comparison == Comparison::MoreThan && n == 1 {
                    "card"
                } else {
                    "cards"
                };
                format!("{who}{drew} {many} {cards} {when}")
            }
            Tally::AttackersDeclared => format!("{who} attacked with {many} creatures {when}"),
            Tally::LifeLost => format!("{who} lost {life} life {when}"),
            Tally::LifeGained => format!("{who} gained {life} life {when}"),
            Tally::CombatDamageTaken => format!(
                "{who} {} dealt {life} combat damage {when}",
                if you { "were" } else { "was" }
            ),
            Tally::NoncombatDamageTaken => format!(
                "{who} {} dealt {life} noncombat damage {when}",
                if you { "were" } else { "was" }
            ),
            Tally::DamageTaken => format!(
                "{who} {} dealt {life} damage {when}",
                if you { "were" } else { "was" }
            ),
            Tally::PutCounterOnCreature(kind) => {
                let put = has_done(you, span, "put", "put");
                format!(
                    "{who}{put} {many} {} counters on creatures {when}",
                    kind.name()
                )
            }
            Tally::PlusOnePlacedOnOwnCreatures => {
                let put = has_done(you, span, "put", "put");
                let whose = whose(who, you);
                format!(
                    "{who}{put} {many} +1/+1 counters on creatures under {whose} control {when}"
                )
            }
            Tally::CountersPutOnYourPermanents(kind) => format!(
                "{many} {} were put on permanents under {} control {when}",
                counters_of(kind),
                whose(who, you)
            ),
            Tally::NoncombatDamage(color) => format!(
                "{} sources {who} controlled dealt {life} noncombat damage {when}",
                mana_color(color)
            ),
            Tally::DamageSources => {
                format!("{many} sources {who} controlled dealt damage {when}")
            }
            Tally::EnergyPaidOrLost => {
                let paid = has_done(you, span, "paid or lost", "paid or lost");
                format!("{who}{paid} {many} {{E}} {when}")
            }
            Tally::CountersRemoved(kind) => format!(
                "{many} {} counters were removed from permanents {who} controlled {when}",
                kind.name()
            ),
            Tally::CreaturesAttacked if who == "a player" => {
                format!("{many} creatures attacked {when}")
            }
            Tally::CreaturesAttacked => {
                format!("{many} creatures {who} controlled attacked {when}")
            }
            Tally::CreaturesDied if who == "a player" => format!("{many} creatures died {when}"),
            Tally::CreaturesDied => format!(
                "{many} creatures died under {} control {when}",
                whose(who, you)
            ),
            Tally::Descended => format!("{who} descended {many} times {when}"),
            Tally::Crimes if you && span == Span::ThisTurn => {
                format!("you've committed {many} crimes {when}")
            }
            Tally::Crimes => format!("{who} committed {many} crimes {when}"),
            Tally::CardsCycled => format!("{who} cycled {many} cards {when}"),
            Tally::DiceRolled => {
                let rolled = has_done(you, span, "rolled", "rolled");
                format!("{who}{rolled} {many} dice {when}")
            }
            Tally::AttractionsVisited => {
                let visited = has_done(you, span, "visited", "visited");
                format!("{who}{visited} {many} Attractions {when}")
            }
            Tally::RolledValue(n) => {
                let rolled = has_done(you, span, "rolled", "rolled");
                format!("{who}{rolled} {} {many} times {when}", a_result(n))
            }
            Tally::LandsTappedForMana => format!("{who} tapped {many} lands for mana {when}"),
            Tally::GuessesAndPiles => {
                format!("{who} caused {many} guesses or piles {when}")
            }
            Tally::DilemmasFaced => format!("{who} faced {many} dilemmas {when}"),
            Tally::TokensCreated => format!("{who} created {many} tokens {when}"),
            Tally::PutNontoken => {
                format!("{who} put {many} nontoken permanents onto the battlefield {when}")
            }
            Tally::SpellsPaidFrom(s) => format!(
                "{who} cast {many} spells {when} with mana from {}",
                with_article(s.name())
            ),
            Tally::SpellsCastManaValue => format!(
                "the total mana value of spells {who}{} {when} is {life}",
                has_done(you, span, "cast", "cast")
            ),
            Tally::SpellCardTypes => format!(
                "there are {many} card types among spells {who}{} {when}",
                has_done(you, span, "cast", "cast")
            ),
            Tally::SacrificedTypes => format!(
                "there are {many} card types among permanents {who}{} {when}",
                has_done(you, span, "sacrificed", "sacrificed")
            ),
            Tally::ManaSpentOnSpells => format!("{who} spent {life} mana to cast spells {when}"),
            Tally::PermanentsSacrificed => format!("{who} sacrificed {many} permanents {when}"),
            Tally::CardsLeftGraveyard => {
                format!("{many} cards left {} graveyard {when}", whose(who, you))
            }
            Tally::CardsDiscarded => format!("{who} discarded {many} cards {when}"),
            Tally::ExhaustActivations => {
                let activated = has_done(you, span, "activated", "activated");
                format!("{who}{activated} {many} exhaust abilities {when}")
            }
            Tally::PlaneswalkerLoyaltyActivations => {
                format!("{who} activated {many} loyalty abilities of planeswalkers {when}")
            }
            Tally::GraveyardActivations => {
                let activated = has_done(you, span, "activated", "activated");
                format!("{who}{activated} {many} abilities of cards in a graveyard {when}")
            }
            Tally::CreaturesExiled => format!(
                "{many} creatures were exiled under {} control {when}",
                whose(who, you)
            ),
            Tally::CreaturesLeft => format!(
                "{many} creatures left the battlefield under {} control {when}",
                whose(who, you)
            ),
            Tally::SearchedLibrary => {
                format!("{who} searched {} library {many} times {when}", their(you))
            }
            Tally::NoncreatureDestroyedByOpponent => format!(
                "{many} noncreature permanents under {} control were destroyed {when} by a spell or ability an opponent controlled",
                whose(who, you)
            ),
            Tally::CreatureSpellCounteredByOpponent => format!(
                "{many} creature spells {who} cast {when} were countered by a spell or ability an opponent controlled"
            ),
            Tally::OpponentsAttacked => format!("{who} attacked {many} opponents {when}"),
            Tally::CombatSourcesToPlayers => {
                format!("{many} creatures {who} controlled dealt combat damage to a player {when}")
            }
            Tally::DistinctCreaturesDealtDamageTo => format!(
                "{who}{} dealt damage by {many} creatures {when}",
                has_done(you, span, "was", "been")
            ),
            Tally::LandsEntered | Tally::CreaturesEntered | Tally::ArtifactsEntered => format!(
                "{many} {}s entered the battlefield under {} control {when}",
                entered_noun(tally),
                whose(who, you)
            ),
            Tally::PermanentsLeft
            | Tally::NonlandsLeft
            | Tally::SpellsWarped
            | Tally::DealtDamage
            | Tally::PlayedFromElsewhere
            | Tally::PlayedFromExile
            | Tally::Surveiled
            | Tally::Scried
            | Tally::EnteredMatching(_)
            | Tally::CreatedMatching(_)
            | Tally::ZoneMoves(_)
            | Tally::CardsPutIntoExile
            | Tally::SacrificedMatching(_)
            | Tally::GreatestCastManaValue(_)
            | Tally::PowerDied(_)
            | Tally::SpellsCastMatching(_)
            // Never more than one.
            | Tally::CombatVictimsByName(_) => return None,
        })
    }

    /// "[A|No] permanent left the battlefield under [whose] control this turn" (revolt).
    pub(super) fn left_battlefield(&mut self, players: Players, which: &str) -> String {
        let whose = self.possessive(players);
        format!("{which} permanent left the battlefield under {whose} control this turn")
    }

    /// "[An opponent|No opponent] was dealt damage this turn" (bloodthirst), "you were dealt
    /// damage this turn".
    pub(super) fn dealt_damage(&mut self, players: Players, positive: bool) -> String {
        let (who, verb) = match players {
            Players::EachOpponent => (
                if positive {
                    "an opponent"
                } else {
                    "no opponent"
                }
                .to_owned(),
                "was",
            ),
            Players::EachPlayer => (
                if positive { "a player" } else { "no player" }.to_owned(),
                "was",
            ),
            // In a free-for-all, everyone else is that player's opponent (CR 806.1).
            Players::EachOther(Players::ThatPlayer) => (
                if positive {
                    "one of their opponents"
                } else {
                    "none of their opponents"
                }
                .to_owned(),
                "was",
            ),
            Players::You => ("you".to_owned(), if positive { "were" } else { "weren't" }),
            other @ (Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::EachOther(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::Who(..)) => (self.player(other), if positive { "was" } else { "wasn't" }),
        };
        format!("{who} {verb} dealt damage this turn")
    }
}
