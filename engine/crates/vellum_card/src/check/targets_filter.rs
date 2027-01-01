//! Where a "spell that targets" filter ([`Filter::Targets`]) can be read: only where a reader
//! passes it the source, which it compares the spell's targets with.

use crate::ability::Ability;
use crate::effect::{Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::{Act, CastNumber, Subject, TriggerEvent};

use super::{Checked, Malformed, Scope};

impl Scope<'_> {
    /// Checks a condition about a target spell or ability on the stack that asks what it targets
    /// (`Condition::Is` of `Objects::Target`): the rules read who controls it and what it targets,
    /// and nothing else of it.
    pub(super) const fn entry_on_stack(self, filter: &Filter) -> Checked {
        if let Filter::Targets { what, .. } = filter {
            what_read(what)
        } else if let Filter::Whose(players) = filter {
            self.players(players)
        } else if let Filter::All(parts) = filter {
            let mut i = 0;
            while i < parts.len() {
                if matches!(parts[i], Filter::All(_)) {
                    return Err(Malformed::SpellTargets);
                }
                if let Err(malformed) = self.entry_on_stack(&parts[i]) {
                    return Err(malformed);
                }
                i += 1;
            }
            Ok(())
        } else {
            Err(Malformed::SpellTargets)
        }
    }

    /// Checks a condition that asks what the spell a cast trigger is about targets, which the
    /// rules read with the ability's source (`Condition::Is` of `Objects::TriggeredOn`).
    pub(super) const fn cast_spell_targets(self, what: &Recipients) -> Checked {
        match self.ability.trigger() {
            Some(trigger) if trigger.event.is_cast() && !trigger.delayed => what_read(what),
            _ => Err(Malformed::SpellTargets),
        }
    }

    /// Checks `filter` where it is read of a spell being cast or on the stack, with its
    /// source passed to it: a spell target's filter or the spells of a rule that changes spell
    /// costs. A [`Filter::Targets`] is allowed here and nowhere [`Scope::filter`] is asked.
    pub(super) const fn spell_filter(self, filter: &Filter) -> Checked {
        // No reader of a spell passes the power of a triggering creature.
        if filter.reads_triggering_power() {
            return Err(Malformed::StatValue(crate::StatValue::TriggeringPower));
        }
        match filter {
            Filter::Targets { what, .. } => what_read(what),
            Filter::Not(inner) => self.spell_filter(inner),
            Filter::All(filters) | Filter::AnyOf(filters) if filter.reads_spell_targets() => {
                if filter.chosen_values() > 0 {
                    return Err(Malformed::ChosenValues);
                }
                if filter.stat_values() > 1 {
                    return Err(Malformed::TwoStatValues);
                }
                let mut i = 0;
                while i < filters.len() {
                    if let Err(malformed) = self.spell_filter(&filters[i]) {
                        return Err(malformed);
                    }
                    i += 1;
                }
                Ok(())
            }
            Filter::All(_)
            | Filter::AnyOf(_)
            | Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::CreatureTypeCountAtLeast(_)
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayerOrPlaneswalkers(_)
            | Filter::AttackingAlone
            | Filter::AttackingAnotherPlayerThan(_)
            | Filter::AttackingPlayer(_)
            | Filter::ProtectedBy(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::CameUnderControlThisTurn
            | Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::DiscardedByYouThisTurn
            | Filter::ExiledWithCardsNamed(_)
            | Filter::GraveArrival(_)
            | Filter::DealtDamageThisTurn
            | Filter::DealtNoncombatDamageThisTurn
            | Filter::WasCast
            | Filter::CastThisTurnByYou
            | Filter::RepresentedByCard
            | Filter::PaidWithManaFrom(_)
            | Filter::SpellCastOrdinalThisTurn(_)
            | Filter::HasDealtDamage
            | Filter::HasDealtCombatDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::DealtDamageByMatchingThisTurn(_)
            | Filter::ControlledByDealtCombatDamageBy { .. }
            | Filter::BlockedOrBlockedByMatchingThisTurn(_)
            | Filter::DealtCombatDamageToYouThisTurn
            | Filter::AttackedYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
            | Filter::AttackedThisCombat
            | Filter::EnlistedThisCombat
            | Filter::TurnedUpThisTurn
            | Filter::Past(_)
            | Filter::ActivatedThisTurn
            | Filter::CouldHaveAttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::AttackedThisTurn
            | Filter::AttackedOrBlockedSinceYourLastUpkeep
            | Filter::WithCounter(_)
            | Filter::CountersAtLeast(..)
            | Filter::Token
            | Filter::Commander
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_)
            | Filter::NameNotedInDraft(_)
            | Filter::SameNameAs(_)
            | Filter::SameNameAsSplicedOnto(_)
            | Filter::SharesCardTypeWith(_)
            | Filter::SharesCreatureTypeWithObjects(_)
            | Filter::SharesColorWithObjects(_)
            | Filter::SharesOneOf(..)
            | Filter::CouldBeTargetedBy(_)
            | Filter::LastCardDrawnThisTurn
            | Filter::TargetedByAbilityOf(_)
            | Filter::EnchantableByAll(_)
            | Filter::CouldEnchant(_)
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::InCombatWith(..)
            | Filter::AttackingSameAs(_)
            | Filter::OneOf(_)
            | Filter::CreatedWithThis
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::Goaded
            | Filter::Renowned
            | Filter::Stickered(_)
            | Filter::Suspected
            | Filter::Prepared
            | Filter::Greatest(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::GreatestOfController(..)
            | Filter::GreatestAmong(..)
            | Filter::ControllerControls(_)
            | Filter::ControllerHasAtMost(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesMostCommonColor
            | Filter::SharesColorWithLastSpellCast
            | Filter::SharesColorWithActivationMana
            | Filter::SharesLandTypeWith(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Transformed
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasFreerunning
            | Filter::HasDisguise
            | Filter::HasMadness
            | Filter::HasMorph
            | Filter::HasProtection
            | Filter::HasPartner
            | Filter::HasAwaken
            | Filter::HasMutate
            | Filter::HasCascade
            | Filter::HasDisturb
            | Filter::HasEmbalm
            | Filter::HasEternalize
            | Filter::HasKicker
            | Filter::HasCycling
            | Filter::HasUnearth
            | Filter::HasLevelUp
            | Filter::HasModular
            | Filter::HasFading
            | Filter::HasCumulativeUpkeep
            | Filter::HasSuspend
            | Filter::CommanderKeyword(_)
            | Filter::HasAdventure
            | Filter::EnchantsCreature
            | Filter::DoubleFaced
            | Filter::Modal
            | Filter::CastFrom(_)
            | Filter::CrewedByThisThisTurn
            | Filter::BandedWithThis
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::HasActivatedAbility
            | Filter::HasNonManaActivatedAbility
            | Filter::HasTapAbility
            | Filter::HasRampage
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::EnchantedByAnother
            | Filter::SharesCreatureTypeWithThis
            | Filter::InZone(_) => self.filter(filter),
        }
    }
}

/// Whether `filter`, a trigger's subject, asks what a carried object dealt damage to
/// ([`Filter::DEALT_DAMAGE_BY_CARRIED`]) only where it is read: the matcher of a permanent about to
/// die alone knows what a delayed ability carries, and it passes no X.
const fn damaged_by_carried(trigger: &crate::Trigger, filter: &Filter) -> Checked {
    let read = matches!(
        (trigger.event, trigger.subject, trigger.until),
        (
            TriggerEvent::Dies,
            Subject::A(_),
            Some(crate::Duration::EndOfTurn)
        )
    ) && trigger.delayed
        && !trigger.batched
        && filter.chosen_values() == 0
        && filter.stat_values() == 0;
    if filter.reads_damaged_by_carried() && !read {
        return Err(Malformed::NotYet(
            "a creature dealt damage by a carried object outside a delayed \"dies this turn\" trigger",
        ));
    }
    Ok(())
}

/// Whether `filter` asks which cast of the turn a spell was ([`Filter::SpellCastOrdinalThisTurn`])
/// in a way that a spell does not remember: it keeps its number among all casts and among its
/// caster's.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other filter asks no number of a spell"
)]
const fn counts_casts_otherwise(filter: &Filter) -> bool {
    match filter {
        Filter::SpellCastOrdinalThisTurn(number) => !matches!(
            number,
            CastNumber::InTurn(_) | CastNumber::ByCaster(_) | CastNumber::ByCasterPaidFrom(_, _)
        ),
        Filter::Not(filter) => counts_casts_otherwise(filter),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            let mut i = 0;
            while i < filters.len() {
                if counts_casts_otherwise(&filters[i]) {
                    return true;
                }
                i += 1;
            }
            false
        }
        _ => false,
    }
}

