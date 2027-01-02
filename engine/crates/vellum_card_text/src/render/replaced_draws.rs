//! The words of a replacement of draws: "if you would draw a card while your library has no
//! cards in it, you win the game instead", and of how many cards are drawn.

use super::Ctx;
use super::words::{number, ordinal};
use crate::TurnStep;
use crate::ability::{Ability, Behavior};
use crate::continuous::{Draws, Duration};
use crate::effect::{Condition, Effect, Players, TurnPoint};
use vellum_card::Rewrite;

/// "During your draw step", which the draw replaced names beside itself.
const OWN_DRAW_STEP: Condition = Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Step(TurnStep::Draw),
};

impl Ctx {
    /// "If [player] would draw one or more cards, they draw that many cards plus N instead."
    pub(super) fn replaced_draw_count(
        &mut self,
        ability: &Ability,
        players: Players,
        n: u8,
    ) -> String {
        let who = self.would_draw(players);
        let draws = if players == Players::You {
            "you draw"
        } else {
            "they draw"
        };
        let n = number(n);
        let condition = ability
            .condition()
            .map_or_default(|&c| format!("as long as {}, ", self.condition(c)));
        format!(
            "{condition}if {who} would draw one or more cards, {draws} that many cards plus {n} instead"
        )
    }

    /// "If [player] would draw two or more cards, instead you and that player each draw a card."
    pub(super) fn split_draw(&mut self, players: Players) -> String {
        let who = self.would_draw(players);
        format!(
            "if {who} would draw two or more cards, instead you and that player each draw a card"
        )
    }

    /// "You draw cards from the bottom of your library rather than the top."
    pub(super) fn drawn_from_bottom(&mut self, ability: &Ability, players: Players) -> String {
        let (who, draw, whose) = match players {
            Players::You => ("you".to_owned(), "draw", "your"),
            players => (self.would_draw(players), "draws", "their"),
        };
        let condition = ability
            .condition()
            .map_or_default(|&c| format!("as long as {}, ", self.condition(c)));
        format!(
            "{condition}{who} {draw} cards from the bottom of {whose} library rather than the top"
        )
    }

    /// "If [player] would draw a card", including any restriction on which draws it replaces.
    pub(super) fn replaced_draw(
        &mut self,
        ability: &Ability,
        players: Players,
        draws: Draws,
    ) -> Vec<String> {
        let condition = ability
            .condition()
            .map_or_default(|&c| format!(" while {}", self.condition(c)));
        if draws == Draws::FromCyclingOtherNonland {
            let who = if players == Players::You {
                "you"
            } else {
                "that player"
            };
            let mut instead = self.body(ability.body());
            if let Some(first) = instead.first_mut() {
                *first = format!(
                    "if a cycling ability of another nonland card would cause {who} to draw a card{condition}, instead {first}"
                );
                return instead;
            }
        }
        if draws == Draws::FirstExceptDrawStepFirst {
            return self.replaced_first_extra_draw(ability, players, &condition);
        }
        if draws == Draws::FirstEachTurn {
            return self.replaced_first_draw(ability, players, &condition);
        }
        let card = match draws {
            Draws::Each => "a card".to_owned(),
            Draws::ExceptFirstInDrawStep => {
                let (they, their) = if players == Players::You {
                    ("you", "your")
                } else {
                    ("they", "their")
                };
                format!("a card except the first one {they} draw in each of {their} draw steps")
            }
            Draws::FirstInDrawStep => {
                let their = if players == Players::You {
                    "your"
                } else {
                    "their"
                };
                format!("{their} first card during each of {their} draw steps")
            }
            Draws::Nth(n) => {
                let their = if players == Players::You {
                    "your"
                } else {
                    "their"
                };
                format!("{their} {} card each turn", ordinal(n))
            }
            Draws::FirstTo(_)
            | Draws::FromCyclingOtherNonland
            | Draws::FirstEachTurn
            | Draws::FirstExceptDrawStepFirst => super::triggers::drawn_card(draws, players),
        };
        let who = self.would_draw(players);
        let mut instead = self.body(ability.body());
        if let Some(first) = instead.first_mut()
            && skips_own_draw(ability, players)
        {
            *first = format!(
                "if you would draw {card} during your draw step, instead you may skip that draw. \
                 If you do, {first}"
            );
            return instead;
        }
        // "As long as ..., if you would draw a card, you may instead search your library".
        if (ability.replacement()).is_some_and(|r| r.rewrite == Rewrite::MayInstead)
            && let Some(first) = instead.first_mut()
        {
            let condition = (ability.condition())
                .map_or_default(|&c| format!("as long as {}, ", self.condition(c)));
            let may = if players == Players::You {
                "you may"
            } else {
                "that player may"
            };
            *first = format!("{condition}if {who} would draw {card}, {may} instead {first}");
            return instead;
        }
        if let Some(first) = instead.first_mut() {
            // "If you would draw a card, draw two cards instead": Oracle text leaves the
            // subject out of another draw.
            let you = if first.starts_with("you ")
                || first.starts_with("that player ")
                || first.starts_with("they ")
                || (players == Players::You && first.starts_with("draw "))
            {
                ""
            } else {
                "you "
            };
            *first = format!("if {who} would draw {card}{condition}, {you}{first} instead");
            return instead;
        }
        // See [CR 614.10]: "“Skip [something]” is the same as “Instead of doing [something], do
        // nothing.”"
        //
        // [CR 614.10]: https://yawgatog.com/resources/magic-rules/#R61410
        let skip = if players == Players::You {
            "skip"
        } else {
            "that player skips"
        };
        vec![format!(
            "if {who} would draw {card}{condition}, {skip} that draw instead"
        )]
    }

