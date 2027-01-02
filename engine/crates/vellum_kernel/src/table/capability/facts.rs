//! The game facts tracked for an ability that reads them.
//!
//! Implements: none. Finds the state a game's abilities read.

use vellum_card::{
    Ability, AbilityKind, Amount, Condition, CostPart, Exact, Filter, Limit, Node, Objects,
    PaidAmount, Players, Replacement, Stat, StatValue, TargetSpec, Trigger, TriggerEvent, Zone,
};

mod departed;
mod history;
pub(in crate::table) use history::{entered_filters, history_filters, tallies_read};
mod own_types;
mod tallies;
mod targets;
mod triggers;
mod x;

use departed::departed_characteristics;
use tallies::devoured_facts;
use targets::kept_target_facts;
use triggers::{
    abilities_watched, cast_facts, counts_a_zone_change_once, draw_facts, limit_facts, of_damage,
    source_and_phase_facts,
};
use x::x_facts;

use super::keywords::counter_capabilities;
use super::rule_facts::facts_read_by_rule;
use super::turn_facts::{facts_of_the_turn, object_history, reads_renowned, tally_capabilities};
use super::{Capabilities, Capability};
use crate::mana_memory::marks::spends_snow_as_any_color;
use crate::trackers::TurnFlag;

/// What an ability reads to change the dice a player rolls. "Do this only once each turn" said of
/// changing a result, or of rolling dice again, counts its uses, and an exchange reads the base power
/// and toughness.
fn die_facts(ability: &Ability) -> Capabilities {
    match ability.replacement().map(|r| r.rewrite) {
        Some(
            vellum_card::Rewrite::AdjustDie {
                once_each_turn: true,
                ..
            }
            | vellum_card::Rewrite::PaidRerollOnce(_),
        ) => Capability::AbilityUsedThisTurn.bit(),
        Some(vellum_card::Rewrite::ExchangeDieWithBasePt { .. }) => {
            Capability::ReadsBasePower.bit()
        }
        _ => Capabilities::NONE,
    }
}