/// Refuses a trigger's subject that [`counts_casts_otherwise`]: the trigger's own number says that
/// ([`crate::Trigger::cast_number`]).
const fn casts_remembered(filter: &Filter) -> Checked {
    if counts_casts_otherwise(filter) {
        return Err(Malformed::NotYet(
            "a trigger's subject that is a spell by its number among those a filter accepts, or a later one",
        ));
    }
    Ok(())
}

/// Whether `event` always tests permanents currently on the battlefield so that base power and
/// base toughness are available.
const fn allows_base_pt(event: TriggerEvent) -> bool {
    matches!(
        event,
        TriggerEvent::Attacks
            | TriggerEvent::AttacksBattle
            | TriggerEvent::CombatDamageBatch
            | TriggerEvent::CombatDamageBatchOrBattle
            | TriggerEvent::Enters
            | TriggerEvent::EntersFrom(_)
            | TriggerEvent::EntersFromOrCastFrom(_)
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersTransformed
            | TriggerEvent::PutOntoBattlefieldBy
            | TriggerEvent::EntersUntapped
            | TriggerEvent::EntersUnplayed
            | TriggerEvent::EntersFromOutsideHand
    )
}

/// Refuses an amount in the subject of a trigger other than on casting a spell: only the matcher
/// of a cast evaluates one.
const fn evaluated_amounts(trigger: &crate::Trigger, filter: &Filter) -> Checked {
    match filter.reads_amount() {
        Some(amount) if !trigger.event.is_cast() => {
            Err(Malformed::StatValue(crate::StatValue::Amount(amount)))
        }
        _ => Ok(()),
    }
}

