//! Templates for an ability that an instruction makes to trigger later: a delayed triggered
//! ability with a stated duration, and a reflexive one.

use super::Ctx;
use crate::continuous::Duration;
use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::index::AbilityIx;
use crate::trigger::TriggerEvent;

impl Ctx {
    /// A delayed triggered ability with a stated duration ([`Effect::GrantTrigger`](crate::effect::Effect::GrantTrigger)), its
    /// duration first: "until your next turn, whenever a creature attacks you or a
    /// planeswalker you control, it gets -1/-0 until end of turn" (CR 603.7b).
    ///
    /// One about a `player` chooses them first: "choose target opponent. Whenever a creature you
    /// control deals combat damage to that player this turn, ...".
    pub(super) fn grant_trigger(
        &mut self,
        ability: AbilityIx,
        player: Option<Players>,
    ) -> Vec<String> {
        if let Some(player) = player
            && let Some(clauses) = self.grant_until_their_next_turn(ability, player)
        {
            return clauses;
        }
        let mut clauses = self.granted_trigger(ability);
        if let Some(player) = player
            && self.waits_for_a_cast(ability)
            && let Some(first) = clauses.first_mut()
        {
            // "When each opponent next casts a spell": an ability for each of them.
            let each = matches!(player, Players::EachOpponent | Players::EachPlayer);
            let who = if each {
                self.player(player)
            } else {
                "that player".to_owned()
            };
            *first = first.replacen(
                "whenever that player casts ",
                &format!("when {who} next casts "),
                1,
            );
            if each {
                return clauses;
            }
        }
        // "Choose an opponent. At the beginning of that player's next end step, ...": the
        // instruction before chose them.
        if let Some(player) =
            player.filter(|player| !matches!(player, Players::Chosen | Players::ThatPlayer))
        {
            clauses.insert(0, format!("choose {}", self.player(player)));
        }
        clauses
    }

    /// Whether the face's `ability` waits for the next spell that a player casts.
    fn waits_for_a_cast(&self, ability: AbilityIx) -> bool {
        (self.face)
            .and_then(|face| face.abilities.get(ability.index())?.trigger())
            .is_some_and(|t| t.event == TriggerEvent::Casts && t.until.is_none())
    }

