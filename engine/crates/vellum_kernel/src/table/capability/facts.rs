//! The game facts tracked for an ability that reads them.
//!
//! Implements: none. Finds the state a game's abilities read.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Condition, CostKeyword, CostPart, CostedAbilities,
    EquipRule, Filter, Governed, Limit, Node, Objects, Players, Replacement, Span, Stat, StatValue,
    Tally, TargetSpec, Trigger, TriggerEvent, Zone,
};

mod departed;
mod own_types;
mod tallies;
mod targets;
mod triggers;
mod x;

use departed::departed_characteristics;
use tallies::{devoured_facts, read_this_turn, tally_reader};
use targets::kept_target_facts;
use triggers::{
    abilities_watched, cast_facts, counts_a_zone_change_once, draw_facts, limit_facts, of_damage,
    source_and_phase_facts,
};
use x::x_facts;

use super::super::TableError;
use super::keywords::counter_capabilities;
use super::rule_facts::facts_read_by_rule;
use super::turn_facts::{facts_of_the_turn, object_history, tally_capabilities};
use super::{Capabilities, Capability};
use crate::mana_memory::marks::spends_snow_as_any_color;
use crate::memos::Met;
use crate::rule_changes::Unchecked;
use crate::trackers::{AsCast, Count, HistoryFilters, TurnFlag};

/// The facts an ability reads and the counter capabilities of any counters it places, whether
/// they appear in its body, its modes, its replacement effect or its conditions.
pub(super) fn facts_read_by(ability: &Ability) -> Capabilities {
    let mut found = ability
        .rule()
        .map_or(Capabilities::NONE, facts_read_by_rule);
    found |= x_facts(ability) | damaged_player_target_facts(ability);
    found |= kept_target_facts(ability);
    // "Sacrifice this Aura: Exile enchanted creature" reads what its source was attached to
    // once that has left, and "enchanted creature deals damage equal to its power" reads a
    // creature that has left (see CR 608.2h).
    if matches!(
        ability.kind(),
        AbilityKind::Activated | AbilityKind::Triggered
    ) && ability.names_attached()
    {
        found |= Capability::ReadsSourceStats.bit() | Capability::ReadsDepartedHost.bit();
    }
    if ability.explores(Objects::This) || ability.explores(Objects::TriggeredOn) {
        found |= Capability::ExploresAfterLeaving.bit();
    }
    if let Some(trigger) = ability.trigger() {
        found |= source_and_phase_facts(trigger);
    }
    found |= Capabilities::when(ability.is_for_others(), Capability::OpponentsActivate);
    found |= cost_facts(ability) | mana_facts(ability);
    if ability.limit() != Limit::None
        || ability.kind() == AbilityKind::Activated && ability.condition().is_some()
    {
        found |= limit_facts(
            ability.limit(),
            ability.trigger().map(|trigger| trigger.event),
        );
    }
    let origin = (ability.trigger()).is_some_and(Trigger::reads_cast_zone);
    found |= Capabilities::when(origin, Capability::RemembersCastZone);
    if (ability.trigger()).is_some_and(counts_a_zone_change_once) {
        found |= Capability::BatchedZoneTriggers.bit();
        found |= Capabilities::when(
            (ability.trigger()).is_some_and(Trigger::is_batched_entry),
            Capability::BatchedEntries,
        );
        found |= Capabilities::when(ability.counts_entrants(), Capability::CountsEntrants);
        found |= Capabilities::when(ability.names_entrants(), Capability::CarriesEntrants);
    }
    found |= of_damage(ability) | super::targets::excess(ability);
    if let Some(trigger) = ability.trigger() {
        // "Whenever you cast a spell or activate an ability" watches by its second event.
        for event in trigger.events() {
            found |= abilities_watched(event.event) | cast_facts(event) | draw_facts(event);
        }
    }
    if ability.modes().is_some_and(|modal| modal.choose.unchosen) || ability.copies_unchosen_card()
    {
        found |= Capability::RemembersModes.bit();
    }
    found |= Capabilities::when(ability.names_attacked(), Capability::NamesAttacked);
    let asks = crate::last_known::asks_of_attackers(ability);
    found |= Capabilities::when(asks, Capability::CarriesEntrants);
    found |= Capabilities::when(
        ability.counts_kicks_as_it_enters(),
        Capability::EntersCountingKicks,
    );
    found |= Capabilities::when(
        ability.names_defender_of_damage(),
        Capability::NamesDefenderOfDamage,
    );
    if ability.copies_permanent_source() {
        found |= Capability::CopiesPermanentSource.bit();
    }
    // The life each player lost this turn is how the rules find what all the combat damage
    // of a step made a player lose, for "whenever an opponent loses life".
    if ability.trigger().is_some_and(|trigger| {
        trigger.events().any(|event| {
            matches!(
                event.event,
                TriggerEvent::LosesLife | TriggerEvent::LosesExactLife(_)
            )
        })
    }) {
        found |= Capability::LifeLost.bit();
    }
    let counters = (ability.cost().parts().iter()).any(is_counter_payment);
    found |= Capabilities::when(counters, Capability::PlayerCounters);
    let evidence = (ability.cost().parts().iter()).any(|part| part.evidence().is_some());
    found |= Capabilities::when(evidence, Capability::CollectsEvidence);
    let processes = (ability.cost().parts().iter()).any(CostPart::processes)
        || ability.replacement().is_some_and(Replacement::processes);
    found |= Capabilities::when(processes, Capability::ProcessesExiled);
    if let Some(condition) = ability.layer().and_then(|layer| layer.condition.as_ref()) {
        condition.walk(&mut |node| {
            if matches!(
                node,
                Node::Condition(Condition::Monstrous(_) | Condition::Renowned(_))
            ) {
                found |= Capability::DesignatedAbilities.bit();
            }
        });
    }
    found |= (ability.layer()).map_or(Capabilities::NONE, facts_read_by_the_layers);
    let on_stack =
        ability.kind() == AbilityKind::Triggered && ability.zones().contains(Zone::Stack);
    ability.walk(&mut |node| {
        found |= facts_read_by_node(node, on_stack) | departed_characteristics(node, on_stack);
    });
    found
}

