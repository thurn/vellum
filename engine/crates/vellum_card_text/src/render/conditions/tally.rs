//! Conditions that compare a turn tally ([`Amount::Tally`]) with a number, as Oracle text
//! says them: "you gained 3 or more life this turn", "no spells were cast last turn", "a
//! player cast two or more spells last turn", "you descended this turn", "a creature died
//! this turn", "you've cast two or more spells this turn". Revolt's, void's and bloodthirst's
//! yes-or-no tallies read as their keywords' conditions do.

use crate::effect::{Amount, Comparison, Condition, Players, Span, Tally};
use crate::filter::Filter;

use super::super::amounts::{counters_of, has_done, span_words};
use super::super::filters::Kind;
use super::super::words::{how_many, mana_color, with_article};
use super::Ctx;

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
        happened(comparison, n).is_none().then_some(())?;
        let who = if players == Players::EachPlayer {
            "a player"
        } else {
            "an opponent"
        };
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
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::EachOther(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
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
            Tally::DilemmasFaced => format!("{who} faced {many} dilemmas {when}"),
            Tally::TokensCreated => format!("{who} created {many} tokens {when}"),
            Tally::SpellsCastManaValue => format!(
                "the total mana value of spells {who}{} {when} is {life}",
                has_done(you, span, "cast", "cast")
            ),
            Tally::SpellCardTypes => format!(
                "there are {many} card types among spells {who}{} {when}",
                has_done(you, span, "cast", "cast")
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
            | Tally::ZoneMoves(_)
            | Tally::CardsPutIntoExile
            | Tally::SacrificedMatching(_)
            | Tally::GreatestCastManaValue(_)
            | Tally::SpellsCastMatching(_) => return None,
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
            Players::You => ("you".to_owned(), if positive { "were" } else { "weren't" }),
            other @ (Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::EachOther(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::LeastLife
            | Players::Who(..)) => (self.player(other), if positive { "was" } else { "wasn't" }),
        };
        format!("{who} {verb} dealt damage this turn")
    }
}

