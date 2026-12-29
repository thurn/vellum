//! The checks of one ability, run over a [`Scope`]: its instructions, targets, conditions and
//! the objects they name.

mod filters;
mod objects;
mod permitted;

pub(in crate::check) use filters::FOUND_BY_A_RESOLUTION;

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
                trigger::check(self.ability),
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
        if self.ability.is_echo()
            && let Err(error) = super::costs::may_pay_cost(self.ability.cost())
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
                in_saved_count: false,
                vote_options: 0,
                part: super::Part::Condition,
                ..self
            }
            .condition(condition),
            None => Ok(()),
        };
        let layer = match self.ability.layer() {
            Some(layer) => both(
                super::elsewhere::layer(self.ability, self.face, layer),
                self.layer(layer),
            ),
            None => Ok(()),
        };
        let body = match self.ability.body() {
            Behavior::Data(effect) => match self.effect(effect) {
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
            if (targets[i].other_than_that || targets[i].shares_card_type_with_that)
                && let Err(malformed) = self.objects(&Objects::TriggeredOn)
            {
                return Err(malformed);
            }
            let filter = if matches!(targets[i].kind, TargetKind::Player)
                && matches!(
                    targets[i].filter,
                    Filter::DealtDamageByThisThisTurn
                        | Filter::Whose(
                            Players::DealtCombatDamageByThisThisTurn | Players::LostLifeThisTurn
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
            } else if let Modification::CopyEntryChoice = modification {
                super::modifications::copies_choice(layer)
            } else if let Modification::ReadColorWordsAsChosen = modification {
                super::modifications::reads_words_as_chosen(layer)
            } else {
                self.modification(modification)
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
            | Objects::Each
            | Objects::LastOfThose
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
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
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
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
            match scope.effect(&effects[i]) {
                Ok(moved) => {
                    scope = Scope {
                        moved,
                        those: Those::after(&effects[i]),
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
    #[allow(
        clippy::too_many_lines,
        reason = "one arm per way of holding instructions"
    )]
    pub(super) const fn effect(self, effect: &Effect) -> Result<Moved, Malformed> {
        if let Err(malformed) = self.instruction(effect) {
            return Err(malformed);
        }
        if let Err(malformed) = super::one_at_a_time::players(effect) {
            return Err(malformed);
        }
        match effect.branches() {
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
            Branches::May(effect) | Branches::Within(effect) => self.effect(effect),
            Branches::Unless(effect, cost) => {
                let checked = match cost.sacrifice_or_life() {
                    Some((_, chosen)) => self.battlefield_filter(&chosen.filter),
                    None => self.resolution_cost(cost),
                };
                if let Err(malformed) = checked {
                    return Err(malformed);
                }
                self.effect(effect)
            }
            // Read a second time after what one player's turn at it moved, as the next
            // player's is.
            Branches::FirstWilling(accept, decline) => {
                let each = Scope {
                    for_a_player: true,
                    ..self
                };
                match each.effect(accept) {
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
            // Each row is read after what the instructions before the roll moved, and the
            // answer is what any one of them may have moved.
            Branches::Table(zero_or_less, rows) => self.table(zero_or_less, rows),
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

    pub(super) const fn conditions(self, conditions: &[Condition]) -> Checked {
        let mut i = 0;
        while i < conditions.len() {
            if let Err(malformed) = self.condition(&conditions[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }

    #[allow(clippy::too_many_lines, reason = "one arm per condition")]
    pub(super) const fn condition(self, condition: &Condition) -> Checked {
        if let Err(malformed) = self.status_of_those(condition) {
            return Err(malformed);
        }
        match condition {
            Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::CastAnotherOfThisName
            | Condition::EchoDue
            | Condition::CameUnderControlThisTurn
            | Condition::HasAnotherActivatedAbility
            | Condition::TributeNotPaid
            | Condition::MeldPair(_)
            | Condition::Paid(_)
            | Condition::SpentMana(_)
            | Condition::ActivationSpentFrom(_)
            | Condition::SpentSnowMana
            | Condition::SpentSnowManaOfSpellsColor
                if self.casting() =>
            {
                Err(Malformed::CastCondition)
            }
            Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::EchoDue
            | Condition::PlayedLandThisTurn
            | Condition::CameUnderControlThisTurn
            | Condition::HasAnotherActivatedAbility
            | Condition::TributeNotPaid
                if matches!(self.source, super::Source::None) =>
            {
                Err(Malformed::NeedsSource)
            }
            Condition::CastAnotherOfThisName
                if !matches!(self.ability.kind(), crate::AbilityKind::Spell) =>
            {
                Err(Malformed::NotYet(
                    "Condition::CastAnotherOfThisName of no spell",
                ))
            }
            Condition::CycledThisNameAtLeast(n) if *n > Condition::CYCLES_COUNTED => {
                Err(Malformed::NotYet(
                    "Condition::CycledThisNameAtLeast of more than Condition::CYCLES_COUNTED",
                ))
            }
            Condition::Did
            | Condition::DidEach
            | Condition::PowerBecameThisWay(_)
            | Condition::DealtDamageToPlayer
            | Condition::WonFlip
            | Condition::WonClash
            | Condition::RolledAtLeast(_)
            | Condition::SpentMana(_)
            | Condition::ItIs(_)
            | Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::CastAnotherOfThisName
            | Condition::EchoDue
            | Condition::PlayedLandThisTurn
            | Condition::CameUnderControlThisTurn
            | Condition::HasAnotherActivatedAbility
            | Condition::TributeNotPaid
            | Condition::IsExtraTurn
            | Condition::FirstOfTurn(crate::TurnStep::BeginningOfCombat | crate::TurnStep::End)
            | Condition::During { turn: None, .. } => Ok(()),
            Condition::UnattachedFrom(filter)
                if matches!(self.ability.kind(), crate::AbilityKind::Activated) =>
            {
                self.filter(filter)
            }
            Condition::UnattachedFrom(_) => Err(Malformed::NotYet(
                "Condition::UnattachedFrom outside an activated ability",
            )),
            Condition::ActivationSpentFrom(_) | Condition::ReturnedLandHadNonbasicType
                if matches!(self.ability.kind(), crate::AbilityKind::Activated) =>
            {
                Ok(())
            }
            Condition::ReturnedLandHadNonbasicType => Err(Malformed::NotYet(
                "Condition::ReturnedLandHadNonbasicType outside an activated ability",
            )),
            Condition::SpentSnowMana
                if matches!(self.ability.kind(), crate::AbilityKind::Spell)
                    || self.ability.triggers_as_this_enters() =>
            {
                Ok(())
            }
            Condition::SpentSnowMana => Err(Malformed::NotYet(
                "Condition::SpentSnowMana outside the object's own spell or enters ability",
            )),
            // The payment asks which spells the trigger is about, of a face, before the spell is
            // on the stack.
            Condition::SpentSnowManaOfSpellsColor
                if matches!(
                    self.ability.trigger(),
                    Some(crate::Trigger {
                        event: crate::TriggerEvent::Casts,
                        subject: crate::Subject::A(crate::Filter::Any | crate::Filter::Types(_)),
                        whose: crate::Players::You,
                        ..
                    })
                ) =>
            {
                Ok(())
            }
            Condition::SpentSnowManaOfSpellsColor => Err(Malformed::NotYet(
                "Condition::SpentSnowManaOfSpellsColor outside a \"whenever you cast a [card type] \
                 spell\" trigger",
            )),
            Condition::ActivationSpentFrom(_) => Err(Malformed::NotYet(
                "Condition::ActivationSpentFrom outside an activated ability",
            )),
            Condition::FirstOfTurn(_) => Err(Malformed::NotYet(
                "the first of a turn's steps other than a combat phase or an end step",
            )),
            Condition::During {
                turn: Some(players),
                ..
            }
            | Condition::DrewInDrawStep(players)
            | Condition::HadNoCardsInHandAtTurnStart(players)
            | Condition::BentAll(players)
            | Condition::FaceDownPlay(players)
            | Condition::DealtExcessDamage(players)
            | Condition::BeenAttackedThisStep(players)
            | Condition::AttackedYouLastTurn(players)
            | Condition::AttackedYouThisCombat(players)
            | Condition::HigherLifeThanAnotherOpponent(players)
            | Condition::TurnOf(players)
            | Condition::StartingPlayer(players)
            | Condition::Holds(players, _)
            | Condition::RingTempted { players, .. }
            | Condition::TurnsBegun(players, ..)
            | Condition::BegunExtraTurnThisGame(players)
            | Condition::CompletedDungeon(players)
            | Condition::CompletedDungeonNamed(players, _)
            | Condition::CastSpellOfColor(players, _)
            | Condition::CastSpellThisTurn(players, _)
            | Condition::AttackedWith(players, _)
            | Condition::AttackedWithThisCombat(players, _)
            | Condition::AttackedWithTotalPower(players, _)
            | Condition::AttackedWithThis(players)
            | Condition::DealtCombatDamageBy { players, .. }
            | Condition::DealtCombatDamageWith { players, .. } => self.players(players),
            Condition::IsPlayer(who, among) => both(self.players(who), self.players(among)),
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                both(self.players(attacker), self.players(defender))
            }
            Condition::EnteredThisTurnUnder {
                players, filter, ..
            }
            | Condition::EnteredLastTurnUnder {
                players, filter, ..
            }
            | Condition::AttackedWithAtLeast(players, filter, _)
            | Condition::PutCounterOnThisTurn(players, filter)
            | Condition::SacrificedThisTurn(players, filter) => self.history(players, filter),
            // Asked of the ability's source, and noted with no source for the filter to name.
            Condition::CrewedThisTurnBy(filter) => both(
                self.objects(&Objects::This),
                self.history(&crate::Players::You, filter),
            ),
            Condition::DealtCombatDamageWithTypeOfThis => self.objects(&Objects::This),
            Condition::DealtCombatDamageByThis(players) => self.dealt_by_this(players),
            Condition::FirstCastThisTurn { filters, .. } => self.first_cast(filters),
            Condition::CastAnother(filter) => self.cast_another(filter),
            Condition::AsCast(condition) => self.as_cast(condition),
            // The evoke cost that the face gives the spell of the permanent it grants evoke to.
            Condition::Paid(crate::CastingKind::Evoke)
                if self.granted
                    && self.ability.is_evoke()
                    && super::given_evoke::gives(self.face) =>
            {
                Ok(())
            }
            // The offspring cost that the face gives the spell of the permanent it grants
            // offspring to.
            Condition::Paid(crate::CastingKind::Offspring)
                if self.granted
                    && self.ability.is_offspring()
                    && super::given_evoke::gives_offspring(self.face) =>
            {
                Ok(())
            }
            Condition::Paid(kind) => self.paid(*kind),
            Condition::Compare(left, comparison, right) => self.compared(left, *comparison, right),
            Condition::Is(Objects::Paid(_) | Objects::DestroyedBySpell, filter) => {
                super::costs::paid_kind(filter)
            }
            // "If that spell targets only this creature", of the spell a cast trigger is about.
            Condition::Is(Objects::TriggeredOn, Filter::Targets { what, .. }) => {
                self.cast_spell_targets(what)
            }
            // Kept of a moved target too: see `Known` in `vellum_rules`.
            Condition::Is(objects, Filter::DealtDamageThisTurn | Filter::Attacking) => {
                self.objects(objects)
            }
            // Asked again once this has left, of the player its trigger recorded.
            Condition::Is(
                Objects::This,
                filter @ Filter::AttackingPlayer(crate::Players::MostLife),
            ) if matches!(self.ability.trigger(), Some(trigger)
                if trigger.records_defending_player()) =>
            {
                self.set_filter(filter)
            }
            Condition::Is(objects, filter) | Condition::CardIs(objects, filter) => both(
                self.unmoved(objects),
                both(self.objects(objects), self.filter(filter)),
            ),
            Condition::EnteredThisTurn(objects)
            | Condition::WasCastWith(objects, _)
            | Condition::Token(objects)
            | Condition::OnBattlefield(objects)
            | Condition::Cast(objects)
            | Condition::CastFrom(objects, _)
            | Condition::YouDiscarded(objects)
            | Condition::Monstrous(objects)
            | Condition::AttackingBattle(objects)
            | Condition::AttackingAlone(objects)
            | Condition::AttackedOrBlockedThisCombat(objects)
            | Condition::AttackedAlongside(objects, _)
            | Condition::AttackedBattleThisTurn(objects)
            | Condition::DealtCombatDamageToCreatureThisTurn(objects)
            | Condition::DamagedAnotherCreatureThisTurn(objects)
            | Condition::ColoredManaSymbolsAtLeast(objects, _)
            | Condition::HasSingleTarget(objects)
            | Condition::Paired(objects)
            | Condition::PairedWithSoulbond(objects)
            | Condition::Renowned(objects) => both(self.unmoved(objects), self.objects(objects)),
            Condition::EnteredOrCastFromYour(_) => both(
                trigger::entered_or_cast(self.ability),
                self.objects(&Objects::TriggeredOn),
            ),
            Condition::ChoseOtherRingBearer => trigger::chose_other_ring_bearer(self.ability),
            Condition::ActivationCostHasX => trigger::activation_cost_has_x(self.ability),
            Condition::ActivationCostHasTap => trigger::activation_cost_has_tap(self.ability),
            Condition::RemovedLoyaltyAtLeast(_) => super::loyalty::removed(self.ability),
            Condition::ExploitedByThis => trigger::exploited_by_this(self.ability),
            Condition::EnteredWithThisAbility => trigger::entered_with_this_ability(self.ability),
            Condition::FirstCountersThisTurn(o) => {
                both(trigger::first_counters(self.ability, o), self.objects(o))
            }
            Condition::FirstTimeTappedThisTurn(o) => both(
                super::this_turn::first_tap(self.ability, o),
                self.objects(o),
            ),
            Condition::FirstCountersOfKindThisTurn(o, kind) => both(
                trigger::first_counters_of_kind(self.ability, o, *kind),
                self.objects(o),
            ),
            Condition::ReceivedCounterThisTurn(o) => self.received_counter(o),
            Condition::PutCounterThisTurn(who, what, kind) => self.put_counter(who, what, *kind),
            Condition::PlayerCastSameNameThisTurn(players, objects) => {
                super::both(self.players(players), self.objects(objects))
            }
            // A moved object is read where it went (CR 701.17c) or as it last was (CR 608.2h).
            Condition::StrictlyGreatestPower(o)
            | Condition::HasChosenName(o)
            | Condition::WasControlledBy(o, _)
            | Condition::AnyWasControlledBy(o, _)
            | Condition::ShareCardType(o)
            | Condition::AllShareCardType(o)
            | Condition::ShareColor(o)
            | Condition::SameColors(o) => self.objects(o),
            Condition::ShareNameAtLeast { among, .. } => self.objects(among),
            Condition::MeldPair(partner) => self.filter(partner),
            Condition::ExiledMatching(filter) => super::costs::paid_kind(filter),
            Condition::Not(condition) => self.condition(condition),
            Condition::All(conditions) | Condition::Any(conditions) => self.conditions(conditions),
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
/// types their source has ("from an enchantment source"), or both.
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

/// Whose an ability is, or what card types its source has.
const fn of_one_ability_quality(filter: Filter) -> bool {
    matches!(
        filter,
        Filter::Whose(Players::You | Players::EachOpponent) | Filter::Types(_)
    )
}
