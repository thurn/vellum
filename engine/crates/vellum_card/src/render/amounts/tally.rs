//! Turn tallies as amounts ([`Amount::Tally`]): "the amount of life you gained this turn", "the
//! number of spells you cast this turn", "the number of creatures that died this turn".

use crate::effect::{Players, Span, Tally};

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::mana_color;

impl Ctx {
    /// "The number of [creatures] that entered the battlefield under [players'] control [when]".
    fn entered_amount(&mut self, what: &str, players: Players, when: &str) -> String {
        let whose = self.possessive(players);
        format!("the number of {what} that entered the battlefield under {whose} control {when}")
    }

    /// "The number of [tally] [players] [span]", the sum over the players: the life they
    /// gained or lost, the spells they cast, the cards they drew, the creatures that died.
    pub(in crate::render) fn tally_amount(
        &mut self,
        players: Players,
        tally: Tally,
        span: Span,
    ) -> String {
        let when = span_words(span);
        let every = players == Players::EachPlayer;
        let you = players == Players::You;
        let who = self.player(players);
        match tally {
            Tally::SpellsCast => {
                let cast = has_done(you, span, "cast", "cast");
                format!("the number of spells {who}{cast} {when}")
            }
            Tally::SpellsCastFromHand => {
                let cast = has_done(you, span, "cast", "cast");
                let whose = self.possessive(players);
                format!("the number of spells {who}{cast} from {whose} hand {when}")
            }
            Tally::SpellsCastMatching(filter) => {
                let spells = self.noun(*filter, Kind::Spell).some_of_each(Kind::Spell);
                // The player an ability triggered on has been named: "they've cast".
                let cast = if players == Players::ThatPlayer && span == Span::ThisTurn {
                    "they've cast".to_owned()
                } else {
                    format!("{who}{}", has_done(you, span, "cast", "cast"))
                };
                format!("the number of {spells} {cast} {when}")
            }
            Tally::CardsDrawn => {
                let drew = has_done(you, span, "drew", "drawn");
                format!("the number of cards {who}{drew} {when}")
            }
            Tally::AttackersDeclared => {
                format!("the number of creatures {who} attacked with {when}")
            }
            Tally::LifeLost => format!("the amount of life {who} lost {when}"),
            Tally::LifeGained => format!("the amount of life {who} gained {when}"),
            Tally::CombatDamageTaken => {
                format!("the amount of combat damage {who} was dealt {when}")
            }
            Tally::NoncombatDamage(color) => format!(
                "the amount of noncombat damage {} sources {who} controlled dealt {when}",
                mana_color(color)
            ),
            Tally::CreaturesDied if every => format!("the number of creatures that died {when}"),
            Tally::CreaturesDied => {
                format!("the number of creatures {who} controlled that died {when}")
            }
            Tally::Descended => format!("the number of times {who} descended {when}"),
            Tally::Crimes => format!("the number of crimes {who} committed {when}"),
            // A flag kind is a number only in a comparison with 0 or 1, which `check` keeps to
            // conditions (`render::conditions::tally`).
            Tally::PermanentsLeft => format!(
                "the number of permanents that left the battlefield under {} control {when}",
                self.possessive(players)
            ),
            Tally::NonlandsLeft => format!(
                "the number of nonland permanents that left the battlefield under {} control {when}",
                self.possessive(players)
            ),
            Tally::SpellsWarped => format!("the number of spells {who} warped {when}"),
            Tally::DealtDamage => format!("the number of times {who} was dealt damage {when}"),
            Tally::PlayedFromElsewhere => format!(
                "the number of cards {who} played {when} from anywhere other than {} hand",
                self.possessive(players)
            ),
            Tally::ManaSpentOnSpells => {
                format!("the amount of mana {who} spent to cast spells {when}")
            }
            Tally::PermanentsSacrificed if players == Players::You => {
                format!("the number of permanents you've sacrificed {when}")
            }
            Tally::PermanentsSacrificed => {
                let sacrificed = has_done(you, span, "sacrificed", "sacrificed");
                format!("the number of permanents {who}{sacrificed} {when}")
            }
            Tally::CardsLeftGraveyard => format!(
                "the number of cards that left {} graveyard {when}",
                self.possessive(players)
            ),
            Tally::CreaturesExiled => {
                let whose = if players == Players::EachOpponent {
                    "your opponents'".to_owned()
                } else {
                    self.possessive(players)
                };
                format!("the number of creatures that were exiled under {whose} control {when}")
            }
            Tally::CreaturesLeft => format!(
                "the number of creatures that left the battlefield under {} control {when}",
                self.possessive(players)
            ),
            Tally::CardsDiscarded => format!("the number of cards {who} discarded {when}"),
            Tally::ExhaustActivations => {
                format!("the number of exhaust abilities {who} activated {when}")
            }
            Tally::CreaturesEntered => self.entered_amount("creatures", players, when),
            Tally::ArtifactsEntered => self.entered_amount("artifacts", players, when),
            Tally::LandsEntered => self.entered_amount("lands", players, when),
            Tally::EnteredMatching(filter) => format!(
                "the number of {} that entered the battlefield under {} control {when}",
                self.noun(*filter, Kind::Permanent)
                    .some_of_each(Kind::Permanent),
                self.possessive(players)
            ),
        }
    }
}

/// The verb after a player for a tally, with the space or "'ve" before it: "you've drawn" of
/// this turn, which is still going on, and "you drew" or "that player drew" otherwise.
pub(in crate::render) fn has_done(you: bool, span: Span, past: &str, participle: &str) -> String {
    if you && span == Span::ThisTurn {
        format!("'ve {participle}")
    } else {
        format!(" {past}")
    }
}

/// "This turn", "last turn", "this game".
pub(in crate::render) const fn span_words(span: Span) -> &'static str {
    match span {
        Span::ThisTurn => "this turn",
        Span::LastTurn => "last turn",
        Span::ThisGame => "this game",
    }
}