/// "[Who] gained life this turn", "[who] descended this turn", "a creature died this turn":
/// that the tally happened at least once.
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, an arm per tally"
)]
fn happened_phrase(who: &str, you: bool, tally: Tally, span: Span) -> String {
    let when = span_words(span);
    match tally {
        // A spell has at least one card type, so one type among them is one spell.
        Tally::SpellsCast | Tally::SpellCardTypes => {
            format!(
                "{who}{} a spell {when}",
                has_done(you, span, "cast", "cast")
            )
        }
        Tally::SpellsCastFromHand => format!(
            "{who}{} a spell from {} hand {when}",
            has_done(you, span, "cast", "cast"),
            whose(who, you)
        ),
        Tally::InstantsAndSorceriesCast => format!(
            "{who}{} an instant or sorcery spell {when}",
            has_done(you, span, "cast", "cast")
        ),
        Tally::SpellsCastMatching(_) => format!(
            "{who}{} one of those spells {when}",
            has_done(you, span, "cast", "cast")
        ),
        Tally::CardsDrawn => {
            format!(
                "{who}{} a card {when}",
                has_done(you, span, "drew", "drawn")
            )
        }
        Tally::AttackersDeclared => format!("{who} attacked {when}"),
        Tally::LifeLost => format!("{who} lost life {when}"),
        Tally::LifeGained => format!("{who} gained life {when}"),
        Tally::DamageSources => format!("a source {who} controlled dealt damage {when}"),
        Tally::EnergyPaidOrLost => {
            let paid = has_done(you, span, "paid or lost", "paid or lost");
            format!("{who}{paid} {{E}} {when}")
        }
        Tally::CountersRemoved(kind) => format!(
            "{} was removed from a permanent {who} controlled {when}",
            with_article(&format!("{} counter", kind.name()))
        ),
        Tally::CreaturesAttacked if who == "a player" => format!("a creature attacked {when}"),
        Tally::CreaturesAttacked => format!("a creature {who} controlled attacked {when}"),
        // `Ctx::put_into_exile` words it by its players.
        Tally::CardsPutIntoExile => format!("a card was put into exile {when}"),
        Tally::ZoneMoves(_) => {
            format!("a card was put into {} graveyard {when}", whose(who, you))
        }
        Tally::CreaturesDied if who == "a player" => format!("a creature died {when}"),
        Tally::CreaturesDied => {
            format!("a creature died under {} control {when}", whose(who, you))
        }
        Tally::Descended => format!("{who} descended {when}"),
        Tally::Crimes if you && span == Span::ThisTurn => {
            format!("you've committed a crime {when}")
        }
        Tally::Crimes => format!("{who} committed a crime {when}"),
        Tally::DilemmasFaced => format!("{who} faced a dilemma {when}"),
        Tally::TokensCreated => format!("{who} created a token {when}"),
        Tally::SpellsCastManaValue | Tally::GreatestCastManaValue(_) => format!(
            "{who}{} a spell with mana value 1 or greater {when}",
            has_done(you, span, "cast", "cast")
        ),
        Tally::PermanentsLeft => {
            let whose = whose(who, you);
            format!("a permanent left the battlefield under {whose} control {when}")
        }
        Tally::NonlandsLeft => {
            let whose = whose(who, you);
            format!("a nonland permanent left the battlefield under {whose} control {when}")
        }
        Tally::SpellsWarped => format!("{who} warped a spell {when}"),
        Tally::CardsLeftGraveyard => {
            format!("a card left {} graveyard {when}", whose(who, you))
        }
        Tally::CardsDiscarded => format!("{who} discarded a card {when}"),
        Tally::ExhaustActivations => format!("{who} activated an exhaust ability {when}"),
        Tally::PlaneswalkerLoyaltyActivations => {
            format!("{who} activated a loyalty ability of a planeswalker {when}")
        }
        Tally::CreaturesExiled => {
            let whose = whose(who, you);
            format!("a creature was exiled under {whose} control {when}")
        }
        Tally::CreaturesLeft => {
            let whose = whose(who, you);
            format!("a creature left the battlefield under {whose} control {when}")
        }
        Tally::LandsEntered | Tally::CreaturesEntered | Tally::ArtifactsEntered => {
            let whose = whose(who, you);
            let what = entered_noun(tally);
            let article = if matches!(tally, Tally::ArtifactsEntered) {
                "an"
            } else {
                "a"
            };
            format!("{article} {what} entered the battlefield under {whose} control {when}")
        }
        Tally::SearchedLibrary => format!("{who} searched {} library {when}", their(you)),
        Tally::NoncreatureDestroyedByOpponent => format!(
            "a noncreature permanent under {} control was destroyed {when} by a spell or ability an opponent controlled",
            whose(who, you)
        ),
        Tally::CreatureSpellCounteredByOpponent => format!(
            "a creature spell {who} cast {when} was countered by a spell or ability an opponent controlled"
        ),
        Tally::OpponentsAttacked => format!("{who} attacked an opponent {when}"),
        Tally::DistinctCreaturesDealtDamageTo => format!(
            "{who}{} dealt damage by a creature {when}",
            has_done(you, span, "was", "been")
        ),
        Tally::EnteredMatching(_) => format!(
            "a permanent entered under {} control {when}",
            whose(who, you)
        ),
        Tally::DealtDamage => format!("{who} was dealt damage {when}"),
        Tally::DamageTaken => format!(
            "{who} {} dealt damage {when}",
            if you { "were" } else { "was" }
        ),
        Tally::PutCounterOnCreature(kind) => {
            let put = has_done(you, span, "put", "put");
            format!(
                "{who}{put} one or more {} counters on a creature {when}",
                kind.name()
            )
        }
        Tally::PlusOnePlacedOnOwnCreatures => {
            let put = has_done(you, span, "put", "put");
            let whose = whose(who, you);
            format!(
                "{who}{put} one or more +1/+1 counters on a creature under {whose} control {when}"
            )
        }
        Tally::CountersPutOnYourPermanents(kind) => {
            let counter = kind.map_or_else(
                || "counter".to_owned(),
                |kind| format!("{} counter", kind.name()),
            );
            format!(
                "{} was put on a permanent under {} control {when}",
                with_article(&counter),
                whose(who, you)
            )
        }
        Tally::CombatDamageTaken if you && span == Span::SinceYourLastTurn => {
            format!("you've been dealt combat damage {when}")
        }
        Tally::CombatDamageTaken => format!(
            "{who} {} dealt combat damage {when}",
            if you { "were" } else { "was" }
        ),
        Tally::NoncombatDamageTaken => format!(
            "{who} {} dealt noncombat damage {when}",
            if you { "were" } else { "was" }
        ),
        Tally::NoncombatDamage(color) => format!(
            "a {} source {who} controlled dealt noncombat damage {when}",
            mana_color(color)
        ),
        Tally::PlayedFromElsewhere => format!(
            "{who} played a land or cast a spell {when} from anywhere other than {} hand",
            if you { "your" } else { "their" }
        ),
        Tally::PlayedFromExile => format!("{who} played a card from exile {when}"),
        Tally::Surveiled if you && span == Span::ThisTurn => {
            format!("you've surveilled {when}")
        }
        Tally::Surveiled => format!("{who} surveilled {when}"),
        Tally::Scried if you && span == Span::ThisTurn => format!("you've scried {when}"),
        Tally::Scried => format!("{who} scried {when}"),
        Tally::ManaSpentOnSpells => format!("{who} spent mana to cast spells {when}"),
        Tally::PermanentsSacrificed => format!("{who} sacrificed a permanent {when}"),
        Tally::SacrificedMatching(_) => format!("{who} sacrificed one of those permanents {when}"),
    }
}