/// What `ability` asks about its own cost: whether something reduces it, and what it took.
fn cost_facts(ability: &Ability) -> Capabilities {
    let reduced = ability.cost_reduction().is_some()
        || ability.mana_reduction().is_some()
        || ability.target_reduction().is_some();
    // Each of several permanents a cost tapped is carried as an entrant is, so its last known
    // information is kept too.
    Capabilities::when(reduced, Capability::AbilityCostReduction)
        | Capabilities::when(ability.reads_each_paid(), Capability::CarriesEntrants)
}

/// "Target player dealt damage by this" reads the record of the damage each source dealt.
fn damaged_player_target_facts(ability: &Ability) -> Capabilities {
    if (ability.targets().iter()).any(TargetSpec::is_player_dealt_damage_by_this) {
        Capability::DamageToPlayersBySource.bit() | Capability::DealtDamageThisTurn.bit()
    } else {
        Capabilities::NONE
    }
}

/// What the layers read as they apply `spec` that few games have a card for.
fn facts_read_by_the_layers(spec: &vellum_card::LayerSpec) -> Capabilities {
    use crate::static_ability::{reads_keywords_in_layer_6, reads_player_counters};
    let keywords = reads_keywords_in_layer_6(spec);
    let counters = reads_player_counters(spec);
    Capabilities::when(keywords, Capability::ReadsKeywordsInLayer6)
        | Capabilities::when(counters, Capability::LayersReadPlayerCounters)
}

pub(super) fn facts_read_by_condition(condition: &Condition) -> Capabilities {
    let mut found = Capabilities::NONE;
    condition.walk(&mut |node| found |= facts_read_by_node(node, false));
    found
}

/// The facts an amount outside any ability reads, as what reduces a disguise cost does.
pub(super) fn facts_read_by_amount(amount: &Amount) -> Capabilities {
    let mut found = Capabilities::NONE;
    amount.walk(&mut |node| found |= facts_read_by_node(node, false));
    found
}

/// The facts a cost's filters read, as "sacrifice a creature that dealt damage this turn" does.
pub(super) fn facts_read_by_cost_filters(part: &CostPart) -> Capabilities {
    let mut found = Capabilities::when(
        matches!(part, CostPart::ManaForOthersInGraveyard(_)),
        Capability::PricesByGraveyard,
    );
    part.walk(&mut |node| {
        if matches!(node, Node::Filter(_)) {
            found |= facts_read_by_node(node, false);
        }
    });
    found
}