    /// "The first time [player] would draw a card each turn, instead [the body]"
    /// ([`Draws::FirstEachTurn`]).
    fn replaced_first_draw(
        &mut self,
        ability: &Ability,
        players: Players,
        condition: &str,
    ) -> Vec<String> {
        let who = self.would_draw(players);
        let mut instead = self.body(ability.body());
        if instead.is_empty() {
            instead.push("skip that draw".to_owned());
        }
        instead[0] = format!(
            "the first time {who} would draw a card each turn{condition}, instead {}",
            instead[0]
        );
        instead
    }

    /// "The first time [player] would draw a card each turn except the first card they draw during
    /// each of their draw steps, [the body] instead" ([`Draws::FirstExceptDrawStepFirst`]).
    fn replaced_first_extra_draw(
        &mut self,
        ability: &Ability,
        players: Players,
        condition: &str,
    ) -> Vec<String> {
        let who = self.would_draw(players);
        let (they, their) = if players == Players::You {
            ("you", "your")
        } else {
            ("they", "their")
        };
        let mut instead = self.body(ability.body());
        if instead.is_empty() {
            instead.push("skip that draw".to_owned());
        }
        let first = &instead[0];
        let you = if first.starts_with("draw ") {
            "you "
        } else {
            ""
        };
        instead[0] = format!(
            "the first time {who} would draw a card each turn except the first card {they} draw during each of {their} draw steps{condition}, {you}{first} instead"
        );
        instead
    }

    /// "The next time they would draw a card this turn, instead they exile the top card of their
    /// library" ([`Effect::ReplaceNextDraw`]), then what follows it.
    pub(super) fn next_draw(&mut self, player: Players, instead: &Effect) -> Vec<String> {
        // "The next time you would draw a card this turn, instead look at the top X cards of your
        // library, put all but one of them on the bottom ..., then draw a card."
        if player == Players::You
            && let Effect::Sequence([Effect::Dig { .. }, Effect::Draw { .. }]) = instead
        {
            let clauses = self.effect(instead);
            let (last, first) = clauses.split_last().expect("a sequence says something");
            return vec![format!(
                "the next time you would draw a card this turn, instead {}, then {last}",
                first.join(", ")
            )];
        }
        let who = match player {
            // The player whose step the ability triggered on, named by the trigger.
            Players::ThatPlayer => "they".to_owned(),
            player => self.player(player),
        };
        if let Some(sentence) = self.own_permanent(instead) {
            return vec![format!(
                "the next time {who} would draw a card this turn, {sentence} instead"
            )];
        }
        // The player is the subject of what happens instead, and "they" from then on.
        let mut clauses: Vec<String> = (self.effect(instead).iter())
            .map(|clause| {
                (clause.replace("that player's", "their"))
                    .replace("that player ", "they ")
                    // The one card just named.
                    .replace(" play that card", " play it")
            })
            .collect();
        if let Some(first) = clauses.first_mut() {
            // "Instead put a card you own from outside the game into your hand" names nobody.
            let unnamed = matches!(
                instead,
                Effect::Keyword(crate::KeywordEffect::PutFromOutsideUnrevealed { .. })
            );
            let they = if unnamed || first.starts_with("they ") {
                ""
            } else {
                "they "
            };
            *first =
                format!("the next time {who} would draw a card this turn, instead {they}{first}");
        }
        clauses
    }

    /// "Until end of turn, if target player would draw a card, instead that player skips that draw
    /// and you draw a card" ([`Effect::ReplaceNextDraw`] of each draw), then what follows it. What
    /// another player does instead follows the draw being skipped (see CR 614.10).
    pub(super) fn each_draw(
        &mut self,
        player: Players,
        instead: &Effect,
        duration: Duration,
    ) -> Vec<String> {
        let who = self.would_draw(player);
        let lasts = self.duration_prefix(duration);
        let mut clauses = self.effect(instead);
        if let Some(first) = clauses.first_mut() {
            let does = if first.starts_with("that player ") {
                first.clone()
            } else {
                let you = if first.starts_with("draw ") {
                    "you "
                } else {
                    ""
                };
                format!("that player skips that draw and {you}{first}")
            };
            *first = format!("{lasts}if {who} would draw a card, instead {does}");
        }
        clauses
    }

    /// The player who would draw, named in the singular.
    pub(super) fn would_draw(&mut self, players: Players) -> String {
        match players {
            Players::EachPlayer => "a player".to_owned(),
            Players::EachOpponent => "an opponent".to_owned(),
            players @ (Players::You
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..)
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
            | Players::EachOther(_)) => self.player(players),
        }
    }
}

/// Whether `ability` is "If you would draw a card during your draw step, instead you may skip
/// that draw. If you do, ...": what comes of skipping is a change to the rules, so the draw is
/// skipped by name.
fn skips_own_draw(ability: &Ability, players: Players) -> bool {
    (ability.replacement()).is_some_and(|r| r.rewrite == Rewrite::MayInstead)
        && players == Players::You
        && ability.condition() == Some(&OWN_DRAW_STEP)
        && matches!(ability.body(), Behavior::Data(Effect::ChangeRule { .. }))
}