/// The words after "you haven't" for the tallies that Oracle text says so of, as long as `span`
/// goes on; the others say "you didn't" ([`base_verb`]).
fn not_done_yet(tally: Tally, span: Span) -> Option<&'static str> {
    if span == Span::SinceYourLastTurn {
        return (tally == Tally::CombatDamageTaken).then_some("been dealt combat damage");
    }
    if span != Span::ThisTurn {
        return None;
    }
    if tally == Tally::ExhaustActivations {
        Some("activated an exhaust ability")
    } else if tally == Tally::SpellsCastFromHand {
        Some("cast a spell from your hand")
    } else {
        None
    }
}

/// The verb after "you didn't": "gain life", "descend", "cast a spell".
const fn base_verb(tally: Tally) -> Option<&'static str> {
    Some(match tally {
        Tally::SpellsCast | Tally::SpellCardTypes => "cast a spell",
        Tally::SpellsCastFromHand => "cast a spell from hand",
        Tally::InstantsAndSorceriesCast => "cast an instant or sorcery spell",
        Tally::CardsDrawn => "draw a card",
        Tally::AttackersDeclared => "attack with a creature",
        Tally::OpponentsAttacked => "attack an opponent",
        Tally::LifeLost => "lose life",
        Tally::LifeGained => "gain life",
        Tally::Descended => "descend",
        Tally::Crimes => "commit a crime",
        Tally::DilemmasFaced => "face a dilemma",
        Tally::TokensCreated => "create a token",
        Tally::SpellsCastManaValue => "cast a spell with mana value 1 or greater",
        Tally::ManaSpentOnSpells => "spend mana to cast spells",
        Tally::PermanentsSacrificed => "sacrifice a permanent",
        Tally::PlayedFromElsewhere => "play a land or cast a spell from anywhere other than a hand",
        Tally::PlayedFromExile => "play a card from exile",
        Tally::Surveiled => "surveil",
        Tally::Scried => "scry",
        Tally::CardsDiscarded => "discard a card",
        Tally::ExhaustActivations => "activate an exhaust ability",
        Tally::PlaneswalkerLoyaltyActivations => "activate a loyalty ability of a planeswalker",
        Tally::SpellsWarped => "warp a spell",
        Tally::EnergyPaidOrLost => "pay or lose {E}",
        Tally::CreaturesDied
        | Tally::CreaturesExiled
        | Tally::CreaturesLeft
        | Tally::CardsPutIntoExile
        | Tally::PermanentsLeft
        | Tally::NonlandsLeft
        | Tally::DealtDamage
        | Tally::CombatDamageTaken
        | Tally::NoncombatDamageTaken
        | Tally::CountersPutOnYourPermanents(_)
        | Tally::DamageTaken
        | Tally::PutCounterOnCreature(_)
        | Tally::PlusOnePlacedOnOwnCreatures
        | Tally::NoncombatDamage(_)
        | Tally::CardsLeftGraveyard
        | Tally::LandsEntered
        | Tally::ArtifactsEntered
        | Tally::CreaturesEntered
        | Tally::EnteredMatching(_)
        | Tally::DamageSources
        | Tally::CreaturesAttacked
        | Tally::ZoneMoves(_)
        | Tally::CountersRemoved(_)
        | Tally::SearchedLibrary
        | Tally::NoncreatureDestroyedByOpponent
        | Tally::CreatureSpellCounteredByOpponent
        | Tally::DistinctCreaturesDealtDamageTo
        | Tally::SacrificedMatching(_)
        | Tally::GreatestCastManaValue(_)
        | Tally::SpellsCastMatching(_) => return None,
    })
}

/// "You've scried or surveilled this turn": two flags of one player's turn, whose sentences `each`
/// holds, share their first and last words.
pub(super) fn scried_or_surveilled(conditions: &[Condition], each: &[String]) -> Option<String> {
    let did = |condition: &Condition| {
        matches!(
            condition,
            Condition::Compare(
                Amount::Tally(_, Tally::Scried | Tally::Surveiled, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1)
            )
        )
    };
    let ([_, _], [first, second]) = (conditions, each) else {
        return None;
    };
    let second = second.strip_prefix("you've ")?;
    (conditions.iter().all(did)).then_some(())?;
    Some(format!("{} or {second}", first.strip_suffix(" this turn")?))
}

/// What a tally of permanents that entered the battlefield counts: "land", "artifact" or
/// "creature".
const fn entered_noun(tally: Tally) -> &'static str {
    if matches!(tally, Tally::LandsEntered) {
        "land"
    } else if matches!(tally, Tally::ArtifactsEntered) {
        "artifact"
    } else {
        "creature"
    }
}

/// "Your", or "their" of a player just named: "an opponent searched their library".
const fn their(you: bool) -> &'static str {
    if you { "your" } else { "their" }
}

/// "Your", or "[who]'s", before "control".
fn whose(who: &str, you: bool) -> String {
    if you {
        "your".to_owned()
    } else {
        format!("{who}'s")
    }
}