/// The facts an ability reads and the counter capabilities of any counters it places, whether
/// they appear in its body, its modes, its replacement effect or its conditions.
pub(super) fn facts_read_by(ability: &Ability) -> Capabilities {
    let mut found = ability
        .rule()
        .map_or(Capabilities::NONE, facts_read_by_rule);
    found |= x_facts(ability) | damaged_player_target_facts(ability);
    found |= kept_target_facts(ability);
    if let Some(vellum_card::CommanderKeyword::TaxPaidInLife(_)) = ability.commander_keyword_of() {
        found |= Capability::CommanderTaxInLife.bit();
    }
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
    if ability.explores_or_connives_after_leaving() {
        found |= Capability::ExploresAfterLeaving.bit();
    }
    if let Some(trigger) = ability.trigger() {
        found |= source_and_phase_facts(trigger);
    }
    found |= Capabilities::when(ability.is_for_others(), Capability::OpponentsActivate);
    // The controller of a permanent that another player taps for mana chooses the type of what an
    // Aura adds as the activation runs.
    found |= Capabilities::when(
        ability.is_for_others() && ability.kind() == AbilityKind::Mana,
        Capability::ManaReplacementOrder,
    );
    found |= cost_facts(ability) | mana_facts(ability);
    if ability.limit() != Limit::None
        || ability.kind() == AbilityKind::Activated && ability.condition().is_some()
    {
        found |= limit_facts(
            ability.limit(),
            ability.trigger().map(|trigger| trigger.event),
        );
    }
    found |= die_facts(ability);
    let origin = (ability.trigger()).is_some_and(Trigger::reads_cast_zone)
        || matches!(
            ability.replacement(),
            Some(vellum_card::Replacement {
                replaces: vellum_card::Replaced::EntersNotCastFromHand(_),
                ..
            })
        );
    found |= Capabilities::when(origin, Capability::RemembersCastZone);
    // A copy of a card that was cast remembers it, so it was played.
    let played = matches!(
        ability.replacement(),
        Some(vellum_card::Replacement {
            replaces: vellum_card::Replaced::EntersPlayed(_),
            ..
        })
    );
    found |= Capabilities::when(played, Capability::RemembersCast);
    // Who puts a permanent there, the caster of a permanent spell among them.
    let owes = matches!(
        ability.replacement(),
        Some(vellum_card::Replacement {
            replaces: vellum_card::Replaced::EntersFor { .. },
            ..
        })
    );
    found |= Capabilities::when(owes, Capability::OwesSacrifices);
    found |= Capabilities::when(owes, Capability::NotesPutters);
    found |= Capabilities::when(owes, Capability::RemembersCast);
    if (ability.trigger()).is_some_and(counts_a_zone_change_once) {
        found |= Capability::BatchedZoneTriggers.bit();
        found |= Capabilities::when(
            (ability.trigger()).is_some_and(Trigger::is_batched_entry),
            Capability::BatchedEntries,
        );
        found |= Capabilities::when(ability.counts_entrants(), Capability::CountsEntrants);
        found |= Capabilities::when(ability.names_entrants(), Capability::CarriesEntrants);
        found |= Capabilities::when(
            ability.copies_card_that_left(),
            Capability::CarriesCardsThatLeftGraveyard,
        );
    }
    found |= Capabilities::when(
        ability.names_the_entrants_controller(),
        Capability::NamesEntrantsController,
    );
    found |= of_damage(ability) | super::targets::excess(ability) | reads_renowned(ability);
    if let Some(trigger) = ability.trigger() {
        if trigger.delayed
            && trigger.event == vellum_card::TriggerEvent::PlayerLoses
            && !matches!(
                trigger.subject,
                vellum_card::Subject::A(vellum_card::Filter::Any)
            )
        {
            found |= Capability::CarriesEntrants.bit();
        }
        // "Whenever you cast a spell or activate an ability" watches by its second event.
        for event in trigger.events() {
            found |= abilities_watched(event.event) | cast_facts(event) | draw_facts(event);
            found |= Capabilities::when(
                event.is_of_creatures_together(),
                Capability::WatchesCreaturesTogether,
            );
        }
    }
    if ability.modes().is_some_and(|modal| modal.choose.unchosen) || ability.chooses_unchosen() {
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
                TriggerEvent::LosesLife
                    | TriggerEvent::LosesExactLife(_)
                    | TriggerEvent::Exactly(Exact::LifeLostToEffect { .. })
                    | TriggerEvent::OpponentsLostLifeTogether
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
        || ability.target_reduction().is_some()
        || ability.cost().reads_target();
    // Each of several permanents a cost tapped is carried as an entrant is, so its last known
    // information is kept too.
    Capabilities::when(reduced, Capability::AbilityCostReduction)
        | Capabilities::when(ability.reads_each_paid(), Capability::CarriesEntrants)
        | Capabilities::when(ability.reads_exiled_spell(), Capability::ReadsDepartedSpell)
        // The spell remembers the opponent who chose its mode as a value that it chose.
        | Capabilities::when(ability.is_mode_chosen_by_opponent(), Capability::ReadsChosen)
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
    use crate::static_ability::{
        reads_keywords_in_layer_6, reads_mana_abilities, reads_player_counters,
    };
    let mana = reads_mana_abilities(spec);
    let keywords = reads_keywords_in_layer_6(spec);
    let counters = reads_player_counters(spec);
    let toughness = crate::static_ability::reads_own_toughness(spec);
    Capabilities::when(keywords, Capability::ReadsKeywordsInLayer6)
        | Capabilities::when(counters, Capability::LayersReadPlayerCounters)
        | Capabilities::when(mana, Capability::LayersReadManaAbilities)
        | Capabilities::when(toughness, Capability::LayersReadToughness)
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

fn facts_read_by_node(node: Node<'_>, works_on_stack: bool) -> Capabilities {
    match node {
        Node::Condition(
            Condition::CardsAboveInGraveyard(..) | Condition::CardDirectlyAboveInGraveyard(..),
        ) => Capability::ArrangesGraveyard.bit(),
        Node::Condition(Condition::AbilityNotUsedThisTurn) => Capability::AbilityUsedThisTurn.bit(),
        Node::Condition(Condition::CameUnderControlThisTurn)
        | Node::Filter(Filter::CameUnderControlThisTurn) => Capability::ReadsControlTurn.bit(),
        Node::Condition(Condition::TurnsBegun(..)) => Capability::TurnsBegun.bit(),
        Node::Condition(Condition::BegunExtraTurnThisGame(_)) => Capability::BegunExtraTurn.bit(),
        Node::Condition(Condition::StartingDeckAtLeast(_)) => Capability::ReadsStartingDeck.bit(),
        Node::Condition(Condition::EchoDue) => Capability::Echo.bit(),
        Node::Condition(Condition::ExploitedByThis) => Capability::AsksExploited.bit(),
        Node::Condition(Condition::EnteredWithThisAbility) => {
            Capability::ChecksEnteredWithAbility.bit()
        }
        Node::Amount(Amount::LifeAsTurnBegan(_)) => Capability::BeganLife.bit(),
        Node::Amount(Amount::UntappedLandsAsTurnBegan(_))
        | Node::Condition(Condition::StartedTurnUntapped(_)) => {
            Capability::BeganUntappedLands.bit()
        }
        Node::Condition(Condition::EnteredThisTurn(_)) | Node::Filter(Filter::EnteredThisTurn) => {
            Capability::EnteredThisTurn.bit()
        }
        Node::Condition(
            Condition::FirstCountersThisTurn(_)
            | Condition::FirstCountersOfKindThisTurn(..)
            | Condition::ReceivedCounterThisTurn(_),
        ) => Capability::FirstCounters.bit(),
        Node::Amount(Amount::Devotion { .. }) => Capability::Devotion.bit(),
        Node::Amount(Amount::Party(_)) => Capability::CountsParty.bit(),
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
            | Amount::InstantsAndSorceriesCastBefore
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
        Node::Amount(Amount::Paid(PaidAmount::TimesReplicated)) => Capability::Replicate.bit(),
        Node::Amount(Amount::Paid(PaidAmount::EmergeToughness)) => {
            Capability::ReadsEmergeToughness.bit()
        }
        Node::Amount(Amount::ManaValue(Objects::This)) if works_on_stack => {
            Capability::ReadsDepartedSpell.bit()
        }
        // "That spell's colors", "if it is a Lesson": kept as it leaves the stack (see CR 608.2h).
        Node::Amount(
            Amount::ColorsOf(Objects::TriggeredOn)
            | Amount::Paid(PaidAmount::TimesKickedOf(_))
            | Amount::TriggeringX
            | Amount::GenericInCost(Objects::TriggeredOn)
            | Amount::TriggeringTargets,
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
        Node::Amount(Amount::PlayersLost) => Capability::PlayersLost.bit(),
        Node::Amount(Amount::PlayersAttacked) => Capability::CountsPlayersAttacked.bit(),
        Node::Amount(Amount::Paid(PaidAmount::CrewPaymentCount)) => {
            Capability::CountsCrewPayment.bit()
        }
        Node::Condition(Condition::HadToAttackThisCombat(_)) => {
            Capability::ReadsForcedAttacks.bit()
        }
        Node::Amount(Amount::Paid(PaidAmount::ColorsSpent | PaidAmount::ActivationColorsSpent))
        | Node::Filter(Filter::SharesColorWithActivationMana) => Capability::ColorsSpent.bit(),
        // What was spent on a spell countered in response is kept as it leaves (see CR 608.2h).
        Node::Amount(Amount::Paid(PaidAmount::ColorsSpentOf(Objects::TriggeredOn))) => {
            Capability::ColorsSpent.bit()
                | Capability::ColorsSpentOnAnySpell.bit()
                | Capability::ReadsDepartedTriggeringSpell.bit()
        }
        Node::Amount(Amount::Paid(PaidAmount::ColorsSpentOf(_))) => {
            Capability::ColorsSpent.bit() | Capability::ColorsSpentOnAnySpell.bit()
        }
        Node::Amount(Amount::Paid(
            PaidAmount::ManaSpentFrom { .. }
            | PaidAmount::ManaSpentFromType { .. }
            | PaidAmount::ActivationManaFrom(_)
            | PaidAmount::SnowManaSpent,
        ))
        | Node::Condition(
            Condition::ActivationSpentFrom(_)
            | Condition::SpentSnowMana
            | Condition::SpentSnowManaOfSpellsColor,
        )
        | Node::Filter(Filter::PaidWithManaFrom(_)) => Capability::MarksMana.bit(),
        Node::Amount(Amount::Paid(
            PaidAmount::ManaSpent(Objects::This) | PaidAmount::ColorSpentOnX(_),
        ))
        | Node::Condition(Condition::SpentMana(_)) => Capability::ManaSpent.bit(),
        // What was spent on a spell countered in response is kept as it leaves (see CR 608.2h).
        Node::Amount(Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn))) => {
            Capability::ManaSpent.bit()
                | Capability::ManaSpentOnAnySpell.bit()
                | Capability::ReadsDepartedTriggeringSpell.bit()
        }
        // Of every permanent that entered together, whichever spells they were, so each spell
        // records what was spent on it and the permanent it becomes remembers that. So too of one
        // color: a permanent that enters as a copy counts what was spent on the card that became
        // it, which does not read it itself.
        Node::Amount(Amount::Paid(
            PaidAmount::ManaSpentOnEntrants | PaidAmount::ColorSpent(..),
        )) => {
            Capability::ManaSpent.bit()
                | Capability::ManaSpentOnAnySpell.bit()
                | Capability::EntersReadingManaSpent.bit()
        }
        Node::Amount(Amount::Paid(PaidAmount::ManaSpent(_))) => {
            Capability::ManaSpent.bit() | Capability::ManaSpentOnAnySpell.bit()
        }
        Node::Condition(Condition::DrewInDrawStep(_)) => Capability::DrewInDrawStep.bit(),
        Node::Filter(Filter::DealtDamageThisTurn) => Capability::PermanentDamaged.bit(),
        Node::Filter(Filter::DealtNoncombatDamageThisTurn) => Capability::NoncombatDamaged.bit(),
        Node::Filter(Filter::HasDealtDamage) => Capability::DealtDamageMark.bit(),
        Node::Filter(Filter::HasDealtCombatDamage) => Capability::ReadsDealtCombatDamage.bit(),
        Node::Filter(Filter::DealtDamageAsSourceThisTurn) => Capability::RecordsDamageSources.bit(),
        // Read by the source's identity, which each damaged permanent remembers.
        Node::Filter(filter) if filter.is_dealt_damage_by_kept() => {
            Capability::ReadsDamagedBy.bit()
                | Capability::DamagedByCarried.bit()
                | Capabilities::when(
                    filter.is_dealt_damage_by_target(),
                    Capability::ReadsDamagedPlayers,
                )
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
        Node::Filter(Filter::EnlistedThisCombat) => Capability::EnlistedThisCombat.bit(),
        Node::Filter(Filter::TurnedUpThisTurn) => Capability::TurnedUpThisTurn.bit(),
        Node::Condition(Condition::AttackedOrBlockedThisCombat(_)) => {
            Capability::CombatDeclarations.bit() | Capability::BlockDeclarationRules.bit()
        }
        Node::Condition(Condition::AttackedBattleThisTurn(_)) => Capability::AttackedBattle.bit(),
        Node::Condition(Condition::DealtCombatDamageToCreatureThisTurn(_)) => {
            Capability::CombatDamagedCreature.bit()
        }
        Node::Condition(Condition::OneSourceDealtAtLeast(_)) => {
            Capability::DamageByControlledSource.bit()
        }
        Node::Condition(Condition::DamagedAnotherCreatureThisTurn(_)) => {
            Capability::DamagedAnotherCreature.bit()
        }
        // "If you cast it", of what triggered: asked of its last known information once it has left.
        Node::Condition(
            Condition::Cast(Objects::TriggeredOn) | Condition::WasCast(Objects::TriggeredOn),
        ) => Capability::RemembersCast.bit() | Capability::ReadsTriggeringController.bit(),
        Node::Condition(Condition::Cast(_) | Condition::WasCast(_) | Condition::EnteredUncast)
        | Node::Filter(Filter::WasCast) => Capability::RemembersCast.bit(),
        // A copy of a card that was cast is a token, which only the first says was cast.
        Node::Filter(Filter::CastThisTurnByYou) => {
            Capability::RemembersCast.bit() | Capability::NotesCasters.bit()
        }
        Node::Filter(Filter::SpellCastOrdinalThisTurn(
            vellum_card::CastNumber::ByCasterPaidFrom(_, _),
        )) => Capability::MarksMana.bit() | Capability::TracksSpellCasts.bit(),
        Node::Filter(Filter::SpellCastOrdinalThisTurn(_)) => {
            Capability::SpellsCast.bit() | Capability::RemembersCastOrdinal.bit()
        }
        // Its colors are noted as each spell becomes cast.
        Node::Filter(Filter::SharesColorWithLastSpellCast) => Capability::TracksSpellCasts.bit(),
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
        Node::Filter(Filter::GraveArrival(vellum_card::GraveArrival::Surveilled)) => {
            Capability::ReadsSurveilledGraveyard.bit()
        }
        Node::Filter(Filter::GraveArrival(vellum_card::GraveArrival::Milled)) => {
            Capability::ReadsMilledGraveyard.bit()
        }
        Node::Filter(Filter::GraveArrival(vellum_card::GraveArrival::DiscardedOrFromLibrary)) => {
            Capability::Mayhem.bit() | Capability::ReadsGraveyardArrivals.bit()
        }
        // Whether the spell that asks was itself cast tells which of the casts is another one.
        Node::Condition(Condition::CastAnotherOfThisName) => {
            Capability::NamedCastsThisGame.bit() | Capability::RemembersCast.bit()
        }
        Node::Filter(Filter::Stat {
            value: StatValue::SourcePower,
            ..
        }) => Capability::ReadsSourceStats.bit() | Capability::ComparesSourcePower.bit(),
        Node::Amount(Amount::BasePower(Objects::This)) => {
            Capability::ReadsBasePower.bit() | Capability::ReadsSourceStats.bit()
        }
        Node::Amount(Amount::BasePower(Objects::TriggeredOn)) => {
            Capability::ReadsBasePower.bit() | Capability::ReadsTriggeringController.bit()
        }
        Node::Filter(
            Filter::Stat {
                value: StatValue::BasePower,
                ..
            }
            | Filter::Stat {
                stat: Stat::BasePower | Stat::BaseToughness,
                ..
            },
        )
        | Node::Amount(Amount::BasePower(_)) => Capability::ReadsBasePower.bit(),
        Node::Amount(
            Amount::Power(Objects::This)
            | Amount::Toughness(Objects::This)
            | Amount::ManaValue(Objects::This)
            | Amount::TypeWordCount(Objects::This)
            | Amount::Counters(Objects::This, _)
            | Amount::AllCounters(Objects::This)
            | Amount::Distinct(vellum_card::Quality::CounterKind, Objects::This)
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
        Node::Filter(Filter::InCombatWith(..) | Filter::AttackingSameAs(_)) => {
            Capability::SameName.bit()
                | Capability::ManaValueAmount.bit()
                | Capability::ReadsBlocks.bit()
        }
        // The card types or name of a spell that left the stack before the ability resolved.
        Node::Filter(
            Filter::SharesCardTypeWith(Objects::TriggeredOn) | Filter::CouldBeTargetedBy(_),
        ) => Capability::SameName.bit() | Capability::ReadsDepartedTriggeringSpell.bit(),
        // And the name of a permanent that left, as "that creature" of a leaves trigger has.
        Node::Filter(Filter::SameNameAs(Objects::TriggeredOn)) => {
            Capability::SameName.bit()
                | Capability::ReadsDepartedTriggeringSpell.bit()
                | Capability::ReadsTriggeringController.bit()
        }
        // The types or colors of a permanent that left before the ability resolved (see CR 608.2h).
        Node::Filter(
            Filter::SharesOneOf(_, Objects::TriggeredOn)
            | Filter::SharesColorWithObjects(Objects::TriggeredOn)
            | Filter::SharesCreatureTypeWithObjects(Objects::TriggeredOn),
        ) => Capability::SameName.bit() | Capability::ReadsTriggeringController.bit(),
        // What a source that left before its ability resolved was (see CR 608.2h).
        Node::Filter(
            Filter::SharesCreatureTypeWithObjects(Objects::This)
            | Filter::SharesColorWithObjects(Objects::This)
            | Filter::SharesOneOf(_, Objects::This)
            | Filter::CouldEnchant(Objects::This),
        ) => Capability::SameName.bit() | Capability::ReadsSourceStats.bit(),
        Node::Filter(Filter::SharesCreatureTypeWithObjects(Objects::Convoked)) => {
            Capability::SameName.bit() | Capability::ReadsDepartedConvokers.bit()
        }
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
            | Filter::Whose(Players::ControllerOf(_))
            | Filter::AttackingPlayer(Players::ThatPlayer | Players::DefendingPlayer)
            | Filter::Chosen(vellum_card::ChosenKind::CardName),
        ) => Capability::SameName.bit(),
        Node::Filter(filter) if filter.reads_defending_player() => {
            Capability::SameName.bit() | Capability::ReadsDefendingPlayer.bit()
        }
        Node::Objects(Objects::Convoked) => Capability::ReadsConvokers.bit(),
        Node::Objects(
            objects @ (Objects::BlockedEarlierBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::BlockedThisTurnBy(_)),
        ) => super::turn_facts::blocks_read(objects),
        Node::Objects(Objects::WasAttachedToThis(_) | Objects::WasAttachedToTarget(..)) => {
            Capability::ReadsFormerAttachments.bit()
        }
        Node::Objects(Objects::RevealedBy(_) | Objects::RevealedAsNamed) => {
            Capability::ReadsRevealed.bit()
        }
        Node::Objects(Objects::Paid(_) | Objects::ExiledForThisCost | Objects::Sacrificed)
        | Node::Amount(Amount::Paid(PaidAmount::TotalPowerPaid) | Amount::SacrificedMatching(_)) => {
            Capability::ReadsPaid.bit()
        }
        Node::Objects(Objects::DestroyedBySpell)
        | Node::Amount(
            Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::GreatestMovedManaValue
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
            | Objects::PutIntoGraveyardThisWay
            | Objects::CreatedThisWay,
        )
        | Node::Players(Players::DidntDiscard(_) | Players::DidntDiscardCount { .. })
        | Node::Amount(Amount::DiscardedThisWayBy(_)) => Capability::ReadsKeptObjects.bit(),
        // Its cards' power is what each last was on the battlefield (see CR 608.2h).
        Node::Objects(Objects::MovedForPlayer(_)) => {
            Capability::ReadsKeptObjects.bit()
                | Capability::ReadsMovedForPlayer.bit()
                | Capability::ReadsDestroyed.bit()
        }
        Node::Amount(Amount::ManaValue(Objects::Each)) => Capability::ReadsMovedPermanents.bit(),
        Node::Objects(Objects::Granter) => Capability::ReadsGranter.bit(),
        Node::Objects(Objects::Creator) => Capability::NamesCreator.bit(),
        Node::Objects(Objects::AssimilatedWithThis) => Capability::NamesAssimilated.bit(),
        Node::Objects(Objects::DiedThisTurnDamagedByThis) => {
            Capability::NamesDamagedDead.bit() | Capability::ReadsDamagedBy.bit()
        }
        Node::Objects(Objects::NotedByThisStill(_)) => Capability::LinksCountersPut.bit(),
        Node::Filter(Filter::Saddled) => Capability::ReadsSaddled.bit(),
        // A target's reader passes the source as X, and a source that left is read as it was.
        Node::Filter(Filter::TargetedByAbilityOf(_)) => {
            Capability::SameName.bit()
                | Capability::ManaValueAmount.bit()
                | Capability::ReadsTargetingAbilities.bit()
                | Capability::ReadsSourceStats.bit()
        }
        Node::Filter(Filter::CreatedWithThis) => {
            Capability::SameName.bit() | Capability::LinksCreatedTokens.bit()
        }
        Node::Filter(Filter::LastCardDrawnThisTurn) => Capability::ReadsLastDrawn.bit(),
        Node::Filter(Filter::Suspected) => Capability::ReadsSuspected.bit(),
        Node::Filter(Filter::Modified) => Capability::ReadsModified.bit(),
        Node::Condition(Condition::WasBlockingAtDeath) => Capability::ReadsBlockingAtDeath.bit(),
        Node::Condition(Condition::Monstrous(Objects::This)) => Capability::ReadsMonstrous.bit(),
        Node::Condition(Condition::Is(
            Objects::This,
            Filter::Tapped | Filter::Not(Filter::Tapped),
        )) => Capability::ReadsTappedSource.bit(),
        Node::Filter(Filter::CrewedByThisThisTurn)
        | Node::Amount(Amount::Paid(PaidAmount::CrewersThisTurn)) => {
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
        Node::Amount(Amount::TimesRegeneratedThisTurn(_)) => Capability::CountsRegenerations.bit(),
        Node::Amount(Amount::DamageTakenFromThisTurn { .. }) => Capability::DamageTakenFrom.bit(),
        // A source that has left is asked about as it last existed (see CR 608.2h).
        Node::Amount(Amount::DamageTakenThisTurnFrom(..)) => {
            Capability::AddsUpDamageFrom.bit() | Capability::DamageTriggersReadSource.bit()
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
        Node::Amount(Amount::GreatestExiledThisTurn(_)) => Capability::NotesExiled.bit(),
        Node::Condition(Condition::AttackedPlayerThisTurnWith { .. }) => {
            Capability::AttackedPlayersWith.bit()
        }
        Node::Amount(Amount::GreatestDamageThisTurn) => Capability::GreatestDamage.bit(),
        Node::Amount(Amount::AttacksThisTurn(_))
        | Node::Players(Players::AttackedByThisTurn(_)) => Capability::RemembersAttacks.bit(),
        // An attacker that has left keeps a row, for "if it's attacking the player ...".
        Node::Filter(Filter::AttackingPlayer(Players::MostLife)) => {
            Capability::SameName.bit() | Capability::RemembersAttacks.bit()
        }
        // Combat damage to a player is noted only in a game that counts it.
        Node::Players(Players::LostLifeThisTurn) => Capability::LifeLost.bit(),
        Node::Players(Players::AttackedThisTurn) => Capability::AttackersDeclared.bit(),
        Node::Players(Players::ControllerWhenBlockedBy { .. }) => {
            Capability::ReadsWhatBlocked.bit() | Capability::BlockDeclarationRules.bit()
        }
        Node::Players(Players::DealtCombatDamageByThisThisTurn)
        | Node::Condition(Condition::DealtCombatDamageByThis(_))
        | Node::Filter(Filter::DealtCombatDamageToYouThisTurn) => {
            Capability::ReadsDamagedPlayers.bit() | Capability::CombatDamageDealt.bit()
        }
        Node::Objects(Objects::DrawnThisTurn(_)) => Capability::DrawnMemo.bit(),
        Node::Filter(Filter::Chosen(_) | Filter::ChosenNumberIs(_))
        | Node::Players(
            Players::Chosen | Players::YouAndChosen | Players::OneOfChosen | Players::OtherChosen,
        )
        | Node::Amount(Amount::ChosenNumber) => Capability::ReadsChosen.bit(),
        Node::Amount(Amount::Paid(PaidAmount::LifePaidToActivate(_))) => {
            Capability::ReadsActivationLife.bit()
        }
        Node::Amount(Amount::Paid(PaidAmount::EntryLifePaid(_))) => {
            Capability::NotesForSource.bit()
        }
        // "Its owner" of a token that has ceased to exist is kept with its last-known row.
        Node::Players(
            Players::ControllerOf(Objects::TriggeredOn | Objects::Carried)
            | Players::OpponentsOfController(Objects::TriggeredOn)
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

pub(super) fn is_counter_payment(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
    )
}

/// Capabilities needed by the mana part of `ability`'s cost.
fn mana_facts(ability: &Ability) -> Capabilities {
    let cost = ability.cost();
    let dynamic = cost.generic_amounts().next().is_some()
        || cost.is_paid_card_mana_cost()
        || cost.mana_cost_of().is_some();
    // The stack entry names the creature whose mana cost is paid, which may leave meanwhile.
    let named = cost.mana_cost_of().is_some();
    let snow = cost.mana.snow() > 0 || spends_snow_as_any_color(ability);
    Capabilities::when(dynamic, Capability::GivesCardAbilities)
        | Capabilities::when(named, Capability::ReadsPaid)
        | Capabilities::when(snow, Capability::MarksMana)
}
