//! A clause about a player and an instruction carried out on objects or cards, which the
//! other clauses are written with.

use super::super::Ctx;
use super::{prefix, subject_of};
use crate::effect::{Amount, ChoiceEffect, Effect, Objects, Players, Span, Tally};
use crate::filter::Filter;
use crate::ids::TurnStep;
use crate::trigger::TriggerEvent;

impl Ctx {
    /// A clause about `player`: "draw a card" for you, "you may draw a card" after a "may",
    /// "each opponent loses 2 life" for another player. Within `rest`, a player's things are
    /// "your" or "their" things when they are the subject's.
    pub(in crate::render) fn clause(
        &mut self,
        player: Players,
        (base, third): (&str, &str),
        rest: impl FnOnce(&mut Ctx) -> String,
    ) -> String {
        let may = std::mem::take(&mut self.may);
        let continued = std::mem::take(&mut self.continued);
        let state_you = std::mem::take(&mut self.state_you);
        // "Two target players each draw a card", where the targets are first named, and "you
        // and target opponent each create a Treasure token".
        let several = matches!(
            player,
            Players::YouAndTarget(_)
                | Players::YouAndChosen
                | Players::YouAndThatPlayer
                | Players::YouAndDefendingPlayer
                | Players::YouAndAttacked
                | Players::YouAnd(_)
        ) || matches!(player, Players::Target(n)
                if self.target_is_plural(n) && self.mentioned.get(n.index()) == Some(&false));
        let subject = (player != Players::You).then(|| self.player(player));
        self.other_subject |= subject.is_some();
        let saved = self.subject.replace(player);
        let rest = rest(self);
        self.subject = saved;
        let rest = if rest.is_empty() {
            rest
        } else {
            format!(" {rest}")
        };
        // "They" of a gift (see CR 702.174d) or of a villainous choice (see CR 701.55a) takes the
        // plural verb: "they draw a card".
        let third = if subject.as_deref() == Some("they") {
            base
        } else {
            third
        };
        match (subject, may) {
            // "You and those players each draw a card, then discard a card at random."
            (Some(_), false) if continued && several => format!("{base}{rest}"),
            (Some(_), false) if continued => format!("{third}{rest}"),
            (None, false) if (state_you || self.names_you()) && !continued => {
                format!("you {base}{rest}")
            }
            (None, false) => format!("{base}{rest}"),
            (None, true) => format!("you may {base}{rest}"),
            (Some(who), false) if several => format!("{who} each {base}{rest}"),
            (Some(who), false) => format!("{who} {third}{rest}"),
            (Some(who), true) => format!("{who} may {base}{rest}"),
        }
    }

    /// A clause that says "you" where another would say nothing: "you gain 2 life", "you
    /// win the game", as Oracle text words these.
    pub(in crate::render) fn stated(
        &mut self,
        player: Players,
        verb: (&str, &str),
        rest: impl FnOnce(&mut Ctx) -> String,
    ) -> String {
        let plain = player == Players::You
            && !self.may
            && !self.continued
            && !self.state_you
            && !self.names_you();
        let clause = self.clause(player, verb, rest);
        if plain {
            format!("you {clause}")
        } else {
            clause
        }
    }

    /// "Each player shuffles ...": the players as the subject of each clause about one of
    /// them, or "for each opponent, ..." when the clauses are about someone else.
    pub(in crate::render) fn for_each_player(
        &mut self,
        players: Players,
        effect: &Effect,
    ) -> Vec<String> {
        // "Each player returns to the battlefield all cards they own exiled with it" (Parallax
        // Wave, Parallax Tide): each player's own cards among those exiled with this permanent
        // return, as the card says it, rather than as one group "under their owners' control".
        if players == Players::EachPlayer
            && let Effect::ReturnToBattlefield(Objects::Matching(
                Objects::ExiledWithThis,
                Filter::Owned(Players::You),
            )) = effect
        {
            return vec![
                "each player returns to the battlefield all cards they own exiled with it"
                    .to_owned(),
            ];
        }
        // "Each opponent faces a villainous choice — ...".
        if let &Effect::Choice(ChoiceEffect::OneOfBy {
            player: Players::ThatPlayer,
            effects,
            villainous: true,
        }) = effect
        {
            return vec![self.chooses_one(players, effects, true)];
        }
        if subject_of(effect) == Some(Players::ThatPlayer) {
            let saved = self.group.replace(players);
            let clauses = self.effect(effect);
            self.group = saved;
            return clauses;
        }
        let each = match players {
            Players::EachOpponent => "opponent".to_owned(),
            Players::EachPlayer => "player".to_owned(),
            // "For each opponent who can't", not "for each each opponent who can't".
            Players::Unable
            | Players::OpponentsUnable
            | Players::Who(..)
            | Players::WithNumber(crate::effect::NumberRank::Chose(_)) => {
                self.player(players).replacen("each ", "", 1)
            }
            other @ (Players::You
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
            | Players::EachOther(_)) => self.player(other),
        };
        let mut clauses = self.effect(effect);
        // "For each opponent who can't, you draw a card", where "you" is not the one spoken of.
        if matches!(players, Players::Unable | Players::OpponentsUnable)
            && subject_of(effect) == Some(Players::You)
        {
            prefix(&mut clauses, "you ");
        }
        prefix(&mut clauses, &format!("for each {each}, "));
        clauses
    }