/// Refuses "crewed by this" outside the subject of an attack trigger: only the matcher of declared
/// attackers passes the source that crewed.
const fn crewed_by_attackers(trigger: &crate::Trigger, filter: &Filter) -> Checked {
    if filter.reads_crewed_by()
        && !matches!(
            (trigger.event, trigger.subject, trigger.delayed),
            (
                TriggerEvent::Attacks,
                Subject::A(_) | Subject::Another(_),
                false
            )
        )
    {
        return Err(Malformed::NotYet(
            "a Vehicle crewed by this in a trigger other than \"attacks\"",
        ));
    }
    Ok(())
}

/// Whether a triggered ability's subject asks what a spell or ability targets only where its
/// matcher passes the source: as the subject of a cast trigger, "whenever you cast a spell that
/// targets this creature", or as the whole subject of a trigger on activating an ability,
/// "whenever you activate an ability that targets a creature or player".
pub(super) const fn trigger_subject(ability: &Ability) -> Checked {
    let Some(trigger) = ability.trigger() else {
        return Ok(());
    };
    let filter = match trigger.subject {
        Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) => filter,
        Subject::This
        | Subject::AttachedTo
        | Subject::AttackingYouOrYourPlaneswalkers
        | Subject::Carried(_) => return Ok(()),
    };
    if let Err(malformed) = evaluated_amounts(trigger, &filter) {
        return Err(malformed);
    }
    if let Err(malformed) = crewed_by_attackers(trigger, &filter) {
        return Err(malformed);
    }
    if let Err(malformed) = casts_remembered(&filter) {
        return Err(malformed);
    }
    if filter.reads_banded_with() {
        return Err(super::scope::BANDED_ELSEWHERE);
    }
    // Only the matcher of a cast passes the source as X, so nothing else in the filter may read X.
    if filter.shares_type_with_source() {
        if !trigger.event.is_cast() || trigger.delayed {
            return Err(Malformed::NotYet(
                "a creature type shared with this in a trigger other than on casting a spell",
            ));
        }
        if filter.chosen_values() > 0 {
            return Err(Malformed::ChosenValues);
        }
        if filter.stat_values() > 1 {
            return Err(Malformed::TwoStatValues);
        }
    }
    if filter.reads_mounted_by() || filter.reads_phased_out_with() {
        return Err(Malformed::NotYet(
            "what crewed or saddled this, or what this phased out, in a trigger's subject",
        ));
    }
    // Only the matcher of a permanent about to die passes the source that dealt the damage, or
    // what that is attached to, as X, so nothing else in the filter may read X.
    let by_host = filter.reads_damaged_by_host();
    if (filter.reads_damaged_by() || by_host || filter.reads_block())
        && (!matches!(
            (trigger.event, trigger.subject),
            (TriggerEvent::Dies, Subject::A(_) | Subject::Another(_))
        ) || trigger.delayed
            || trigger.batched
            || filter.chosen_values() > 0
            || filter.stat_values() > 0
            || filter.reads_spell_targets()
            || filter.reads_block_of_another()
            || (filter.reads_damaged_by() && (by_host || filter.reads_block()))
            || (by_host && filter.reads_block()))
    {
        return Err(Malformed::NotYet(
            "a creature dealt damage by this or its host, or in a block with it, in a trigger other than \"dies\"",
        ));
    }
    if let Err(malformed) = damaged_by_carried(trigger, &filter) {
        return Err(malformed);
    }
    // The matchers of these events alone read a permanent that cannot have left, and nothing keeps
    // the base power or toughness of one that has.
    if filter.reads_base_pt() && !allows_base_pt(trigger.event) {
        return Err(Malformed::NotYet(
            "a base power or toughness in the subject of a trigger other than on entering, attacking, or combat damage by one or more creatures",
        ));
    }
    // The matcher of an activation reads the ability's targets or the permanent it is of.
    if let TriggerEvent::Acts(acts) = trigger.event
        && (acts.has(Act::ActivatesAbility)
            || acts.has(Act::ActivatesBySacrifice)
            || acts.has(Act::ActivatesWithoutTap)
            || acts.has(Act::ActivatesMana))
    {
        // A mana ability has no targets (see CR 605.1a).
        if let Subject::A(Filter::Targets { what, .. }) = trigger.subject
            && !trigger.delayed
            && !acts.has(Act::ActivatesMana)
            && !acts.has(Act::ActivatesWithoutTap)
        {
            return what_read(what);
        }
        // Any other filter reads the permanent whose ability it is.
        return if matches!(trigger.subject, Subject::A(filter) if !filter.reads_spell_targets()) {
            Ok(())
        } else {
            Err(Malformed::SpellTargets)
        };
    }
    if !filter.reads_spell_targets() {
        return Ok(());
    }
    // A delayed trigger's source may have left, so its filter names nothing by the source.
    if !trigger.event.is_cast()
        || trigger.delayed && targets_name_source(&filter)
        || matches!(trigger.subject, Subject::ThisOr(_))
    {
        return Err(Malformed::SpellTargets);
    }
    if filter.chosen_values() > 0 {
        return Err(Malformed::ChosenValues);
    }
    if filter.stat_values() > 1 {
        return Err(Malformed::TwoStatValues);
    }
    whats_read(&filter)
}

