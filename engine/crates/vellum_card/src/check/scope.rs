//! The checks of one ability, run over a [`Scope`]: its instructions, targets, conditions and
//! the objects they name.

mod filters;

use super::{
    Behavior, Branches, Checked, Condition, Cost, CostPart, Effect, Filter, LayerSpec, Malformed,
    Modification, Moved, Objects, Scope, SpecIx, TargetKind, Those, Zone, admits_everywhere, both,
    flanking, moved_by, trigger, valid_rule,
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
                super::costs::x_from_cost(self.face, self.ability),
            ),
        ) {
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
            if targets[i].other_than_that
                && let Err(malformed) = self.objects(&Objects::TriggeredOn)
            {
                return Err(malformed);
            }
            let filter = if matches!(targets[i].kind, TargetKind::Player)
                && matches!(
                    targets[i].filter,
                    Filter::Whose(Players::DealtCombatDamageByThisThisTurn)
                ) {
                Ok(())
            } else if matches!(
                targets[i].kind,
                TargetKind::Spell | TargetKind::SpellOrAbility
            ) {
                self.spell_filter(&targets[i].filter)
            } else {
                self.target_filter(&targets[i].filter)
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
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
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
    pub(super) const fn effect(self, effect: &Effect) -> Result<Moved, Malformed> {
        if let Err(malformed) = self.instruction(effect) {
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
            Branches::May(effect) | Branches::Within(effect) => self.effect(effect),
            Branches::Unless(effect, cost) => {
                if let Err(malformed) = self.resolution_cost(cost) {
                    return Err(malformed);
                }
                self.effect(effect)
            }
            // Read a second time after what one player's turn at it moved, as the next
            // player's is.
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
            Branches::Flips(outcomes) => self.flips(outcomes),
            Branches::Single => Ok(match moved_by(effect) {
                Some(objects) => self.moved.with(objects),
                None => self.moved,
            }),
        }
    }

    /// The kind of thing the ability's `target`th target is, if it has one.
    pub(super) const fn target(self, target: SpecIx) -> Option<TargetKind> {
        let targets = self.ability.targets();
        if target.index() < targets.len() {
            Some(targets[target.index()].kind)
        } else {
            None
        }
    }

    #[allow(clippy::too_many_lines)] // One exhaustive match, a line per reference.
    pub(super) const fn objects(self, objects: &Objects) -> Checked {
        match objects {
            Objects::This
            | Objects::ThisIn(_)
            | Objects::AttachedTo
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::ExiledWithThis
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
                if self.casting() =>
            {
                Err(Malformed::CastCondition)
            }
            // An activated ability keeps one object as it is activated: what gave it, or what
            // its cost took. A granted attack or damage trigger keeps what gave it (see CR 201.5a).
            Objects::Granter => {
                if (matches!(self.ability.kind(), crate::AbilityKind::Activated)
                    && !self.ability.names_paid())
                    || self.keeps_granter()
                {
                    Ok(())
                } else {
                    Err(Malformed::Granter)
                }
            }
            Objects::This
            | Objects::ThisIn(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::LastOfThose
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::Paid(_)
            | Objects::ExiledWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_) => Ok(()),
            Objects::And(one, other) => both(self.objects(one), self.objects(other)),
            Objects::Each if self.for_an_object => Ok(()),
            Objects::Each => Err(Malformed::Each),
            // The creature that attacks or deals damage is "this creature" there, and the object the trigger
            // keeps is its granter.
            // Only a spell cast "that targets only" one permanent has one to name.
            Objects::TriggeringSpellTarget => match self.ability.trigger() {
                Some(trigger) if trigger.names_one_target() => Ok(()),
                _ => Err(Malformed::TriggeredOn),
            },
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) if self.keeps_granter() => {
                Err(Malformed::TriggeredOn)
            }
            // "Whenever you discard one or more cards, ... one of them": every card discarded. A
            // group of cards leaves no room for a player, so only your own discards name them.
            Objects::TriggeredOn
                if matches!(self.ability.trigger(), Some(trigger)
                    if trigger.batched
                        && matches!(trigger.event, crate::TriggerEvent::Discards)
                        && matches!(trigger.whose, crate::Players::You)) =>
            {
                Ok(())
            }
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) => match self.ability.trigger() {
                Some(trigger)
                    if trigger.batched
                        && matches!(
                            trigger.event,
                            crate::TriggerEvent::Discards
                                | crate::TriggerEvent::BecomesTapped
                                | crate::TriggerEvent::Taps
                                | crate::TriggerEvent::DealtExcessNoncombatDamage
                                | crate::TriggerEvent::UntapsInUntapStep
                                | crate::TriggerEvent::DiesTotalingPower
                        )
                        // It is about every permanent dealt the damage.
                        || trigger.event.damages_one_or_more()
                        // It is about all the players who lost life.
                        || matches!(trigger.event, crate::TriggerEvent::LosesExactLife(_)) =>
                {
                    Err(Malformed::TriggeredOn)
                }
                Some(_) => Ok(()),
                // "And that land gains indestructible": what would have been destroyed.
                None if self.ability.replaces_destroyed() => Ok(()),
                // "That shares a card type with the cycled card": the card whose cycling
                // ability caused the draw.
                None if matches!(objects, Objects::TriggeredOn)
                    && matches!(
                        self.ability.replacement(),
                        Some(crate::Replacement {
                            replaces: crate::Replaced::Draw(
                                _,
                                crate::Draws::FromCyclingOtherNonland
                            ),
                            ..
                        })
                    ) =>
                {
                    Ok(())
                }
                None => Err(Malformed::TriggeredOn),
            },
            Objects::Carried | Objects::CarriedYouControl => {
                trigger::carried(self.ability, objects)
            }
            Objects::Target(target) => match self.target(*target) {
                None | Some(TargetKind::Player) => Err(Malformed::Target),
                Some(_) => Ok(()),
            },
            Objects::All { filter, .. } => self.set_filter(filter),
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => match zone {
                Zone::Battlefield | Zone::Library | Zone::Hand | Zone::Graveyard => {
                    both(self.players(players), self.sourced_filter(filter))
                }
                Zone::Exile
                | Zone::Stack
                | Zone::Nowhere
                | Zone::Merged
                | Zone::Outside
                | Zone::Ante
                | Zone::Command => Err(Malformed::ZoneOf),
            },
            Objects::CardsIn { players, .. }
            | Objects::DrawnThisTurn(players)
            | Objects::RevealedBy(players) => self.players(players),
            Objects::LibraryTop { players, count } | Objects::LibraryBottom { players, count } => {
                both(self.players(players), self.amount(count))
            }
            Objects::Everywhere(_) => Err(Malformed::Everywhere),
            Objects::Other(objects) | Objects::ExceptThose(objects) => self.objects(objects),
            Objects::ExceptThoseOf(objects, players) => match self.objects(objects) {
                Ok(()) => self.players(players),
                refused => refused,
            },
            Objects::Matching(objects, filter) => {
                both(self.objects(objects), self.set_filter(filter))
            }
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
            | Condition::HasAnotherActivatedAbility
            | Condition::TributeNotPaid
            | Condition::FirstOfTurn(crate::TurnStep::BeginningOfCombat | crate::TurnStep::End)
            | Condition::During { turn: None, .. } => Ok(()),
            Condition::ActivationSpentFrom(_)
                if matches!(self.ability.kind(), crate::AbilityKind::Activated) =>
            {
                Ok(())
            }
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
            | Condition::BentAll(players)
            | Condition::FaceDownPlay(players)
            | Condition::DealtExcessDamage(players)
            | Condition::BeenAttackedThisStep(players)
            | Condition::TurnOf(players)
            | Condition::StartingPlayer(players)
            | Condition::Holds(players, _)
            | Condition::RingTempted { players, .. }
            | Condition::TurnsBegun(players, ..)
            | Condition::CompletedDungeon(players)
            | Condition::CompletedDungeonNamed(players, _)
            | Condition::CastSpellOfColor(players, _)
            | Condition::CastSpellThisTurn(players, _)
            | Condition::AttackedWith(players, _)
            | Condition::AttackedWithThisCombat(players, _)
            | Condition::AttackedWithTotalPower(players, _)
            | Condition::DealtCombatDamageBy { players, .. }
            | Condition::DealtCombatDamageWith { players, .. } => self.players(players),
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                both(self.players(attacker), self.players(defender))
            }
            Condition::EnteredThisTurnUnder {
                players, filter, ..
            }
            | Condition::SacrificedThisTurn(players, filter) => self.history(players, filter),
            // Asked of the ability's source, and noted with no source for the filter to name.
            Condition::CrewedThisTurnBy(filter) => both(
                self.objects(&Objects::This),
                self.history(&crate::Players::You, filter),
            ),
            Condition::FirstCastThisTurn { filters, .. } => self.first_cast(filters),
            Condition::AsCast(condition) => self.as_cast(condition),
            Condition::Paid(kind) => self.paid(*kind),
            Condition::Compare(left, comparison, right) => self.compared(left, *comparison, right),
            Condition::Is(Objects::Paid(_) | Objects::DestroyedBySpell, filter) => {
                super::costs::paid_kind(filter)
            }
            // Kept of a moved target too: see `Known` in `vellum_rules`.
            Condition::Is(objects, Filter::DealtDamageThisTurn | Filter::Attacking) => {
                self.objects(objects)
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
            | Condition::AttackedBattleThisTurn(objects)
            | Condition::ColoredManaSymbolsAtLeast(objects, _)
            | Condition::HasSingleTarget(objects)
            | Condition::Paired(objects)
            | Condition::Renowned(objects) => both(self.unmoved(objects), self.objects(objects)),
            Condition::EnteredOrCastFromYour(_) => both(
                trigger::entered_or_cast(self.ability),
                self.objects(&Objects::TriggeredOn),
            ),
            Condition::ChoseOtherRingBearer => trigger::chose_other_ring_bearer(self.ability),
            Condition::ActivationCostHasX => trigger::activation_cost_has_x(self.ability),
            Condition::ExploitedByThis => trigger::exploited_by_this(self.ability),
            Condition::FirstCountersThisTurn(o) => {
                both(trigger::first_counters(self.ability, o), self.objects(o))
            }
            Condition::FirstCountersOfKindThisTurn(o, kind) => both(
                trigger::first_counters_of_kind(self.ability, o, *kind),
                self.objects(o),
            ),
            Condition::PutCounterThisTurn(who, what, kind) => self.put_counter(who, what, *kind),
            // A moved object is read where it went (CR 701.17c) or as it last was (CR 608.2h).
            Condition::HasChosenName(o)
            | Condition::WasControlledBy(o, _)
            | Condition::AnyWasControlledBy(o, _)
            | Condition::ShareCardType(o) => self.objects(o),
            Condition::MeldPair(partner) => self.filter(partner),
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

/// Whether `cost` has a [`CostPart::Mill`]. [`Cost::mills`] is not for a `const fn`.
const fn mills(cost: &Cost) -> bool {
    let parts = cost.parts();
    let mut i = 0;
    while i < parts.len() {
        if let CostPart::Mill(_) = parts[i] {
            return true;
        }
        i += 1;
    }
    false
}

impl Scope<'_> {
    /// A permission's terms, and the condition it asks of the game.
    pub(super) const fn permitted(self, terms: &crate::CastTerms) -> Checked {
        match terms.only_if {
            Some(condition) => both(super::cast_terms(terms), self.condition(condition)),
            None => super::cast_terms(terms),
        }
    }

    /// [`Scope::permitted`] of a permission under which some spells may be cast free
    /// ([`Effect::PermitCastFreeFor`]). Its other terms name no alternative cost, since a spell is
    /// cast for one (see CR 118.9a).
    pub(super) const fn permitted_free_for(self, terms: &crate::CastTerms) -> Checked {
        if terms.free
            || terms.instead.is_some()
            || terms.waterbends_mana_value
            || terms.pay_life_mana_value
        {
            return Err(Malformed::CastInstead);
        }
        self.permitted(terms)
    }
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