    /// [`Ctx::grant_trigger`] without the player it is about.
    #[expect(clippy::too_many_lines, reason = "one arm per duration lead")]
    fn granted_trigger(&mut self, ability: AbilityIx) -> Vec<String> {
        let granted = self
            .face
            .and_then(|face| face.abilities.get(ability.index()));
        let Some(granted) = granted else {
            return vec!["[delayed ability]".to_owned()];
        };
        let mut clauses = self.delayed(granted);
        let Some(trigger) = granted.trigger() else {
            return clauses;
        };
        // A permanent's ability that makes one for the turn says so first: "Until end of turn,
        // whenever you cast a black spell, put a +1/+1 counter on this creature."
        let from_a_permanent =
            (self.ability).is_some_and(|ability| ability.kind() != crate::AbilityKind::Spell);
        let from_activated =
            (self.ability).is_some_and(|ability| ability.kind() == crate::AbilityKind::Activated);
        let batch_to_that_player = from_activated && is_batch_to_that_player(trigger, granted);
        if from_a_permanent
            && trigger.until == Some(Duration::EndOfTurn)
            && (matches!(trigger.event, TriggerEvent::Dies) || batch_to_that_player)
            && let Some(first) = clauses.first_mut()
        {
            prepend_until_end_of_turn(first, batch_to_that_player);
            return clauses;
        }
        let lead = match (trigger.until, trigger.event) {
            // These events already include "this turn".
            (
                Some(Duration::EndOfTurn),
                TriggerEvent::CombatDamageBatch
                | TriggerEvent::Attacks
                | TriggerEvent::Blocks { .. }
                | TriggerEvent::Step(_)
                | TriggerEvent::GainsLife
                | TriggerEvent::GainsLifeFromSpell(_)
                | TriggerEvent::PutIntoGraveyard { .. }
                | TriggerEvent::PutIntoGraveyardFrom(_)
                | TriggerEvent::Enters
                | TriggerEvent::Leaves
                | TriggerEvent::Casts
                | TriggerEvent::CastsFrom(_)
                | TriggerEvent::CastUsingTeamwork
                | TriggerEvent::CastsOrCopies
                | TriggerEvent::Copies
                | TriggerEvent::PlayerAttacks(_)
                | TriggerEvent::DealsDamage { .. },
            )
            // And these "this combat".
            | (
                Some(Duration::EndOfCombat),
                TriggerEvent::AttacksAndIsntBlocked | TriggerEvent::BlocksOrBecomesBlocked { .. },
            )
            | (Some(Duration::Indefinite) | None, _) => return clauses,
            (Some(Duration::EndOfTurn), _) => "until end of turn".to_owned(),
            (Some(Duration::UntilYourNextTurn), _) => "until your next turn".to_owned(),
            (Some(Duration::UntilYourNextEndStep), _) => "until your next end step".to_owned(),
            (Some(Duration::UntilYourNextUpkeep), _) => "until your next upkeep".to_owned(),
            (Some(Duration::UntilEndOfYourNextUpkeep), _) => {
                "until the end of your next upkeep".to_owned()
            }
            (Some(Duration::EndOfNextTurn), _) => "this turn and next turn".to_owned(),
            (Some(Duration::UntilTheirNextUntapStep(_)), _) => {
                "until its controller's next untap step".to_owned()
            }
            (Some(Duration::UntilNextEndStep), _) => "until the next end step".to_owned(),
            (Some(Duration::EndOfYourNextTurn), _) => "until the end of your next turn".to_owned(),
            (Some(Duration::EndOfTheirNextTurn), _) => {
                "until the end of their next turn".to_owned()
            }
            (Some(Duration::UntilTheirNextEndStep), _) => {
                "until that player's next end step".to_owned()
            }
            (Some(Duration::UntilTheirNextTurn(_)), _) => {
                "until that player's next turn".to_owned()
            }
            (Some(Duration::ThroughNextCombat(whose)), _) => {
                super::words::through_next_combat(*whose)
            }
            (Some(Duration::DuringTheirNextTurn), _) => "during that player's next turn".to_owned(),
            (Some(Duration::WhileSameController), _) => {
                "for as long as they control it".to_owned()
            }
            (Some(Duration::WhileControlled), _) => {
                "until you lose control of the spell or the permanent it becomes".to_owned()
            }
            (Some(Duration::WhileAttached), _) => "until it becomes unattached".to_owned(),
            (Some(Duration::ControllersNextCombat), _) => {
                "during its controller's next combat phase".to_owned()
            }
            (Some(Duration::EndOfCombat), _) => "until end of combat".to_owned(),
            (Some(Duration::ThatCombat), _) => "that combat".to_owned(),
            (Some(Duration::UntilTurnedFaceDown), _) => {
                format!("until {} is turned face down", self.this)
            }
            (Some(Duration::UntilAnotherExiledWithThis), _) => {
                format!("until you exile another card with {}", self.this)
            }
            (Some(Duration::UntilThisCardCastFromExile), _) => {
                format!("until {} is cast from exile", self.this)
            }
            (Some(Duration::WhileAffectedHas(kind)), _) => super::words::while_it_has(kind, "it"),
            (Some(Duration::WhileSourceTappedAnd(_)), _) => {
                super::while_it_has::while_tapped_and_weaker(&self.this)
            }
            (Some(Duration::WhileAffectedMatches(filter)), _) => {
                super::while_it_has::while_it_is(filter, "it")
            }
            (Some(lasts @ (Duration::WhileAffectedTapped | Duration::WhileMonarch(_))), _) => {
                super::words::duration_suffix(lasts, &self.this)[1..].to_owned()
            }
            (Some(Duration::WhileAnyCarriedExiled), _) => {
                "for as long as any of those cards remain exiled".to_owned()
            }
            (Some(Duration::WhilePlayerHas(kind)), _) => {
                format!(
                    "for as long as they have {} counter",
                    super::words::with_article(kind.name())
                )
            }
            (Some(Duration::WhileTapped(_)), _) => {
                "for as long as that creature remains tapped".to_owned()
            }
            (Some(Duration::WhileAttachedToIt(attachment)), _) => {
                super::while_attached::kept_by(*attachment, &self.this)
            }
            (Some(Duration::WhileSource(bound)), _) => {
                super::words::source_bound(bound, &self.this)
            }
            (
                Some(
                    lasts @ (Duration::UntilPlayerCasts(_)
                    | Duration::EndOfTurnOrRolled(_)
                    | Duration::WhileFirstCarriedRemains
                    | Duration::WhileTopOfLibrary),
                ),
                _,
            ) => {
                super::while_it_has::waiting_words(lasts)
            }
        };
        match clauses.first_mut() {
            Some(first) => *first = format!("{lead}, {}", super::words::uncapitalized(first)),
            None => clauses.push(lead),
        }
        clauses
    }