/// Whether a [`Filter::Targets`] in `filter` names its targets by the source of the ability: "this
/// creature", "other than this" or the player it enchants.
const fn targets_name_source(filter: &Filter) -> bool {
    if let Filter::Targets { what, .. } = filter {
        return !matches!(
            what,
            Recipients::Players(Players::You | Players::EachOpponent | Players::EachPlayer)
                | Recipients::Permanents(Objects::All { .. })
                | Recipients::Both(_, Objects::All { .. })
        );
    }
    if let Filter::Not(inner) = filter {
        return targets_name_source(inner);
    }
    if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        let mut i = 0;
        while i < filters.len() {
            if targets_name_source(&filters[i]) {
                return true;
            }
            i += 1;
        }
    }
    false
}

/// Whether each [`Filter::Targets`] in `filter` names what its evaluator reads.
const fn whats_read(filter: &Filter) -> Checked {
    match filter {
        Filter::AttackingAnotherPlayerThan(_) => Err(Malformed::NotYet(
            "attacking a different player outside \"and another creature attack different players\"",
        )),
        Filter::Targets { what, .. } => what_read(what),
        Filter::Not(inner) => whats_read(inner),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            let mut i = 0;
            while i < filters.len() {
                if let Err(malformed) = whats_read(&filters[i]) {
                    return Err(malformed);
                }
                i += 1;
            }
            Ok(())
        }
        Filter::BandedWithThis => Err(super::scope::BANDED_ELSEWHERE),
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::InZone(_) => Ok(()),
    }
}