    /// "Draw two cards", or "draw two additional cards" in an ability that triggers at the
    /// beginning of a draw step, beside the draw the turn-based action makes.
    pub(in crate::render) fn draw(&mut self, player: Players, count: Amount) -> String {
        if count == Amount::ThatMany
            && let Some(from) = self.counted_exile.take()
        {
            return Self::draw_for_exiled(from);
        }
        if let Amount::Count(Objects::Sacrificed) = count
            && let Some(kind) = self.sacrificed.take()
        {
            let draw = self.clause(player, ("draw", "draws"), |_| "a card".to_owned());
            return format!("for each {kind} sacrificed this way, {draw}");
        }
        let additional = self
            .trigger
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::Step(TurnStep::Draw)));
        // "Draw a card, then draw an additional card for each quest counter on ~": a later
        // draw of the ability, counted as any other is.
        let later = self.drew_this_way
            && (self.wording).is_some_and(|wording| wording.draws_additional_cards());
        // "Whenever an opponent draws their second card each turn, you draw two cards." After
        // "if you do", which has said who acts, it is "draw a card" again (Mind's Eye).
        self.state_you |= !self.after_if_you_do
            && self.trigger.is_some_and(|trigger| {
                matches!(trigger.event, TriggerEvent::Draws(_))
                    && trigger.whose == Players::EachOpponent
                    // "If one or more of them entered from exile ..., you draw a card."
                    || matches!(trigger.event, TriggerEvent::EntersFromOrCastFrom(_))
            });
        self.state_you |= self.opponent_attacks();
        if !additional {
            let plural = self.plural;
            let clause = self.cards(player, ("draw", "draws"), count);
            if player == Players::You {
                self.drew_this_way = true;
            }
            // "You draw cards equal to its power and you gain life equal to its toughness": the
            // object that sets the number of cards stays what "its" means, not the cards drawn.
            if count == Amount::Power(Objects::Those) {
                self.plural = plural;
            }
            return if later {
                clause.replacen("a card", "an additional card", 1)
            } else {
                clause
            };
        }
        self.discarded = None;
        self.those_named = None;
        let clause = self.clause(player, ("draw", "draws"), |c| {
            if matches!(count, Amount::Fixed(1)) {
                "an additional card".to_owned()
            } else {
                c.count_of(count, "additional card", "additional cards")
            }
        });
        self.plural = !matches!(count, Amount::Fixed(1));
        clause
    }

    /// The verb for the clause being written: `base` for you or after "may", `third`
    /// otherwise.
    pub(in crate::render) fn verb<'a>(&self, base: &'a str, third: &'a str) -> &'a str {
        match self.subject {
            // "They" of a gift (see CR 702.174d) takes the plural verb: "they draw a card".
            Some(Players::You | Players::GiftRecipient) | None => base,
            Some(_) => third,
        }
    }

    /// "Destroy target creature", an instruction you carry out on objects, with `rest` after
    /// them. What it acted on is what "it" or "them" means next.
    pub(in crate::render) fn acts(
        &mut self,
        verb: (&str, &str),
        objects: Objects,
        rest: &str,
    ) -> String {
        // What this instruction acts on is what "those" means next, not a discarded card.
        self.discarded = None;
        self.those_named = None;
        let lead = self.per_lead(objects);
        // One for each player is said of one at a time: "into its owner's library".
        let every_other = matches!(objects, Objects::Other(Objects::All { .. }));
        let plural = lead.is_empty() && (every_other || self.is_plural(objects));
        let clause = self.clause(Players::You, verb, |c| {
            format!("{}{rest}", c.moved(objects))
        });
        self.plural = plural;
        format!("{lead}{clause}")
    }

    /// "Draw two cards", "target player mills two cards".
    pub(in crate::render) fn cards(
        &mut self,
        player: Players,
        verb: (&str, &str),
        count: Amount,
    ) -> String {
        self.discarded = None;
        self.those_named = None;
        let clause = self.clause(player, verb, |c| {
            // "Draw a card for each creature that died this turn."
            if count == Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn) {
                "a card for each creature that died this turn".to_owned()
            } else if count == Amount::Times(2, &Amount::Carried) {
                "twice that many cards".to_owned()
            } else {
                c.count_of(count, "card", "cards")
            }
        });
        self.plural = !matches!(count, Amount::Fixed(1));
        clause
    }
}
