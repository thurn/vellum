//! The checks of one ability, run over a [`Scope`]: its instructions, targets, conditions and
//! the objects they name.

use crate::{DamageInstruction, TurnEffect};
mod conditions;
mod filters;
mod objects;
mod permitted;

pub(in crate::check) use filters::{BANDED_ELSEWHERE, FOUND_BY_A_RESOLUTION};

use super::movement::may_sacrifice;
use super::{
    Behavior, Branches, Checked, Condition, Cost, CostPart, Effect, Filter, LayerSpec, Malformed,
    Modification, Moved, Objects, Scope, SpecIx, TargetKind, Those, admits_everywhere, both,
    flanking, trigger, valid_rule,
};
use crate::{Players, StatValue};

impl Scope<'_> {
    pub(super) const fn ability(self) -> Checked {
        if let Err(error) = both(
            both(
                both(
                    trigger::check(self.ability),
                    trigger::mana_ability_with_x(self.ability),
                ),
                both(
                    mana_cost(self.ability),
                    super::generic_x(self.ability.cost().mana, self.ability.cost().parts()),
                ),
            ),
            both(
                super::targets_filter::trigger_subject(self.ability),
                super::chosen_costs::x_from_cost(self.face, self.ability),
            ),
        ) {
            return Err(error);
        }
        if let Err(error) = super::costs::compares_no_amount(self.ability.cost().parts()) {
            return Err(error);
        }
        if self.ability.is_echo()
            && let Err(error) = super::costs::echo_cost(self.ability.cost())
        {
            return Err(error);
        }
        if !valid_rule(self.ability.rule()) {
            return Err(Malformed::Rules);
        }
        if let Some(amount) = self.ability.cost_reduction()
            && let Err(error) = self.amount(amount)
        {
            return Err(error);
        }
        if self.ability.reduces_for_all_targets()
            && !super::costs::takes_fixed_permanents(self.ability)
        {
            return Err(Malformed::NotYet(
                "a cost reduced if every target is of one kind, for targets that aren't a fixed number of permanents",
            ));
        }
        // A colored reduction beyond the printed symbols takes generic mana, which an X that is
        // still to be announced would hide.
        if let Some(reduction) = self.ability.mana_reduction() {
            if self.ability.cost().mana.x > 0 || reduction.mana.x > 0 {
                return Err(Malformed::ReducedX);
            }
            if let Err(error) = self.condition(&reduction.condition) {
                return Err(error);
            }
        }
        if let Some(modal) = self.ability.modes() {
            return both(self.modal(modal), self.around_modes());
        }
        let condition = match self.ability.condition() {
            Some(condition) => Scope {
                for_a_player: false,
                for_an_object: false,
                for_a_recipient: false,
                in_saved_count: false,
                vote_options: 0,
                voted_for: crate::effect::VotedFor::Nothing,
                part: super::Part::Condition,
                ..self
            }
            .condition(condition),
            None => Ok(()),
        };
        let condition = match self.ability.limit_amount() {
            Some(amount) => both(condition, self.amount(amount)),
            None => condition,
        };
        let layer = match self.ability.layer() {
            Some(layer) => both(
                super::elsewhere::layer(self.ability, self.face, layer),
                self.layer(layer),
            ),
            None => Ok(()),
        };
        let body = match self.ability.body() {
            Behavior::Data(effect) => match (Scope {
                nothing_ran: self.ability.trigger().is_some(),
                ..self
            })
            .effect(effect)
            {
                Ok(_) => Ok(()),
                Err(malformed) => Err(malformed),
            },
            Behavior::Custom(_) => Ok(()),
        };
        let copy = self.rewrite();
        both(
            both(both(condition, self.ability_targets()), both(layer, body)),
            both(copy, self.rule_filter()),
        )
    }

    /// Whether each target that is an ability on the stack has no filter but whose it is,
    /// "target activated or triggered ability you control": what any other filter says is
    /// about objects and players, and no rule reads it of an ability. A spec that may also be
    /// a spell reads its filter of spells alone, as "noncreature spell" does.
    pub(super) const fn ability_targets(self) -> Checked {
        let targets = self.ability.targets();
        let scope = Scope {
            part: super::Part::Targets,
            ..self
        };
        let mut i = 0;
        while i < targets.len() {
            if targets[i].required() > targets[i].count
                || (targets[i].kind.abilities().is_some()
                    && !matches!(
                        targets[i].kind,
                        TargetKind::SpellOrTriggeredAbility | TargetKind::SpellOrAbility
                    )
                    && !of_abilities(targets[i].filter))
                || super::movement::misrestricted(targets, i)
            {
                return Err(Malformed::Target);
            }
            if let Some(kind) = targets[i].if_paid
                && let Err(malformed) = self.condition(&Condition::Paid(kind))
            {
                return Err(malformed);
            }
            if let Some(kind) = targets[i].unless_paid
                && let Err(malformed) = self.condition(&Condition::Paid(kind))
            {
                return Err(malformed);
            }
            if (targets[i].other_than_that
                || !matches!(targets[i].types_of_that, crate::TypesOfThat::Any))
                && let Err(malformed) = self.objects(&Objects::TriggeredOn)
            {
                return Err(malformed);
            }
            let filter = if matches!(targets[i].kind, TargetKind::Player)
                && matches!(
                    targets[i].filter,
                    Filter::DealtDamageByThisThisTurn
                        | Filter::Whose(
                            Players::DealtCombatDamageByThisThisTurn
                                | Players::LostLifeThisTurn
                                | Players::AttackedThisTurn
                                | Players::Who(
                                    Players::EachOpponent,
                                    Condition::DamageHistory(crate::PlayerDamage::ByThis),
                                )
                        )
                ) {
                Ok(())
            } else if matches!(
                targets[i].kind,
                TargetKind::Spell | TargetKind::SpellOrAbility
            ) {
                scope.spell_filter(&targets[i].filter)
            } else {
                scope.target_filter(&targets[i].filter)
            };
            if let Err(malformed) = filter {
                return Err(malformed);
            }
            if let Some(amount) = targets[i].filter.reads_amount()
                && !self.bounds_targets(amount)
            {
                return Err(Malformed::StatValue(StatValue::Amount(amount)));
            }
            i += 1;
        }
        Ok(())
    }

    pub(super) const fn layer(self, layer: &LayerSpec) -> Checked {
        let self_static = layer.is_off_battlefield_self_static();
        let condition = match &layer.condition {
            Some(condition) => self.condition(condition),
            None => Ok(()),
        };
        let mut modifications = if layer.modifications.is_empty() {
            Err(Malformed::NoModification)
        } else {
            flanking::grant(self.face, layer.modifications)
        };
        let mut i = 0;
        while i < layer.modifications.len() {
            let modification = &layer.modifications[i];
            if self_static
                && !matches!(
                    modification,
                    Modification::AddTypes(_)
                        | Modification::AddSubtypeWord(_)
                        | Modification::AddEveryCreatureType
                        | Modification::AddEveryNonbasicLandType
                        | Modification::CopyCreatureTypesFrom(_)
                        | Modification::StickerAbilities(_)
                        | Modification::GrantOthers
                        | Modification::AddColorWords(_)
                        | Modification::SetBasePt(..)
                )
            {
                return Err(Malformed::OffBattlefieldSelfStatic);
            }
            // An ability lost by its place on the face, and a name set, are checked against the
            // face and the layer.
            let checked = if let Modification::LoseAbility(ability) = modification {
                self.loses(layer, *ability)
            } else if let Modification::SetName(name) = modification {
                super::modifications::names(layer, name)
            } else if let Modification::AllNames(cards) = modification {
                super::modifications::all_names(layer, cards)
            } else if modification.names() {
                super::modifications::last_chosen_name(layer, modification)
            } else if let Modification::CopyEntryChoice = modification {
                super::modifications::copies_choice(layer)
            } else if let Modification::FullTextOfGraveyardTop { card, with } = modification {
                super::modifications::full_text(self.face, layer, card, *with)
            } else if let Modification::ReadColorWordsAsChosen = modification {
                super::modifications::reads_words_as_chosen(layer)
            } else {
                self.static_modification(layer, modification)
            };
            modifications = both(modifications, checked);
            i += 1;
        }
        both(self.affected(layer), both(condition, modifications))
    }

    /// The objects a static ability affects.
    const fn affected(self, layer: &LayerSpec) -> Checked {
        match &layer.affected {
            Objects::Everywhere(filter) => {
                if admits_everywhere(layer) && self.gives_spells_where_they_are(layer, filter) {
                    self.filter(filter)
                } else {
                    Err(Malformed::Everywhere)
                }
            }
            affected @ (Objects::This
            | Objects::Target(_)
            | Objects::AttachedTo
            | Objects::AttachedToOf(_)
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::AllButLibraryBottom { .. }
            | Objects::TopOfYourGraveyard(_)
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BandedWith(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Paid(_)
            | Objects::Other(_)) => self.objects(affected),
        }
    }

    /// Instructions in the order written (CR 608.2c): each is read after what those before
    /// it moved, and what they have moved by the end is the answer.
    pub(super) const fn effects(self, effects: &[Effect]) -> Result<Moved, Malformed> {
        let mut scope = self;
        let mut i = 0;
        while i < effects.len() {
            if matches!(
                effects[i],
                Effect::Keyword(crate::KeywordEffect::CombatOnly(_))
            ) && !(i > 0 && adds_combat(&effects[i - 1]))
            {
                return Err(Malformed::NotYet(
                    "`KeywordEffect::CombatOnly` anywhere but right after the instruction that adds the combat phase",
                ));
            }
            match scope.effect(&effects[i]) {
                Ok(moved) => {
                    scope = Scope {
                        moved,
                        those: Those::after(&effects[i]),
                        nothing_ran: false,
                        ..scope
                    }
                }
                Err(malformed) => return Err(malformed),
            }
            i += 1;
        }
        Ok(scope.moved)
    }

    /// A results table: what whichever row (or `zero_or_less`) runs may have moved, with what
    /// was moved before it.
    pub(super) const fn table(
        self,
        zero_or_less: &[Effect],
        rows: &[crate::DieResult],
    ) -> Result<Moved, Malformed> {
        let mut moved = match self.effects(zero_or_less) {
            Ok(z) => self.moved.or(z),
            Err(malformed) => return Err(malformed),
        };
        let mut row = 0;
        while row < rows.len() {
            match self.effects(rows[row].effect) {
                Ok(row_moved) => moved = moved.or(row_moved),
                Err(malformed) => return Err(malformed),
            }
            row += 1;
        }
        Ok(moved)
    }

    /// What is done about coins flipped, each part read after what was moved before the flips
    /// because the outcome it follows is a number of flips, of no object.
    const fn flips(self, outcomes: [&Effect; 3]) -> Result<Moved, Malformed> {
        let mut moved = self.moved;
        let mut i = 0;
        while i < outcomes.len() {
            match self.effect(outcomes[i]) {
                Ok(one) => moved = moved.or(one),
                Err(malformed) => return Err(malformed),
            }
            i += 1;
        }
        Ok(moved)
    }

    /// The instructions of a choice of one, each read after what was moved before the choice.
    /// The answer is what any one of them may have moved.
    const fn one_of(self, effects: &[Effect]) -> Result<Moved, Malformed> {
        let mut moved = self.moved;
        let mut i = 0;
        while i < effects.len() {
            match self.effect(&effects[i]) {
                Ok(one) => moved = moved.or(one),
                Err(malformed) => return Err(malformed),
            }
            i += 1;
        }
        Ok(moved)
    }

    /// An instruction: itself, and then the instructions it holds. What it may have moved
    /// by its end, with what was moved before it.
    pub(super) const fn effect(self, effect: &Effect) -> Result<Moved, Malformed> {
        // Only a list, a condition and "you may" leave what they hold as the first thing to
        // run. Anything else may count something before what it holds reads it, as a die
        // roll, a choice that holds its own list, does.
        let nothing_ran = self.nothing_ran
            && match effect.branches() {
                Branches::Sequence(_) => !matches!(effect, Effect::Choice(_)),
                Branches::If { .. } | Branches::May(_) | Branches::Single => true,
                Branches::OneOf(_)
                | Branches::Unless(..)
                | Branches::ForEachPlayer(_)
                | Branches::FirstWilling(..)
                | Branches::ForEachObject(_)
                | Branches::Repeat { .. }
                | Branches::Within(_)
                | Branches::Table(..)
                | Branches::Flips(_) => false,
            };
        let held = Scope {
            nothing_ran,
            ..self
        }
        .held(effect);
        match held {
            Ok(moved) if may_sacrifice(effect) => Ok(moved.or(Moved::SACRIFICED)),
            held => held,
        }
    }

    const fn held(self, effect: &Effect) -> Result<Moved, Malformed> {
        // What each player picks among may name them as "that player".
        let own = Scope {
            for_a_recipient: matches!(
                effect,
                Effect::Damage(DamageInstruction::DealDamageToEach { .. })
            ),
            for_a_player: self.for_a_player
                || matches!(
                    effect,
                    Effect::Choice(crate::ChoiceEffect::Joint(
                        crate::JointChoice::CollectEach { .. }
                    ))
                ),
            ..self
        };
        if let Err(malformed) = own.instruction(effect) {
            return Err(malformed);
        }
        if let Err(malformed) = super::one_at_a_time::check(effect) {
            return Err(malformed);
        }
        match effect.branches() {
            // Each instruction names the player chosen for it as "that player".
            Branches::Sequence(effects)
                if matches!(
                    effect,
                    Effect::Choice(crate::ChoiceEffect::Joint(
                        crate::JointChoice::DistinctPlayers(_)
                    ))
                ) =>
            {
                Scope {
                    for_a_player: true,
                    ..self
                }
                .effects(effects)
            }
            Branches::Sequence(effects) => self.effects(effects),
            Branches::OneOf(effects) => self.one_of(effects),
            Branches::If {
                condition,
                then,
                otherwise,
            } => {
                if let Err(malformed) = self.condition(condition) {
                    return Err(malformed);
                }
                let then = match self.effect(then) {
                    Ok(moved) => moved,
                    Err(malformed) => return Err(malformed),
                };
                match otherwise {
                    Some(otherwise) => match self.effect(otherwise) {
                        Ok(moved) => Ok(then.or(moved)),
                        Err(malformed) => Err(malformed),
                    },
                    None => Ok(then),
                }
            }
            Branches::Within(body) if matches!(effect, Effect::WithSavedCount(..)) => Scope {
                in_saved_count: true,
                ..self
            }
            .effect(body),
            Branches::Within(body) if let Some(options) = effect.votes_among() => Scope {
                vote_options: options,
                ..self
            }
            .effect(body),
            Branches::Within(body)
                if !matches!(effect.votes_for(), crate::effect::VotedFor::Nothing) =>
            {
                Scope {
                    voted_for: effect.votes_for(),
                    ..self
                }
                .effect(body)
            }
            Branches::May(effect) | Branches::Within(effect) => self.effect(effect),
            Branches::Unless(body, cost) => {
                let checked = if let Some((_, chosen)) = cost.sacrifice_or_life() {
                    self.battlefield_filter(&chosen.filter)
                } else if let (Effect::Unless { .. }, Some(chosen)) =
                    (effect, cost.sacrifices_total_power())
                {
                    self.battlefield_filter(&chosen.filter)
                } else if let (Effect::Unless { .. }, [crate::CostPart::DiscardAtRandom(1..)]) =
                    (effect, cost.parts())
                    && super::costs::no_mana(cost)
                {
                    Ok(())
                } else if let (Effect::Unless { .. }, Some(_)) = (effect, cost.life_or_mana()) {
                    Ok(())
                } else if let (Effect::Unless { .. }, [crate::CostPart::ManaForEach(_, amount)]) =
                    (effect, cost.parts())
                    && super::costs::no_mana(cost)
                {
                    self.amount(amount)
                } else if let (Effect::Unless { .. }, [crate::CostPart::Life(1..)]) =
                    (effect, cost.parts())
                    && cost.mana.x == 0
                {
                    // "Unless its controller pays {1} and 1 life": paid together (see CR
                    // 118.12a). A cumulative upkeep's life and mana are never both.
                    super::snow::as_it_resolves(cost)
                } else {
                    self.resolution_cost(cost)
                };
                if let Err(malformed) = checked {
                    return Err(malformed);
                }
                self.effect(body)
            }
            // Read a second time after what one player's turn at it moved, as the next
            // player's is.
            Branches::FirstWilling(accept, decline) => {
                let each = Scope {
                    for_a_player: true,
                    ..self
                };
                match each.effect(accept) {
                    // Of what accepting did, only a sacrifice is followed.
                    Ok(accepted) if accepted.has_sacrificed() => Scope {
                        moved: self.moved.or(Moved::SACRIFICED),
                        ..self
                    }
                    .effect(decline),
                    Ok(_) => self.effect(decline),
                    Err(malformed) => Err(malformed),
                }
            }
            Branches::ForEachPlayer(effect) => {
                let each = Scope {
                    for_a_player: true,
                    ..self
                };
                match each.effect(effect) {
                    Ok(moved) => Scope { moved, ..each }.effect(effect),
                    Err(malformed) => Err(malformed),
                }
            }
            // Read a second time after what the turn at it of one object moved, as the next
            // object's is.
            Branches::ForEachObject(effect) => {
                let each = Scope {
                    for_an_object: true,
                    ..self
                };
                match each.effect(effect) {
                    Ok(moved) => Scope { moved, ..each }.effect(effect),
                    Err(malformed) => Err(malformed),
                }
            }
            // Each pass after the first, and the condition read after a pass, see what the
            // pass before moved.
            Branches::Repeat {
                body,
                condition,
                action,
                times,
            } => {
                if let Some(times) = times
                    && let Err(malformed) = self.amount(times)
                {
                    return Err(malformed);
                }
                let mut after = match self.effect(body) {
                    Ok(moved) => Scope { moved, ..self },
                    Err(malformed) => return Err(malformed),
                };
                if let Some(condition) = condition
                    && let Err(malformed) = after.condition(condition)
                {
                    return Err(malformed);
                }
                if let Some(action) = action {
                    match after.effect(action) {
                        Ok(moved) => after.moved = moved,
                        Err(malformed) => return Err(malformed),
                    }
                    match after.effect(body) {
                        Ok(moved) => after.moved = moved,
                        Err(malformed) => return Err(malformed),
                    }
                    if let Some(condition) = condition
                        && let Err(malformed) = after.condition(condition)
                    {
                        return Err(malformed);
                    }
                    after.effect(action)
                } else {
                    after.effect(body)
                }
            }
            // Each row is read after the roll and what the instructions before it moved, and
            // the answer is what any one of them may have moved.
            Branches::Table(zero_or_less, rows) => {
                let moved = self.moved.after(effect);
                Scope { moved, ..self }.table(zero_or_less, rows)
            }
            // What is done for each vote an opponent received names them as "that player".
            Branches::Flips([opponent, you, _])
                if matches!(
                    effect,
                    Effect::Choice(crate::ChoiceEffect::SecretPlayerVote { .. })
                ) =>
            {
                let each = Scope {
                    for_a_player: true,
                    ..self
                };
                match each.effect(opponent) {
                    Ok(moved) => match (Scope { moved, ..each }.effect(opponent)) {
                        Ok(moved) => Scope { moved, ..self }.effect(you),
                        Err(malformed) => Err(malformed),
                    },
                    Err(malformed) => Err(malformed),
                }
            }
            // Both are done, the second after what the first moved.
            Branches::Flips([first, other, _])
                if matches!(
                    effect,
                    Effect::Choice(crate::ChoiceEffect::AssignPair { .. })
                ) =>
            {
                match self.effect(first) {
                    Ok(moved) => Scope { moved, ..self }.effect(other),
                    Err(malformed) => Err(malformed),
                }
            }
            Branches::Flips(outcomes) => self.flips(outcomes),
            Branches::Single => Ok(self.moved.after(effect)),
        }
    }

    /// The kind of thing the ability's `target`th target is, if it has one.
    pub(super) const fn target(self, target: SpecIx) -> Option<TargetKind> {
        let targets = if super::prevention::deals_to_spells_target(self.ability) {
            super::prevention::spells_targets(self.face)
        } else {
            self.ability.targets()
        };
        if target.index() < targets.len() {
            Some(targets[target.index()].kind)
        } else {
            None
        }
    }
}