    /// A reflexive triggered ability made in the middle of an effect ([`Effect::Reflexive`](crate::effect::Effect::Reflexive)):
    /// "when a creature card is exiled this way, put a +1/+1 counter on target creature you
    /// control" (CR 603.12). The condition is about what the instruction before did, so it is
    /// written before the text turns to the reflexive ability's own targets.
    pub(super) fn reflexive(
        &mut self,
        condition: Option<Condition>,
        ability: AbilityIx,
    ) -> Vec<String> {
        self.reflexive_after(condition, ability, false)
    }

    /// [`Ctx::reflexive`], where `named` says the sentence before named the source, so the
    /// reflexive ability calls it "it", as exert's "When you do, it deals 4 damage".
    pub(super) fn reflexive_after(
        &mut self,
        condition: Option<Condition>,
        ability: AbilityIx,
        named: bool,
    ) -> Vec<String> {
        let lead = match condition {
            Some(condition) => self.reflexive_condition(condition),
            None => "you do".to_owned(),
        };
        self.reflexive_led(&lead, ability, named)
    }

    /// [`Ctx::reflexive_after`] whose condition is already worded as `lead`.
    pub(super) fn reflexive_led(
        &mut self,
        lead: &str,
        ability: AbilityIx,
        named: bool,
    ) -> Vec<String> {
        let reflexive = self
            .face
            .and_then(|face| face.abilities.get(ability.index()));
        let Some(reflexive) = reflexive else {
            return vec![format!("when {lead}, [reflexive ability]")];
        };
        let saved = (
            self.targets,
            std::mem::take(&mut self.mentioned),
            self.trigger,
            self.subject,
            self.group,
        );
        self.begin(reflexive.targets(), reflexive.trigger());
        let lead = self.trigger_condition(format!("when {lead}"), reflexive);
        if let Some(modal) = reflexive.modes() {
            let paragraph = self.modal_after(&lead, reflexive, modal);
            (
                self.targets,
                self.mentioned,
                self.trigger,
                self.subject,
                self.group,
            ) = saved;
            return vec![super::words::uncapitalized(&paragraph)];
        }
        let source_was_named = named
            || matches!(
                reflexive.condition(),
                Some(Condition::Compare(Amount::Count(Objects::Other(_)), _, _))
            );
        let next_defender = self.reflexive_defending_player
            || saved.2.is_some_and(|trigger| {
                trigger.records_defending_player() && trigger.whose == Players::EachPlayer
            });
        let saved_defender = std::mem::replace(&mut self.reflexive_defending_player, next_defender);
        let saved_this = std::mem::replace(&mut self.this_is_it, source_was_named);
        let mut clauses = self.body(reflexive.body());
        self.this_is_it = saved_this;
        self.reflexive_defending_player = saved_defender;
        (
            self.targets,
            self.mentioned,
            self.trigger,
            self.subject,
            self.group,
        ) = saved;
        match clauses.first_mut() {
            Some(first) => *first = format!("{lead}, {}", super::words::uncapitalized(first)),
            None => clauses.push(lead),
        }
        clauses
    }