#[allow(clippy::too_many_lines, reason = "one arm per entry")]
fn facts_read_by_node(node: Node<'_>, works_on_stack: bool) -> Capabilities {
    match node {
        Node::Condition(Condition::AbilityNotUsedThisTurn) => Capability::AbilityUsedThisTurn.bit(),
        Node::Condition(Condition::CameUnderControlThisTurn) => Capability::ReadsControlTurn.bit(),
        Node::Condition(Condition::TurnsBegun(..)) => Capability::TurnsBegun.bit(),
        Node::Condition(Condition::BegunExtraTurnThisGame(_)) => Capability::BegunExtraTurn.bit(),
        Node::Condition(Condition::EchoDue) => Capability::Echo.bit(),
        Node::Condition(Condition::ExploitedByThis) => Capability::AsksExploited.bit(),
        Node::Condition(Condition::EnteredThisTurn(_)) | Node::Filter(Filter::EnteredThisTurn) => {
            Capability::EnteredThisTurn.bit()
        }
        Node::Condition(
            Condition::FirstCountersThisTurn(_)
            | Condition::FirstCountersOfKindThisTurn(..)
            | Condition::ReceivedCounterThisTurn(_),
        ) => Capability::FirstCounters.bit(),
        Node::Amount(Amount::Devotion { .. }) => Capability::Devotion.bit(),
        Node::Amount(Amount::Speed(_)) => Capability::Speed.bit() | Capability::PlayerMarks.bit(),
        Node::Condition(Condition::ItIs(_)) => {
            Capability::DayNight.bit() | Capability::PlayerMarks.bit()
        }
        // "If you gained life this turn" asks only the flag (`Tally::reads_flag`), as revolt does.
        Node::Condition(Condition::Compare(
            Amount::Tally(_, tally, span),
            cmp,
            Amount::Fixed(n),
        )) if tally.reads_flag(*span, *cmp, i64::from(*n)).is_some() => {
            TurnFlag::of_tally(*tally).map_or(Capabilities::NONE, |flag| flag.capability().bit())
        }
        Node::Amount(Amount::Tally(_, tally, span)) => tally_capabilities(*tally, *span),
        // The spell's modes are counted where the spells cast before it are (`vellum_rules`'
        // `cast_amount`), which this capability gates.
        Node::Amount(
            Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen,
        ) => Capability::SpellsCast.bit(),
        Node::Condition(Condition::AsCast(_)) | Node::Amount(Amount::AsCast(_)) => {
            Capability::HeldAsCast.bit()
        }
        Node::Amount(Amount::Count(objects))
            if crate::counters::Attachments::of_source(objects).is_some() =>
        {
            Capability::ReadsSourceStats.bit() | Capability::CountsFormerAttachments.bit()
        }
        Node::Amount(Amount::WereAttached(_) | Amount::WerePermanents(_)) => {
            Capability::CountsFormerAttachments.bit()
        }
        Node::Amount(Amount::PermanentAndSpellColorsThisTurn) => Capability::SpellColorsCast.bit(),
        Node::Amount(Amount::TimesReplicated) => Capability::Replicate.bit(),
        Node::Amount(Amount::ManaValue(Objects::This)) if works_on_stack => {
            Capability::ReadsDepartedSpell.bit()
        }
        // "That spell's colors", "if it is a Lesson": kept as it leaves the stack (see CR 608.2h).
        Node::Amount(
            Amount::ColorsOf(Objects::TriggeredOn) | Amount::TimesKickedOf(_) | Amount::TriggeringX,
        )
        | Node::Condition(Condition::Is(
            Objects::TriggeredOn,
            Filter::SubtypeWord(_) | Filter::HasMutate,
        )) => Capability::ReadsDepartedTriggeringSpell.bit(),
        Node::Amount(Amount::ChosenColorsOf(_)) => {
            Capability::ReadsChosen.bit() | Capability::ReadsDepartedTriggeringSpell.bit()
        }
        Node::Amount(Amount::PlayerCounters(..)) => Capability::PlayerCounters.bit(),
        Node::Condition(Condition::PowerBecameThisWay(_)) => Capability::AsksPowerBefore.bit(),
        Node::Amount(Amount::UnspentMana(_) | Amount::UnspentManaOf(..)) => {
            Capability::ReadsUnspentMana.bit()
        }
        Node::Amount(Amount::ExcessDamage(_)) => Capability::ExcessDamage.bit(),
        Node::Amount(Amount::ColorsSpent | Amount::ActivationColorsSpent) => {
            Capability::ColorsSpent.bit()
        }
        Node::Amount(Amount::ColorsSpentOf(_)) => {
            Capability::ColorsSpent.bit() | Capability::ColorsSpentOnAnySpell.bit()
        }
        Node::Amount(
            Amount::ManaSpentFrom { .. } | Amount::ManaSpentFromType { .. } | Amount::SnowManaSpent,
        )
        | Node::Condition(
            Condition::ActivationSpentFrom(_)
            | Condition::SpentSnowMana
            | Condition::SpentSnowManaOfSpellsColor,
        ) => Capability::MarksMana.bit(),
        Node::Amount(Amount::ManaSpent(Objects::This))
        | Node::Condition(Condition::SpentMana(_)) => Capability::ManaSpent.bit(),
        // What was spent on a spell countered in response is kept as it leaves (see CR 608.2h).
        Node::Amount(Amount::ManaSpent(Objects::TriggeredOn)) => {
            Capability::ManaSpent.bit()
                | Capability::ManaSpentOnAnySpell.bit()
                | Capability::ReadsDepartedTriggeringSpell.bit()
        }
        // Of every permanent that entered together, whichever spells they were, so each spell
        // records what was spent on it and the permanent it becomes remembers that. So too of one
        // color: a permanent that enters as a copy counts what was spent on the card that became
        // it, which does not read it itself.
        Node::Amount(Amount::ManaSpentOnEntrants | Amount::ColorSpent(..)) => {
            Capability::ManaSpent.bit()
                | Capability::ManaSpentOnAnySpell.bit()
                | Capability::EntersReadingManaSpent.bit()
        }
        Node::Amount(Amount::ManaSpent(_)) => {
            Capability::ManaSpent.bit() | Capability::ManaSpentOnAnySpell.bit()
        }
        Node::Condition(Condition::DrewInDrawStep(_)) => Capability::DrewInDrawStep.bit(),
        Node::Filter(Filter::DealtDamageThisTurn) => Capability::PermanentDamaged.bit(),
        Node::Filter(Filter::DealtNoncombatDamageThisTurn) => Capability::NoncombatDamaged.bit(),
        Node::Filter(Filter::HasDealtDamage) => Capability::DealtDamageMark.bit(),
        Node::Filter(Filter::HasDealtCombatDamage) => Capability::ReadsDealtCombatDamage.bit(),
        Node::Filter(Filter::DealtDamageAsSourceThisTurn) => Capability::RecordsDamageSources.bit(),
        // Read by the source's identity, which each damaged permanent remembers.
        Node::Filter(filter) if filter.is_dealt_damage_by_carried() => {
            Capability::ReadsDamagedBy.bit() | Capability::DamagedByCarried.bit()
        }
        Node::Filter(f) if f.is_dealt_damage_by_this_or_host() => Capability::ReadsDamagedBy.bit(),
        // A source that has left as its ability deals the damage is what it last was.
        Node::Filter(Filter::DealtDamageByMatchingThisTurn(_)) => {
            Capability::ReadsDamagedByKinds.bit() | Capability::DamageTriggersReadSource.bit()
        }
        Node::Filter(Filter::BlockedOrBlockedByMatchingThisTurn(_)) => {
            Capability::BlockDeclarationRules.bit()
        }
        Node::Amount(Amount::TimesResolvedThisTurn)
        | Node::Condition(Condition::ActivatedAtLeastThisTurn(_)) => {
            Capability::CountsResolutions.bit()
        }
        Node::Amount(Amount::CommanderCasts(_)) => Capability::CountsCommanderCasts.bit(),
        Node::Filter(Filter::AttackedThisTurn) => Capability::AttackedThisTurn.bit(),
        Node::Filter(Filter::AttackedOrBlockedSinceYourLastUpkeep) => {
            Capability::AttackedOrBlockedSinceUpkeep.bit() | Capability::BlockDeclarationRules.bit()
        }
        Node::Filter(Filter::ActivatedThisTurn) => Capability::ReadsActivated.bit(),
        Node::Filter(Filter::AttackedThisCombat)
        | Node::Condition(Condition::AttackedAlongside(..)) => Capability::AttackedThisCombat.bit(),
        Node::Condition(Condition::AttackedOrBlockedThisCombat(_)) => {
            Capability::CombatDeclarations.bit() | Capability::BlockDeclarationRules.bit()
        }
        Node::Condition(Condition::AttackedBattleThisTurn(_)) => Capability::AttackedBattle.bit(),
        Node::Condition(Condition::DealtCombatDamageToCreatureThisTurn(_)) => {
            Capability::CombatDamagedCreature.bit()
        }
        // "If you cast it", of what triggered: asked of its last known information once it has left.
        Node::Condition(Condition::Cast(Objects::TriggeredOn)) => {
            Capability::RemembersCast.bit() | Capability::ReadsTriggeringController.bit()
        }
        Node::Condition(Condition::Cast(_)) | Node::Filter(Filter::WasCast) => {
            Capability::RemembersCast.bit()
        }
        Node::Filter(Filter::SpellCastOrdinalThisTurn(_)) => {
            Capability::SpellsCast.bit() | Capability::RemembersCastOrdinal.bit()
        }
        Node::Filter(Filter::SameNameAsSpellCastThisTurn) => {
            Capability::TracksSpellNamesCastThisTurn.bit()
        }
        Node::Condition(Condition::CastFrom(..)) | Node::Filter(Filter::CastFrom(_)) => {
            Capability::RemembersCastZone.bit()
        }
        Node::Condition(Condition::EnteredOrCastFromYour(_)) => {
            Capability::RemembersCast.bit()
                | Capability::RemembersCastZone.bit()
                | Capability::RemembersEntryZone.bit()
        }
        Node::Condition(Condition::YouDiscarded(_))
        | Node::Filter(Filter::DiscardedByYouThisTurn) => Capability::Mayhem.bit(),
        // Whether the spell that asks was itself cast tells which of the casts is another one.
        Node::Condition(Condition::CastAnotherOfThisName) => {
            Capability::NamedCastsThisGame.bit() | Capability::RemembersCast.bit()
        }
        Node::Filter(Filter::Stat {
            value: StatValue::SourcePower,
            ..
        }) => Capability::ReadsSourceStats.bit() | Capability::ComparesSourcePower.bit(),
        Node::Filter(
            Filter::Stat {
                value: StatValue::BasePower,
                ..
            }
            | Filter::Stat {
                stat: Stat::BasePower,
                ..
            },
        )
        | Node::Amount(Amount::BasePower(_)) => Capability::ReadsBasePower.bit(),
        Node::Amount(
            Amount::Power(Objects::This)
            | Amount::Toughness(Objects::This)
            | Amount::ManaValue(Objects::This)
            | Amount::Counters(Objects::This, _)
            | Amount::AllCounters(Objects::This)
            | Amount::TimesMutated(_),
        ) => Capability::ReadsSourceStats.bit(),
        Node::Filter(
            Filter::Stat {
                value: StatValue::Amount(_),
                ..
            }
            | Filter::Targets { .. }
            | Filter::EnchantedByAnother,
        ) => Capability::ManaValueAmount.bit(),
        Node::Filter(Filter::AttachedTo(Objects::TriggeredOn | Objects::Carried)) => {
            Capability::SameName.bit() | Capability::ReadsFormerAttachments.bit()
        }
        // The interpreter reads one with a resolution's objects. A target's has its source as X.
        Node::Filter(Filter::InCombatWith(..)) => {
            Capability::SameName.bit()
                | Capability::ManaValueAmount.bit()
                | Capability::ReadsBlocks.bit()
        }
        // The card types or name of a spell that left the stack before the ability resolved.
        Node::Filter(
            Filter::SharesCardTypeWith(Objects::TriggeredOn)
            | Filter::CouldBeTargetedBy(_)
            | Filter::SameNameAs(Objects::TriggeredOn),
        ) => Capability::SameName.bit() | Capability::ReadsDepartedTriggeringSpell.bit(),
        // The types of a permanent that left before the ability resolved (see CR 608.2h).
        Node::Filter(Filter::SharesOneOf(_, Objects::TriggeredOn)) => {
            Capability::SameName.bit() | Capability::ReadsTriggeringController.bit()
        }
        // What a source that left before its ability resolved was (see CR 608.2h).
        Node::Filter(
            Filter::SharesCreatureTypeWithObjects(Objects::This)
            | Filter::SharesColorWithObjects(Objects::This)
            | Filter::CouldEnchant(Objects::This),
        ) => Capability::SameName.bit() | Capability::ReadsSourceStats.bit(),
        // The matchers of a cast and an entry compare names with cards elsewhere.
        Node::Filter(filter @ (Filter::SameNameAs(_) | Filter::SharesOneOf(..)))
            if filter.compares_with_cards() =>
        {
            Capability::SameName.bit()
                | Capability::ManaValueAmount.bit()
                | Capabilities::when(filter.is_named_as_exiled(), Capability::NamesExiledCards)
        }
        Node::Filter(Filter::SameNameAsSplicedOnto(_)) => super::set::SPLICED_NAMES,
        Node::Filter(
            Filter::SameNameAs(_)
            | Filter::SharesCardTypeWith(_)
            | Filter::SharesCreatureTypeWithObjects(_)
            | Filter::SharesColorWithObjects(_)
            | Filter::SharesOneOf(..)
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::OneOf(_)
            | Filter::EnchantableByAll(_)
            | Filter::CouldEnchant(_)
            | Filter::Owned(Players::Target(_) | Players::ThatPlayer)
            | Filter::AttackingPlayer(Players::ThatPlayer)
            | Filter::Chosen(vellum_card::ChosenKind::CardName),
        ) => Capability::SameName.bit(),
        Node::Filter(filter) if filter.reads_defending_player() => {
            Capability::SameName.bit() | Capability::ReadsDefendingPlayer.bit()
        }
        Node::Objects(Objects::Convoked) => Capability::ReadsConvokers.bit(),
        Node::Objects(
            objects @ (Objects::BlockedEarlierBy(_) | Objects::BlockedOrWasBlockedByThisTurn(_)),
        ) => super::turn_facts::blocks_read(objects),
        Node::Objects(Objects::WasAttachedToThis(_) | Objects::WasAttachedToTarget(..)) => {
            Capability::ReadsFormerAttachments.bit()
        }
        Node::Objects(Objects::RevealedBy(_) | Objects::RevealedAsNamed) => {
            Capability::ReadsRevealed.bit()
        }
        Node::Objects(Objects::Paid(_) | Objects::Sacrificed)
        | Node::Amount(Amount::TotalPowerPaid) => Capability::ReadsPaid.bit(),
        Node::Objects(Objects::DestroyedBySpell)
        | Node::Amount(
            Amount::DestroyedThisWay
            | Amount::NontokensExiledThisWay
            | Amount::DestroyedMatching(_)
            | Amount::PowerExiledMatching(_),
        )
        | Node::Condition(Condition::ExiledMatching(_)) => Capability::ReadsDestroyed.bit(),
        Node::Objects(
            Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay,
        )
        | Node::Players(Players::DidntDiscard(_) | Players::DidntDiscardCount { .. })
        | Node::Amount(Amount::DiscardedThisWayBy(_)) => Capability::ReadsKeptObjects.bit(),
        Node::Objects(Objects::Granter) => Capability::ReadsGranter.bit(),
        Node::Objects(Objects::Creator) => Capability::NamesCreator.bit(),
        Node::Objects(Objects::AssimilatedWithThis) => Capability::NamesAssimilated.bit(),
        Node::Filter(Filter::Saddled) => Capability::ReadsSaddled.bit(),
        Node::Filter(Filter::Suspected) => Capability::ReadsSuspected.bit(),
        Node::Filter(Filter::Modified) => Capability::ReadsModified.bit(),
        Node::Condition(Condition::Is(
            Objects::This,
            Filter::Tapped | Filter::Not(Filter::Tapped),
        )) => Capability::ReadsTappedSource.bit(),
        Node::Filter(Filter::CrewedByThisThisTurn) | Node::Amount(Amount::CrewersThisTurn) => {
            Capability::ReadsCrewedBy.bit()
        }
        Node::Filter(Filter::CrewedOrSaddledThisThisTurn) => {
            Capability::ReadsMountedBy.bit() | Capability::ManaValueAmount.bit()
        }
        // The readers that pass the source look for the capability of either filter.
        Node::Filter(Filter::CrewedThisThisTurn) => {
            Capability::ReadsCrewOfThis.bit()
                | Capability::ReadsMountedBy.bit()
                | Capability::ManaValueAmount.bit()
        }
        Node::Filter(Filter::PutIntoGraveyardThisTurn { .. }) => {
            Capability::ReadsGraveyardArrivals.bit()
        }
        Node::Amount(Amount::DamageTakenThisTurn(_)) => {
            Capability::ReadsDamageTaken.bit() | Capability::ReadsSourceStats.bit()
        }
        Node::Filter(Filter::ControlledByDealtCombatDamageBy { .. }) => {
            Capability::CombatDamageDealt.bit()
        }
        // Noted where a game notes any damage dealt to a player.
        Node::Amount(Amount::DamageDealtByThisToPlayerThisTurn(_))
        | Node::Filter(Filter::DealtDamageToYouThisTurn) => {
            Capability::DamageToPlayersBySource.bit() | Capability::DealtDamageThisTurn.bit()
        }
        Node::Amount(Amount::DamageBySourceThisTurn(_)) => Capability::DamageBySource.bit(),
        Node::Amount(Amount::AttacksThisTurn(_))
        | Node::Players(Players::AttackedByThisTurn(_)) => Capability::RemembersAttacks.bit(),
        // An attacker that has left keeps a row, for "if it's attacking the player ...".
        Node::Filter(Filter::AttackingPlayer(Players::MostLife)) => {
            Capability::SameName.bit() | Capability::RemembersAttacks.bit()
        }
        // Combat damage to a player is noted only in a game that counts it.
        Node::Players(Players::LostLifeThisTurn) => Capability::LifeLost.bit(),
        Node::Players(Players::DealtCombatDamageByThisThisTurn)
        | Node::Condition(Condition::DealtCombatDamageByThis(_))
        | Node::Filter(Filter::DealtCombatDamageToYouThisTurn) => {
            Capability::ReadsDamagedPlayers.bit() | Capability::CombatDamageDealt.bit()
        }
        Node::Objects(Objects::DrawnThisTurn(_)) => Capability::DrawnMemo.bit(),
        Node::Filter(Filter::Chosen(_) | Filter::ChosenNumberIs(_))
        | Node::Players(Players::Chosen)
        | Node::Amount(Amount::ChosenNumber) => Capability::ReadsChosen.bit(),
        // "Its owner" of a token that has ceased to exist is kept with its last-known row.
        Node::Players(
            Players::ControllerOf(Objects::TriggeredOn)
            | Players::OwnerOf(Objects::This | Objects::TriggeredOn | Objects::TriggeredOnIn(_)),
        )
        | Node::Amount(
            // A reflexive ability's carried object is the one it names as triggered on.
            Amount::Power(Objects::TriggeredOn | Objects::Carried)
            | Amount::Toughness(Objects::TriggeredOn)
            | Amount::AllCounters(Objects::TriggeredOn)
            | Amount::Counters(Objects::TriggeredOn, _),
        ) => Capability::ReadsTriggeringController.bit(),
        // "Its mana value" or the mana symbols in its mana cost, of a permanent or a spell that left
        // before the ability resolved, and whether it shares a card type with other objects.
        Node::Amount(
            Amount::ManaValue(Objects::TriggeredOn | Objects::Carried)
            | Amount::ManaSymbols {
                objects: Objects::TriggeredOn,
                ..
            },
        )
        | Node::Condition(Condition::Is(Objects::TriggeredOn, Filter::SharesCardTypeWith(_))) => {
            Capability::ReadsTriggeringController.bit()
                | Capability::ReadsDepartedTriggeringSpell.bit()
        }
        Node::PlacedCounter(kind) => counter_capabilities(kind),
        Node::Condition(condition) => facts_of_the_turn(condition),
        Node::Filter(filter) => object_history(filter),
        Node::Amount(_) | Node::Objects(_) | Node::Players(_) => devoured_facts(node),
    }
}