/// Whether a mana ability's cost moves no card from a library (see CR 605.1a): it mills
/// ([`Malformed::MillingManaAbility`]).
const fn mana_cost(ability: &crate::Ability) -> Checked {
    if matches!(ability.kind(), crate::AbilityKind::Mana) && mills(ability.cost()) {
        Err(Malformed::MillingManaAbility)
    } else {
        Ok(())
    }
}

/// Whether `cost` has a [`CostPart::Mill`] or a [`CostPart::ExileTop`]. [`Cost::mills`] is not for
/// a `const fn`.
const fn mills(cost: &Cost) -> bool {
    let parts = cost.parts();
    let mut i = 0;
    while i < parts.len() {
        if let CostPart::Mill(_) | CostPart::ExileTop(_) = parts[i] {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether a spec that targets only abilities may have this filter: whose they are, what card
/// types their source has ("from an enchantment source"), that it is colorless ("from a colorless
/// source"), or several of these.
const fn of_abilities(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        let mut i = 0;
        while i < parts.len() {
            if !of_one_ability_quality(parts[i]) {
                return false;
            }
            i += 1;
        }
        true
    } else {
        matches!(filter, Filter::Any) || of_one_ability_quality(filter)
    }
}

/// Whose an ability is, or what card types or supertypes its source has or lacks, or that its
/// source is colorless or not a commander.
const fn of_one_ability_quality(filter: Filter) -> bool {
    matches!(
        filter,
        Filter::Whose(Players::You | Players::EachOpponent)
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Colorless
            | Filter::Not(&Filter::Commander | &Filter::Types(_))
    )
}

/// Whether `effect` adds phases to the turn of which the first is a combat phase.
const fn adds_combat(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Turn(TurnEffect::AdditionalPhases {
            phases: [crate::TurnPhase::Combat, ..],
            ..
        })
    )
}