    /// The condition of a reflexive ability: "a creature card is exiled this way" of what the
    /// instruction before moved, "you discard one or more nonland cards this way" of what it
    /// discarded, and otherwise the condition as it follows "if".
    fn reflexive_condition(&mut self, condition: Condition) -> String {
        let kind = super::filters::Kind::Card(None);
        if let (Condition::Is(Objects::Those, filter), Some(done)) = (condition, self.done_this_way)
        {
            let noun = self.noun(filter, kind).indefinite(kind);
            return format!("{noun} is {done} this way");
        }
        if let Condition::Compare(
            Amount::Count(Objects::Matching(Objects::Those, filter)),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
            && self.discarded.is_some()
        {
            // One card discarded is "a nonland card", and several are "one or more".
            if self.discarded == Some(false) {
                let noun = self.noun(*filter, kind).indefinite(kind);
                return format!("you discard {noun} this way");
            }
            let noun = self.noun(*filter, kind).plural(kind);
            return format!("you discard one or more {noun} this way");
        }
        // "When you discard a nonland card this way", of the one card discarded before a draw.
        if let Condition::Is(Objects::Discarded, filter) = condition {
            let noun = self.noun(filter, kind).indefinite(kind);
            return format!("you discard {noun} this way");
        }
        // "When you discard a card this way", of the one card just discarded.
        if let Condition::Compare(
            Amount::Count(Objects::Those),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
            && self.discarded == Some(false)
        {
            return "you discard a card this way".to_owned();
        }
        self.condition(condition)
    }
}

fn is_batch_to_that_player(trigger: &crate::Trigger, granted: &crate::Ability) -> bool {
    if trigger.event != TriggerEvent::CombatDamageBatch {
        return false;
    }
    let mut named = false;
    granted.walk(&mut |node| {
        named |= matches!(node, crate::Node::Players(Players::ThatPlayer));
    });
    named
}

fn prepend_until_end_of_turn(first: &mut String, batch_to_that_player: bool) {
    let mut said = first.replacen(" this turn", "", 1);
    if batch_to_that_player {
        said = said.replacen("to one or more players", "to a player", 1);
    }
    *first = format!("until end of turn, {}", super::words::uncapitalized(&said));
}

#[cfg(test)]
mod tests {
    use crate::continuous::{Duration, Modification};
    use crate::definition::{Face, card};
    use crate::effect::build::{grant_trigger, modify, that_card};
    use crate::trigger::{Subject, Trigger, TriggerEvent};
    use crate::{Ability, CardDef, Types};

    /// A delayed ability with a stated duration says its duration first, and calls the
    /// attacker it is about "it": Tamiyo, Seasoned Scholar's "+2: Until your next turn, whenever
    /// a creature attacks you or a planeswalker you control, it gets -1/-0 until end of turn."
    #[test]
    fn a_delayed_ability_with_a_duration_says_it_first() {
        static WATCH: CardDef = card(
            "Watch",
            &[Face::EMPTY.types(Types::SORCERY).abilities(&[
                Ability::spell().effect(&grant_trigger(1)),
                Ability::triggered(
                    &Trigger::of(
                        TriggerEvent::Attacks,
                        Subject::AttackingYouOrYourPlaneswalkers,
                    )
                    .until(Duration::UntilYourNextTurn),
                )
                .effect(&modify(
                    that_card(),
                    &[Modification::ModifyPt(-1, 0)],
                    Duration::EndOfTurn,
                )),
            ])],
        );
        assert_eq!(
            super::super::render(&WATCH),
            "Until your next turn, whenever a creature attacks you or a planeswalker you \
             control, it gets -1/-0 until end of turn."
        );
    }
}
