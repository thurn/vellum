//! The checks of one ability, run over a [`Scope`]: its instructions, targets, conditions and
//! the objects they name.

use super::{
    Behavior, Branches, CastingKind, CastingOption, Checked, Condition, Cost, CostPart, Effect,
    Filter, LayerSpec, Malformed, Modification, Moved, Objects, Scope, SpecIx, TargetKind, Zone,
    admits_everywhere, both, flanking, moved_by, trigger, valid_rule,
};
use crate::{Comparison, Players, StatValue};

impl Scope<'_> {
    /// The checks of a modal ability: its count of modes ([`mode_count_fits`]), its extra
    /// picks' condition and each mode's instructions.
    const fn modal(self, modal: &crate::Modal) -> Checked {
        if !mode_count_fits(modal) {
            return Err(Malformed::ModeRange);
        }
        let mut checked = match modal.extra {
            Some(extra) => Scope {
                for_a_player: false,
                for_an_object: false,
                ..self
            }
            .condition(&extra.condition),
            None => Ok(()),
        };
        let mut i = 0;
        while i < modal.modes.len() {
            // The shared instruction is read with the mode's own targets.
            if let Some(shared) = modal.shared {
                checked = both(
                    checked,
                    Scope {
                        ability: &modal.modes[i].sharing(shared),
                        ..self
                    }
                    .ability(),
                );
            }
            checked = both(
                checked,
                Scope {
                    ability: &modal.modes[i].ability(),
                    ..self
                }
                .ability(),
            );
            i += 1;
        }
        checked
    }

    /// The checks of what a modal triggered ability says besides its modes: its intervening
    /// "if", the instructions it follows whichever mode was chosen, and the amount that says
    /// how many modes. A modal spell or activated ability has none of these.
    const fn around_modes(self) -> Checked {
        if !matches!(self.ability.kind(), crate::AbilityKind::Triggered) {
            return Ok(());
        }
        let outer = Scope {
            for_a_player: false,
            for_an_object: false,
            ..self
        };
        let condition = match self.ability.condition() {
            Some(condition) => outer.condition(condition),
            None => Ok(()),
        };
        let up_to = match self.ability.modes() {
            Some(crate::Modal {
                choose:
                    crate::ModeCount {
                        up_to: Some(amount),
                        ..
                    },
                ..
            }) => outer.amount(amount),
            _ => Ok(()),
        };
        let body = match self.ability.body() {
            Behavior::Data(effect) => match self.effect(effect) {
                Ok(_) => Ok(()),
                Err(malformed) => Err(malformed),
            },
            Behavior::Custom(_) => Ok(()),
        };
        both(both(condition, up_to), body)
    }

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
                super::costs::x_from_cost(self.ability),
            ),
        ) {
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
        if let Some(modal) = self.ability.modes() {
            return both(self.modal(modal), self.around_modes());
        }
        let condition = match self.ability.condition() {
            Some(condition) => Scope {
                for_a_player: false,
                for_an_object: false,
                ..self
            }
            .condition(condition),
            None => Ok(()),
        };
        let layer = match self.ability.layer() {
            Some(layer) => self.layer(layer),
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
                    && !matches!(
                        targets[i].filter,
                        Filter::Any | Filter::Whose(Players::You | Players::EachOpponent)
                    ))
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
            let filter = if matches!(
                targets[i].kind,
                TargetKind::Spell | TargetKind::SpellOrAbility
            ) {
                self.spell_filter(&targets[i].filter)
            } else {
                self.filter(&targets[i].filter)
            };
            if let Err(malformed) = filter {
                return Err(malformed);
            }
            // A target bounded by the mana spent to cast the permanent: "with mana value X or
            // less ..., where X is the amount of mana spent to cast this creature". The
            // trigger carries the amount as it is put on the stack, for only an ability that
            // triggers as its source enters.
            if let Some(amount) = targets[i].filter.reads_amount()
                && !(matches!(amount, crate::Amount::ManaSpent(Objects::This))
                    && self.ability.triggers_as_this_enters())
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
                if admits_everywhere(layer) {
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
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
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
                Ok(moved) => scope = Scope { moved, ..scope },
                Err(malformed) => return Err(malformed),
            }
            i += 1;
        }
        Ok(scope.moved)
    }

    /// A results table: what whichever row runs may have moved, with what was moved before it.
    pub(super) const fn table(self, rows: &[crate::DieResult]) -> Result<Moved, Malformed> {
        let mut moved = self.moved;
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

    /// An instruction: itself, and then the instructions it holds. What it may have moved
    /// by its end, with what was moved before it.
    pub(super) const fn effect(self, effect: &Effect) -> Result<Moved, Malformed> {
        if let Err(malformed) = self.instruction(effect) {
            return Err(malformed);
        }
        match effect.branches() {
            Branches::Sequence(effects) => self.effects(effects),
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
            } => {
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
            Branches::Table(rows) => self.table(rows),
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

    pub(super) const fn objects(self, objects: &Objects) -> Checked {
        match objects {
            Objects::This
            | Objects::ThisIn(_)
            | Objects::AttachedTo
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
            // its cost took.
            Objects::Granter => {
                if matches!(self.ability.kind(), crate::AbilityKind::Activated)
                    && !self.ability.names_paid()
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
            | Objects::Paid(_)
            | Objects::ExiledWithThis
            | Objects::Pair
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_) => Ok(()),
            Objects::And(one, other) => both(self.objects(one), self.objects(other)),
            Objects::Each if self.for_an_object => Ok(()),
            Objects::Each => Err(Malformed::Each),
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) => match self.ability.trigger() {
                Some(trigger)
                    if trigger.batched
                        && matches!(trigger.event, crate::TriggerEvent::Discards) =>
                {
                    Err(Malformed::TriggeredOn)
                }
                Some(_) => Ok(()),
                None => Err(Malformed::TriggeredOn),
            },
            Objects::Carried | Objects::CarriedYouControl => match self.ability.trigger() {
                Some(trigger) if trigger.delayed => Ok(()),
                _ => Err(Malformed::Carried),
            },
            Objects::Target(target) => match self.target(*target) {
                None | Some(TargetKind::Player) => Err(Malformed::Target),
                Some(_) => Ok(()),
            },
            Objects::All { filter, .. } => self.filter(filter),
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => match zone {
                Zone::Battlefield | Zone::Library | Zone::Hand | Zone::Graveyard => {
                    both(self.players(players), self.filter(filter))
                }
                Zone::Exile | Zone::Stack | Zone::Nowhere | Zone::Merged | Zone::Command => {
                    Err(Malformed::ZoneOf)
                }
            },
            Objects::CardsIn { players, .. }
            | Objects::DrawnThisTurn(players)
            | Objects::RevealedBy(players) => self.players(players),
            Objects::LibraryTop { players, count } => {
                both(self.players(players), self.amount(count))
            }
            Objects::Everywhere(_) => Err(Malformed::Everywhere),
            Objects::Other(objects) | Objects::ExceptThose(objects) => self.objects(objects),
            Objects::Matching(objects, filter) => both(self.objects(objects), self.filter(filter)),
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

    pub(super) const fn condition(self, condition: &Condition) -> Checked {
        match condition {
            Condition::AbilityNotUsedThisTurn
            | Condition::EchoDue
            | Condition::TributeNotPaid
            | Condition::MeldPair(_)
            | Condition::Paid(_)
            | Condition::SpentMana(_)
                if self.casting() =>
            {
                Err(Malformed::CastCondition)
            }
            Condition::AbilityNotUsedThisTurn | Condition::EchoDue | Condition::TributeNotPaid
                if matches!(self.source, super::Source::None) =>
            {
                Err(Malformed::NeedsSource)
            }
            Condition::Did
            | Condition::DealtDamageToPlayer
            | Condition::WonFlip
            | Condition::WonClash
            | Condition::SpentMana(_)
            | Condition::ItIs(_)
            | Condition::AbilityNotUsedThisTurn
            | Condition::EchoDue
            | Condition::TributeNotPaid
            | Condition::FirstOfTurn(crate::TurnStep::BeginningOfCombat | crate::TurnStep::End)
            | Condition::During { turn: None, .. } => Ok(()),
            Condition::FirstOfTurn(_) => Err(Malformed::NotYet(
                "the first of a turn's steps other than a combat phase or an end step",
            )),
            Condition::During {
                turn: Some(players),
                ..
            }
            | Condition::DrewInDrawStep(players)
            | Condition::BentAll(players)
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
            | Condition::DealtCombatDamageBy { players, .. } => self.players(players),
            Condition::EnteredThisTurnUnder {
                players, filter, ..
            }
            | Condition::SacrificedThisTurn(players, filter) => self.history(players, filter),
            Condition::FirstCastThisTurn { filters, .. } => self.first_cast(filters),
            Condition::Paid(kind) => {
                let casting = self.face.casting;
                let mut i = 0;
                let mut kickers = 0u8;
                while i < casting.len() {
                    let paid = if matches!(casting[i], CastingOption::Kicker { .. }) {
                        kickers += 1;
                        Some(if kickers == 1 {
                            CastingKind::Kicker
                        } else {
                            CastingKind::SecondKicker
                        })
                    } else {
                        casting[i].kind()
                    };
                    if let Some(paid) = paid
                        && paid.index() == kind.index()
                    {
                        return Ok(());
                    }
                    i += 1;
                }
                Err(Malformed::Paid)
            }
            Condition::Compare(left, comparison, right) => self.compared(left, *comparison, right),
            Condition::Is(Objects::Paid(_), filter) => super::costs::paid_kind(filter),
            // Kept of a moved target too: see `Known` in `vellum_rules`.
            Condition::Is(objects, Filter::DealtDamageThisTurn | Filter::Attacking) => {
                self.objects(objects)
            }
            Condition::Is(objects, filter) => both(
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
            | Condition::Paired(objects)
            | Condition::Renowned(objects) => both(self.unmoved(objects), self.objects(objects)),
            Condition::FirstCountersThisTurn(o) => {
                both(trigger::first_counters(self.ability, o), self.objects(o))
            }
            Condition::PutCounterThisTurn(who, what, kind) => self.put_counter(who, what, *kind),
            // A moved object is read where it went (CR 701.17c) or as it last was (CR 608.2h).
            Condition::HasChosenName(o) | Condition::WasControlledBy(o, _) => self.objects(o),
            Condition::MeldPair(partner) => self.filter(partner),
            Condition::Not(condition) => self.condition(condition),
            Condition::All(conditions) | Condition::Any(conditions) => self.conditions(conditions),
        }
    }

    pub(super) const fn filters(self, filters: &[Filter]) -> Checked {
        let mut i = 0;
        while i < filters.len() {
            if let Err(malformed) = self.filter(&filters[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }

    pub(super) const fn filter(self, filter: &Filter) -> Checked {
        let chosen = filter.chosen_values();
        if self.casting() && chosen > 0 {
            return Err(Malformed::CastCondition);
        }
        if filter.chooses_no_characteristic() || (chosen > 0 && chosen + filter.stat_values() > 1) {
            return Err(Malformed::ChosenValues);
        }
        match filter {
            Filter::Whose(players) | Filter::Owned(players) => self.players(players),
            Filter::Not(filter) => self.filter(filter),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                if filter.stat_values() > 1 {
                    Err(Malformed::TwoStatValues)
                } else {
                    self.filters(filters)
                }
            }
            Filter::Stat {
                cmp,
                value: value @ StatValue::Amount(amount),
                ..
            } => match cmp {
                Comparison::Equal | Comparison::MoreThan => Err(Malformed::StatValue(*value)),
                Comparison::AtMost | Comparison::AtLeast | Comparison::LessThan => {
                    self.amount(amount)
                }
            },
            Filter::SameNameAs(objects) | Filter::OneOf(objects) | Filter::AttachedTo(objects) => {
                self.objects(objects)
            }
            // Only a reader that passes the source reads it ([`Scope::spell_filter`]).
            Filter::Targets { .. } => Err(Malformed::SpellTargets),
            // Only amplify's entering choice passes the source it compares with.
            Filter::SharesCreatureTypeWithThis => Err(Malformed::NotYet(
                "a creature type shared with this outside amplify",
            )),
            // Only a trigger's matcher passes the source that crewed.
            Filter::CrewedByThisThisTurn => Err(Malformed::NotYet(
                "a Vehicle crewed by this outside a trigger's subject",
            )),
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Attacking
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Tapped
            | Filter::Token
            | Filter::Commander
            | Filter::Chosen(_)
            | Filter::Named(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::GreatestOfController(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::Modified
            | Filter::Equipped
            | Filter::Enchanted { .. }
            | Filter::Multicolored
            | Filter::InZone(_) => Ok(()),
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

/// Whether `modal` chooses a number of modes its wording says and a casting can hold
/// ([`Malformed::ModeRange`]). Spree's count is every mode, and it says its own word.
const fn mode_count_fits(modal: &crate::Modal) -> bool {
    let count = modal.choose;
    let modes = modal.modes.len();
    let mut i = 0;
    while i < modes {
        // A budget needs a weight on every mode that it can pay for; a count of modes takes none.
        let pawprints = modal.modes[i].pawprints;
        if pawprints > count.budget || (pawprints == 0 && count.budget != 0) {
            return false;
        }
        i += 1;
    }
    if modal.spree {
        return count.min == 1 && count.max as usize == modes && count.budget == 0;
    }
    if count.budget != 0 {
        return count.min == 0
            && count.max == count.budget
            && count.budget <= crate::ModePicks::MAX_PICKS
            && modal.repeat
            && !modal.tiered
            && modal.extra.is_none()
            && count.up_to.is_none()
            && !count.unchosen;
    }
    if count.up_to.is_some() {
        return count.min == 0
            && count.max as usize == modes
            && count.max <= crate::ModePicks::MAX_PICKS
            && !(modal.repeat || modal.tiered || count.unchosen);
    }
    if count.min == 0 || count.min > count.max || count.max > crate::ModePicks::MAX_PICKS {
        return false;
    }
    if !count.is_range() {
        return modal.repeat || count.max as usize <= modes;
    }
    // "Choose one or both —" and "Choose one or more —" are the ranges whose wording renders.
    count.min == 1 && count.max as usize == modes && !modal.repeat && !modal.tiered
}

impl Scope<'_> {
    /// A permission's terms, and the condition it asks of the game.
    pub(super) const fn permitted(self, terms: &crate::CastTerms) -> Checked {
        match terms.only_if {
            Some(condition) => both(super::cast_terms(terms), self.condition(condition)),
            None => super::cast_terms(terms),
        }
    }
}