/// Whether the evaluator reads what a spell targets as `what` names it: this permanent,
/// permanents a filter accepts, you, an opponent, any player or the player this enchants, or either of permanents and players together,
/// "a creature or player". Permanents filtered so are read on the battlefield or, as spells, on
/// the stack, with no target or resolution of their own to name.
const fn what_read(what: &Recipients) -> Checked {
    match what {
        Recipients::Players(
            Players::You | Players::EachOpponent | Players::EachPlayer | Players::Enchanted,
        )
        | Recipients::Permanents(Objects::This) => Ok(()),
        Recipients::Both(Players::You | Players::EachOpponent | Players::EachPlayer, objects) => {
            objects_read(objects)
        }
        Recipients::Permanents(objects) => objects_read(objects),
        Recipients::Players(_)
        | Recipients::Both(..)
        | Recipients::AttackedBy(_)
        | Recipients::PlayersWho(..)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => Err(Malformed::SpellTargets),
    }
}

/// [`what_read`] of the permanents a filter accepts.
const fn objects_read(objects: &Objects) -> Checked {
    // "If it targets a spell or ability that targets a creature you control": what that one targets
    // is a set, since the reader passes it no source to be "this".
    if let Objects::All {
        zone: Zone::Stack,
        filter: Filter::Targets { what, .. },
    } = objects
    {
        return if let Recipients::Permanents(of @ Objects::All { .. }) = what {
            objects_read(of)
        } else {
            Err(Malformed::SpellTargets)
        };
    }
    // "A single creature other than [this]" leaves the source out of the set.
    let objects = if let Objects::Other(of) = objects {
        *of
    } else {
        objects
    };
    if let Objects::All {
        // Permanents, the spells on the stack ("if it targets a creature spell") or the cards
        // in a graveyard ("if it targets a creature card").
        zone: Zone::Battlefield | Zone::Stack | Zone::Graveyard,
        filter,
    } = objects
        && !filter.reads_spell_targets()
        && filter.stat_values() == 0
        && !filter.reads_chosen()
        && !filter.needs_a_resolution()
    {
        Ok(())
    } else {
        Err(Malformed::SpellTargets)
    }
}