/// The conditions of the keywords whose costs `ability` gives spells ([`Governed::KeyedCost`]),
/// always or by an effect of its own, as freerunning's when a card gives it: walking the ability
/// does not visit them.
fn given_cost_conditions(ability: &Ability) -> Vec<&'static Condition> {
    let mut found = Vec::new();
    let Ok(()) = ability.try_for_each_rule(|rule| {
        if let Governed::KeyedCost { keyword, .. } = rule.what {
            found.extend(keyword.condition());
        }
        Ok::<(), core::convert::Infallible>(())
    });
    found
}

/// The conditions of the keywords whose costs `def` prints ([`CastingOption::Keyed`]) or gives
/// spells ([`given_cost_conditions`]), which walking the definition does not visit.
fn keyword_conditions(def: &CardDef) -> impl Iterator<Item = &'static Condition> + '_ {
    def.faces.iter().flat_map(|face| {
        let printed = (face.casting.iter()).filter_map(|option| option.cost_keyword()?.condition());
        let abilities = face.abilities.iter().chain(face.grants);
        printed.chain(abilities.flat_map(given_cost_conditions))
    })
}

/// The counts of the spans the cards of `defs` read ([`Amount::Tally`]), for the table to
/// give each a place ([`crate::trackers::Tallies`]), and whether a static ability reads one as
/// its layer applies or as the layers find the rule changes in force for each player. A tally compared only for whether it happened this turn is read from
/// its flag and needs no place ([`Tally::reads_flag`]). It looks where the capabilities are
/// found ([`facts_read_by`]): each face's abilities and granted abilities, the conditions of
/// the face, its casting options and the keywords whose costs it gives spells, and the abilities
/// those options trigger.
pub(in crate::table) fn tallies_read(defs: &[&CardDef]) -> (Vec<(Count, Span)>, bool) {
    let mut reads = Vec::new();
    let mut layers = false;
    for face in defs.iter().flat_map(|def| def.faces) {
        for ability in face.abilities.iter().chain(face.grants) {
            if ability
                .trigger()
                .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::Expends(_)))
                && !reads.contains(&(Count::ManaSpentOnSpells, Span::ThisTurn))
            {
                reads.push((Count::ManaSpentOnSpells, Span::ThisTurn));
            }
            if ability.rule().is_some_and(|rule| {
                matches!(
                    rule.what,
                    Governed::Equip(EquipRule::FirstIsFree | EquipRule::FirstEachTurnIsFree)
                )
            }) && !reads.contains(&(Count::EquipActivations, Span::ThisTurn))
            {
                reads.push((Count::EquipActivations, Span::ThisTurn));
            }
            let first_of_artifacts = |rule: &vellum_card::RuleChange| {
                (rule.what.ability_cost())
                    .is_some_and(|(cost, _)| cost.only == CostedAbilities::FirstEachTurn)
            };
            if ability.rule().is_some_and(first_of_artifacts)
                && !reads.contains(&(Count::ArtifactActivations, Span::ThisTurn))
            {
                reads.push((Count::ArtifactActivations, Span::ThisTurn));
            }
            if (ability.rule()).is_some_and(super::rule_facts::counts_own_creatures_aimed) {
                read_this_turn(&mut reads, Count::OwnCreatureAimed);
            }
            if (ability.rule()).is_some_and(super::rule_facts::counts_power_ups) {
                read_this_turn(&mut reads, Count::PowerUpActivations);
            }
            if super::rule_facts::caps_ventures(ability) {
                read_this_turn(&mut reads, Count::Ventures);
            }
            super::rule_facts::first_time_tallies(ability, &mut reads);
            let mut seen = false;
            ability.walk(&mut tally_reader(&mut reads, &mut seen));
            // The rule changes in force for each player are found with the layers.
            let changes_players = ability.rule().is_some_and(|rule| {
                matches!(
                    rule.what,
                    Governed::Player(_) | Governed::PlayerProtection(_)
                ) || matches!(
                    rule.players,
                    Players::OpponentsWhoAttackedYou | Players::OpponentsWho(_)
                )
            });
            if seen && (ability.layer().is_some() || changes_players)
                || tallies::player_rule_asks_tally(ability)
            {
                layers = true;
            }
            // Read as a spell given the cost is cast, not as the layers apply.
            for condition in given_cost_conditions(ability) {
                condition.walk(&mut tally_reader(&mut reads, &mut false));
            }
        }
        for condition in [face.cast_condition, face.flash_if].into_iter().flatten() {
            let mut seen = false;
            condition.walk(&mut tally_reader(&mut reads, &mut seen));
        }
        for option in face.casting {
            let condition = (option.stated_condition())
                .or_else(|| option.cost_keyword().and_then(CostKeyword::condition));
            if let Some(condition) = condition {
                let mut seen = false;
                condition.walk(&mut tally_reader(&mut reads, &mut seen));
            }
            if let Some((_, ability)) = option.trigger() {
                let mut seen = false;
                ability.walk(&mut tally_reader(&mut reads, &mut seen));
            }
        }
    }
    (reads, layers)
}

/// What the cards of `defs` ask about what happened earlier in the turn: the filters of the
/// spells cast ([`Condition::CastSpellThisTurn`], [`Condition::FirstCastThisTurn`]), of the
/// attackers declared ([`Condition::AttackedWith`], [`Condition::AttackedWithThisCombat`]), of the sources that dealt a player combat
/// damage ([`Condition::DealtCombatDamageBy`], [`Condition::DealtCombatDamageWith`],
/// [`Condition::DealtCombatDamageWithTypeOfThis`]), of the permanents that entered
/// ([`Condition::EnteredThisTurnUnder`], [`Condition::EnteredLastTurnUnder`]) and of those sacrificed
/// ([`Condition::SacrificedThisTurn`]), of the creatures that crewed a Vehicle
/// ([`Condition::CrewedThisTurnBy`]), the moves between zones that a tally
/// counts ([`Tally::ZoneMoves`]), the kinds of counter removed from permanents
/// ([`Tally::CountersRemoved`]), the filters by which a card counts the sources that dealt a
/// player combat damage ([`Filter::ControlledByDealtCombatDamageBy`]) or the creatures a player
/// attacked with ([`Condition::AttackedWithAtLeast`]), the permanents a player put a counter on
/// ([`Condition::PutCounterOnThisTurn`]), and those by which one
/// counts the permanents a player sacrificed ([`Tally::SacrificedMatching`]), each once, in the
/// order the cards name them. No game is played with more of the last four than there are places
/// for ([`crate::trackers::MOVE_PLACES`], [`crate::trackers::REMOVED_KIND_PLACES`],
/// [`crate::trackers::MET_PLACES`], [`crate::trackers::SACRIFICED_FILTER_PLACES`]). What each
/// face asks as its spell becomes cast ([`crate::trackers::AskedAsCast`]) is found with them.
#[allow(clippy::too_many_lines, reason = "one arm per kind of filter")]
pub(in crate::table) fn history_filters(defs: &[&CardDef]) -> Result<HistoryFilters, TableError> {
    fn add(filters: &mut Vec<&'static Filter>, filter: &'static Filter) {
        if !filters.contains(&filter) {
            filters.push(filter);
        }
    }
    let mut found = HistoryFilters {
        as_cast: AsCast::asked_by(defs)?,
        cycled: super::turn_facts::asking_cycles(defs),
        named_casts: super::turn_facts::asking_named_casts(defs),
        ..HistoryFilters::default()
    };
    for def in defs {
        let mut visit = |node: Node<'_>| match node {
            Node::Condition(&Condition::CastSpellThisTurn(_, filter)) => {
                add(&mut found.cast, filter);
            }
            Node::Condition(
                &(Condition::AttackedWith(_, filter)
                | Condition::AttackedWithThisCombat(_, filter)),
            ) => {
                add(&mut found.attack, filter);
            }
            Node::Condition(
                &(Condition::DealtCombatDamageBy { sources, .. }
                | Condition::DealtCombatDamageWith { sources, .. }),
            ) => {
                add(&mut found.damager, sources);
            }
            Node::Condition(
                &(Condition::EnteredThisTurnUnder {
                    filter, another, ..
                }
                | Condition::EnteredLastTurnUnder {
                    filter, another, ..
                }),
            ) => {
                add(&mut found.entry, filter);
                found.ranks_entries |= another;
            }
            Node::Condition(&Condition::SacrificedThisTurn(_, filter)) => {
                add(&mut found.sacrifice, filter);
            }
            Node::Condition(&Condition::PutCounterOnThisTurn(_, filter)) => {
                add(&mut found.countered, filter);
            }
            Node::Condition(&Condition::AttackedWithAtLeast(_, filter, _)) => {
                found.count_once(Met::Attacked(filter));
            }
            Node::Condition(&Condition::CrewedThisTurnBy(filter)) => {
                add(&mut found.crewer, filter);
            }
            Node::Condition(Condition::FirstTimeTappedThisTurn(_))
                if !found.met.contains(&Met::BecameTapped) =>
            {
                found.met.push(Met::BecameTapped);
            }
            Node::Filter(&filter) => {
                Met::add_asked(filter, &mut found.met);
                if let Filter::ControlledByDealtCombatDamageBy { sources, .. } = filter {
                    found.count_once(Met::DealtCombatDamage(sources));
                }
            }
            Node::Amount(&Amount::Tally(_, Tally::ZoneMoves(moves), _))
                if !found.moves.contains(&moves) =>
            {
                found.moves.push(moves);
            }
            Node::Amount(&Amount::Tally(_, Tally::SacrificedMatching(filter), _)) => {
                add(&mut found.sacrificed, filter);
            }
            Node::Amount(&Amount::Tally(_, Tally::GreatestCastManaValue(filter), _)) => {
                add(&mut found.greatest_casts, filter);
            }
            Node::Amount(&Amount::Tally(_, Tally::CountersRemoved(kind), _))
                if !found.removed.contains(&kind) =>
            {
                found.removed.push(kind);
            }
            Node::Condition(&Condition::FirstCastThisTurn {
                filters,
                besides_this,
            }) => {
                for filter in filters {
                    add(&mut found.cast, filter);
                }
                found.first_casts = true;
                found.ranks_casts |= besides_this;
            }
            Node::Amount(_)
            | Node::Condition(_)
            | Node::Objects(_)
            | Node::Players(_)
            | Node::PlacedCounter(_) => {}
        };
        def.walk(&mut visit);
        for condition in keyword_conditions(def) {
            condition.walk(&mut visit);
        }
        for filter in own_types::asked_by(def) {
            add(&mut found.damager, filter);
        }
        super::rule_facts::add_first_arrivals(def, &mut found.moves);
        if found.moves.len() > crate::trackers::MOVE_PLACES
            || found.removed.len() > crate::trackers::REMOVED_KIND_PLACES
            || found.met_counts.len() > crate::trackers::MET_PLACES
            || found.sacrificed.len() > crate::trackers::SACRIFICED_FILTER_PLACES
            || found.greatest_casts.len() > crate::trackers::GREATEST_CAST_PLACES
        {
            return Err(TableError::Rule {
                card: def.name,
                unchecked: Unchecked::Rules,
            });
        }
    }
    Ok(found)
}

/// The filter of each [`Tally::EnteredMatching`] tally, each once, up to
/// [`crate::trackers::ENTERED_FILTER_PLACES`].
pub(in crate::table) fn entered_filters(
    defs: &[&CardDef],
) -> Result<Vec<&'static Filter>, TableError> {
    let mut filters = Vec::new();
    for def in defs {
        def.walk(&mut |node| {
            if let Node::Amount(&Amount::Tally(_, Tally::EnteredMatching(filter), _)) = node
                && !filters.contains(&filter)
            {
                filters.push(filter);
            }
        });
        if filters.len() > crate::trackers::ENTERED_FILTER_PLACES {
            return Err(TableError::Rule {
                card: def.name,
                unchecked: Unchecked::Rules,
            });
        }
    }
    Ok(filters)
}

pub(super) fn is_counter_payment(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::GetPoison(_)
    )
}

/// Capabilities needed by the mana part of `ability`'s cost.
fn mana_facts(ability: &Ability) -> Capabilities {
    let cost = ability.cost();
    let dynamic = cost.generic_amounts().next().is_some() || cost.is_paid_card_mana_cost();
    let snow = cost.mana.snow() > 0 || spends_snow_as_any_color(ability);
    Capabilities::when(dynamic, Capability::GivesCardAbilities)
        | Capabilities::when(snow, Capability::MarksMana)
}
