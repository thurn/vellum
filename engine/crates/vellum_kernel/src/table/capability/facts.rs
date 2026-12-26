//! The game facts tracked for an ability that reads them.
//!
//! Implements: none. Finds the state a game's abilities read.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, CastingOption, Condition, CostKeyword, CostPart,
    CostedAbilities, EquipRule, FaceIx, Filter, Governed, Limit, Node, Objects, Players, Span,
    StatValue, Subject, Tally, Trigger, TriggerEvent, Zone, trigger::CastNumber,
};

mod targets;
mod triggers;

use targets::kept_target_facts;
use triggers::{abilities_watched, cast_facts, draw_facts, source_and_phase_facts};

use super::super::TableError;
use super::keywords::counter_capabilities;
use super::rule_facts::facts_read_by_rule;
use super::turn_facts::{facts_of_the_turn, tally_capabilities};
use super::{Capabilities, Capability};
use crate::mana_memory::marks::spends_snow_as_any_color;
use crate::memos::Met;
use crate::rule_changes::Unchecked;
use crate::trackers::{AS_CAST_QUESTIONS, AsCast, AskedAsCast, Count, HistoryFilters, TurnFlag};

/// The facts an ability reads and the counter capabilities of any counters it places, whether
/// they appear in its body, its modes, its replacement effect or its conditions.
pub(super) fn facts_read_by(ability: &Ability) -> Capabilities {
    let mut found = ability
        .rule()
        .map_or(Capabilities::NONE, facts_read_by_rule);
    if matches!(ability.kind(), AbilityKind::Spell | AbilityKind::Activated)
        && ability
            .targets()
            .iter()
            .any(vellum_card::TargetSpec::filled_by_x)
        || ability.takes_x_from_cost()
    {
        found |= Capability::XTargets.bit();
    }
    found |= kept_target_facts(ability.targets());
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
    found |= Capabilities::when(ability.is_for_opponents(), Capability::OpponentsActivate);
    if ability.cost_reduction().is_some() || ability.mana_reduction().is_some() {
        found |= Capability::AbilityCostReduction.bit();
    }
    found |= Capabilities::when(
        ability.cost().mana.snow() > 0 || spends_snow_as_any_color(ability),
        Capability::MarksMana,
    );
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
        found |= Capabilities::when(ability.names_entrants(), Capability::CarriesEntrants);
    }
    if let Some(trigger) = ability.trigger() {
        // "Whenever you cast a spell or activate an ability" watches by its second event.
        for event in trigger.events() {
            found |= abilities_watched(event.event);
        }
    }
    if ability.modes().is_some_and(|modal| modal.choose.unchosen) || ability.copies_unchosen_card()
    {
        found |= Capability::RemembersModes.bit();
    }
    found |= Capabilities::when(ability.names_attacked(), Capability::NamesAttacked);
    if ability.copies_permanent_source() {
        found |= Capability::CopiesPermanentSource.bit();
    }
    found |= ability.trigger().map_or(Capabilities::NONE, cast_facts);
    found |= ability.trigger().map_or(Capabilities::NONE, draw_facts);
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
    if ability.cost().parts().iter().any(is_counter_payment) {
        found |= Capability::PlayerCounters.bit();
    }
    let evidence = (ability.cost().parts().iter()).any(|part| part.evidence().is_some());
    found |= Capabilities::when(evidence, Capability::CollectsEvidence);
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
    let works_on_stack =
        ability.kind() == AbilityKind::Triggered && ability.zones().contains(Zone::Stack);
    ability.walk(&mut |node| found |= facts_read_by_node(node, works_on_stack));
    found
}

/// What the layers read as they apply `spec` that few games have a card for.
fn facts_read_by_the_layers(spec: &vellum_card::LayerSpec) -> Capabilities {
    use crate::static_ability::{reads_keywords_in_layer_6, reads_player_counters};
    let keywords = reads_keywords_in_layer_6(spec);
    let counters = reads_player_counters(spec);
    Capabilities::when(keywords, Capability::ReadsKeywordsInLayer6)
        | Capabilities::when(counters, Capability::LayersReadPlayerCounters)
}

/// Whether a trigger says "one or more" of the objects that change zones together, or of the
/// counters put on one: not of the other events that several objects may share.
fn counts_a_zone_change_once(trigger: &vellum_card::Trigger) -> bool {
    trigger.batched
        && !matches!(
            trigger.event,
            TriggerEvent::Discards
                | TriggerEvent::BecomesTapped
                | TriggerEvent::Taps
                | TriggerEvent::DealtExcessNoncombatDamage
                | TriggerEvent::UntapsInUntapStep
        )
}

/// What an activation limit, or an activated ability's "Activate only if", reads: the
/// abilities used, and for boast whether its creature attacked, for power-up whether its
/// permanent entered this turn and the cost it reduces. "For the first time each turn" on a
/// trigger `event` of a player's life reads whether that player gained life this turn, or how
/// much they lost, and one of becoming a target reads whose spells and abilities targeted the
/// ability's object. "Do this only once each turn" reads and writes the abilities used.
#[cold]
#[inline(never)]
fn limit_facts(limit: Limit, event: Option<TriggerEvent>) -> Capabilities {
    let used = Capability::AbilityUsedThisTurn.bit();
    match limit {
        Limit::FirstTimeEachTurn => match event {
            Some(TriggerEvent::GainsLife) => used | Capability::LifeGained.bit(),
            Some(TriggerEvent::LosesLife) => used | Capability::LifeLost.bit(),
            Some(event) if event.targets_with_either() => used | Capability::TargetedThisTurn.bit(),
            _ => used,
        },
        Limit::Boast => used | Capability::AttackedThisTurn.bit(),
        Limit::PowerUp => {
            used | Capability::AbilityCostReduction.bit() | Capability::EnteredThisTurn.bit()
        }
        Limit::None
        | Limit::OnceEachTurn
        | Limit::TwiceEachTurn
        | Limit::DoOnceEachTurn
        | Limit::Exhaust
        | Limit::Once => used,
    }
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

/// The facts the filters of a cost read, as "sacrifice a creature that dealt damage this turn"
/// does.
pub(super) fn facts_read_by_cost_filters(part: &CostPart) -> Capabilities {
    let mut found = Capabilities::NONE;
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
        Node::Condition(Condition::TurnsBegun(..)) => Capability::TurnsBegun.bit(),
        Node::Condition(Condition::EchoDue) => Capability::Echo.bit(),
        Node::Condition(Condition::ExploitedByThis) => Capability::AsksExploited.bit(),
        Node::Condition(Condition::EnteredThisTurn(_)) | Node::Filter(Filter::EnteredThisTurn) => {
            Capability::EnteredThisTurn.bit()
        }
        Node::Condition(
            Condition::FirstCountersThisTurn(_) | Condition::FirstCountersOfKindThisTurn(..),
        ) => Capability::FirstCounters.bit(),
        Node::Amount(Amount::Devotion { .. }) => Capability::Devotion.bit(),
        Node::Amount(Amount::Speed(_)) => Capability::Speed.bit() | Capability::PlayerMarks.bit(),
        Node::Condition(Condition::ItIs(_)) => {
            Capability::DayNight.bit() | Capability::PlayerMarks.bit()
        }
        // "If you gained life this turn" asks only the flag (`Tally::reads_flag`), as revolt
        // and bloodthirst do.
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
        Node::Amount(Amount::WereAttached(_)) => Capability::CountsFormerAttachments.bit(),
        Node::Amount(Amount::TimesReplicated) => Capability::Replicate.bit(),
        Node::Amount(Amount::ManaValue(Objects::This)) if works_on_stack => {
            Capability::ReadsDepartedSpell.bit()
        }
        // "That spell's colors" read after the spell left the stack: the kernel keeps them
        // as it leaves (see CR 608.2h).
        // "If that spell is a Lesson" reads the same row.
        Node::Amount(Amount::ColorsOf(Objects::TriggeredOn))
        | Node::Condition(Condition::Is(Objects::TriggeredOn, Filter::SubtypeWord(_))) => {
            Capability::ReadsDepartedTriggeringSpell.bit()
        }
        Node::Amount(Amount::PlayerCounters(..)) => Capability::PlayerCounters.bit(),
        Node::Amount(Amount::UnspentMana(_)) => Capability::ReadsUnspentMana.bit(),
        Node::Amount(Amount::ExcessDamage(_)) => Capability::ExcessDamage.bit(),
        Node::Amount(Amount::ColorsSpent | Amount::ActivationColorsSpent) => {
            Capability::ColorsSpent.bit()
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
        // Read of a spell countered in response: the kernel keeps what was spent on it as
        // it leaves the stack (see CR 608.2h).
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
        Node::Filter(Filter::DealtDamageAsSourceThisTurn) => Capability::RecordsDamageSources.bit(),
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
        Node::Filter(Filter::AttackedThisTurn) => Capability::AttackedThisTurn.bit(),
        Node::Filter(Filter::ActivatedThisTurn) => Capability::ReadsActivated.bit(),
        Node::Filter(Filter::AttackedThisCombat) => Capability::AttackedThisCombat.bit(),
        Node::Condition(Condition::AttackedBattleThisTurn(_)) => Capability::AttackedBattle.bit(),
        // "If you cast it", of what triggered: asked of its last known information once it
        // has left.
        Node::Condition(Condition::Cast(Objects::TriggeredOn)) => {
            Capability::RemembersCast.bit() | Capability::ReadsTriggeringController.bit()
        }
        Node::Condition(Condition::Cast(_)) | Node::Filter(Filter::WasCast) => {
            Capability::RemembersCast.bit()
        }
        Node::Condition(Condition::CastFrom(..)) | Node::Filter(Filter::CastFromOwnersHand) => {
            Capability::RemembersCastZone.bit()
        }
        Node::Condition(Condition::EnteredOrCastFromYour(_)) => {
            Capability::RemembersCast.bit()
                | Capability::RemembersCastZone.bit()
                | Capability::RemembersEntryZone.bit()
        }
        Node::Condition(Condition::YouDiscarded(_)) => Capability::Mayhem.bit(),
        Node::Filter(Filter::Stat {
            value: StatValue::SourcePower,
            ..
        }) => Capability::ReadsSourceStats.bit() | Capability::ComparesSourcePower.bit(),
        Node::Filter(Filter::Stat {
            value: StatValue::BasePower,
            ..
        })
        | Node::Amount(Amount::BasePower(_)) => Capability::ReadsBasePower.bit(),
        Node::Amount(
            Amount::Power(Objects::This)
            | Amount::Toughness(Objects::This)
            | Amount::Counters(Objects::This, _)
            | Amount::AllCounters(Objects::This)
            | Amount::TimesMutated(_),
        ) => Capability::ReadsSourceStats.bit(),
        Node::Filter(
            Filter::Stat {
                value: StatValue::Amount(_),
                ..
            }
            | Filter::Targets { .. },
        ) => Capability::ManaValueAmount.bit(),
        Node::Filter(Filter::AttachedTo(Objects::TriggeredOn)) => {
            Capability::SameName.bit() | Capability::ReadsFormerAttachments.bit()
        }
        // A filter that has a resolution's objects in it is read by the interpreter, and a target's
        // is compared with its source as X.
        Node::Filter(Filter::InCombatWith(..)) => {
            Capability::SameName.bit()
                | Capability::ManaValueAmount.bit()
                | Capability::ReadsBlocks.bit()
        }
        // The card types of a spell that left the stack before the ability resolved.
        Node::Filter(Filter::SharesCardTypeWith(Objects::TriggeredOn)) => {
            Capability::SameName.bit() | Capability::ReadsDepartedTriggeringSpell.bit()
        }
        // The matcher of a cast compares the spell's name with those of the cards exiled with the
        // ability's source.
        Node::Filter(Filter::SameNameAs(Objects::ExiledWithThis)) => {
            Capability::SameName.bit() | Capability::ManaValueAmount.bit()
        }
        Node::Filter(
            Filter::SameNameAs(_)
            | Filter::SharesCardTypeWith(_)
            | Filter::SharesCreatureTypeWithObjects(_)
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::OneOf(_)
            | Filter::Whose(Players::DefendingPlayer)
            | Filter::Owned(Players::DefendingPlayer)
            | Filter::Chosen(vellum_card::ChosenKind::CardName),
        ) => Capability::SameName.bit(),
        Node::Objects(Objects::Convoked) => Capability::ReadsConvokers.bit(),
        Node::Objects(Objects::WasAttachedToThis(_)) => Capability::ReadsFormerAttachments.bit(),
        Node::Objects(Objects::RevealedBy(_)) => Capability::ReadsRevealed.bit(),
        Node::Objects(Objects::Paid(_) | Objects::Sacrificed)
        | Node::Amount(Amount::TotalPowerPaid) => Capability::ReadsPaid.bit(),
        Node::Objects(Objects::DestroyedBySpell) => Capability::ReadsDestroyed.bit(),
        Node::Objects(
            Objects::Tapped | Objects::Milled | Objects::Discarded | Objects::ExiledThisWay,
        ) => Capability::ReadsKeptObjects.bit(),
        Node::Objects(Objects::Granter) => Capability::ReadsGranter.bit(),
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
        Node::Filter(Filter::PutIntoGraveyardThisTurn { .. }) => {
            Capability::ReadsGraveyardArrivals.bit()
        }
        Node::Amount(Amount::DamageTakenThisTurn(_)) => {
            Capability::ReadsDamageTaken.bit() | Capability::ReadsSourceStats.bit()
        }
        Node::Filter(Filter::DealtDamageByThisThisTurn) => Capability::ReadsDamagedBy.bit(),
        // Noted where a game notes any damage dealt to a player.
        Node::Amount(Amount::DamageDealtByThisToPlayerThisTurn(_)) => {
            Capability::DamageToPlayersBySource.bit() | Capability::DealtDamageThisTurn.bit()
        }
        Node::Amount(Amount::AttacksThisTurn(_))
        | Node::Players(Players::AttackedByThisTurn(_)) => Capability::RemembersAttacks.bit(),
        // Combat damage to a player is noted only in a game that counts it.
        Node::Players(Players::DealtCombatDamageByThisThisTurn)
        | Node::Filter(Filter::DealtCombatDamageToYouThisTurn) => {
            Capability::ReadsDamagedPlayers.bit() | Capability::CombatDamageDealt.bit()
        }
        Node::Objects(Objects::DrawnThisTurn(_)) => Capability::DrawnMemo.bit(),
        Node::Filter(Filter::Chosen(_) | Filter::ChosenNumberIs(_))
        | Node::Players(Players::Chosen) => Capability::ReadsChosen.bit(),
        // "Its owner" of a token that has ceased to exist is kept with its last-known row.
        Node::Players(
            Players::ControllerOf(Objects::TriggeredOn)
            | Players::OwnerOf(Objects::TriggeredOn | Objects::TriggeredOnIn(_)),
        )
        | Node::Amount(
            // A reflexive ability's carried object is the one it names as triggered on.
            Amount::Power(Objects::TriggeredOn | Objects::Carried)
            | Amount::Toughness(Objects::TriggeredOn)
            | Amount::AllCounters(Objects::TriggeredOn)
            | Amount::Counters(Objects::TriggeredOn, _),
        ) => Capability::ReadsTriggeringController.bit(),
        // "Its mana value" of a permanent or a spell that left before the ability resolved, and
        // whether it shares a card type with other objects.
        Node::Amount(Amount::ManaValue(Objects::TriggeredOn | Objects::Carried))
        | Node::Condition(Condition::Is(Objects::TriggeredOn, Filter::SharesCardTypeWith(_))) => {
            Capability::ReadsTriggeringController.bit()
                | Capability::ReadsDepartedTriggeringSpell.bit()
        }
        Node::PlacedCounter(kind) => counter_capabilities(kind),
        Node::Condition(condition) => facts_of_the_turn(condition),
        Node::Filter(_) | Node::Amount(_) | Node::Objects(_) | Node::Players(_) => {
            Capabilities::NONE
        }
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
                ) || rule.players == Players::OpponentsWhoAttackedYou
            });
            if seen && (ability.layer().is_some() || changes_players) {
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
            let condition = if let CastingOption::Alternative {
                condition: Some(condition),
                ..
            }
            | CastingOption::FromGraveyard {
                only_if: Some(condition),
                ..
            } = option
            {
                Some(*condition)
            } else {
                option.cost_keyword().and_then(CostKeyword::condition)
            };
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
/// damage ([`Condition::DealtCombatDamageBy`], [`Condition::DealtCombatDamageWith`]), of the permanents that entered
/// ([`Condition::EnteredThisTurnUnder`]) and of those sacrificed
/// ([`Condition::SacrificedThisTurn`]), of the creatures that crewed a Vehicle
/// ([`Condition::CrewedThisTurnBy`]), the moves between zones that a tally
/// counts ([`Tally::ZoneMoves`]), and the kinds of counter removed from permanents
/// ([`Tally::CountersRemoved`]), each once, in the order the cards name them. No game is played
/// with more of the last two than there are places for ([`crate::trackers::MOVE_PLACES`],
/// [`crate::trackers::REMOVED_KIND_PLACES`]). What each
/// face asks as its spell becomes cast ([`AskedAsCast`]) is found with them.
pub(in crate::table) fn history_filters(defs: &[&CardDef]) -> Result<HistoryFilters, TableError> {
    fn add(filters: &mut Vec<&'static Filter>, filter: &'static Filter) {
        if !filters.contains(&filter) {
            filters.push(filter);
        }
    }
    let mut found = HistoryFilters {
        as_cast: questions_as_cast(defs)?,
        cycled: super::turn_facts::asking_cycles(defs),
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
            Node::Condition(&Condition::EnteredThisTurnUnder {
                filter, another, ..
            }) => {
                add(&mut found.entry, filter);
                found.ranks_entries |= another;
            }
            Node::Condition(&Condition::SacrificedThisTurn(_, filter)) => {
                add(&mut found.sacrifice, filter);
            }
            Node::Condition(&Condition::CrewedThisTurnBy(filter)) => {
                add(&mut found.crewer, filter);
            }
            Node::Filter(&filter) => Met::add_asked(filter, &mut found.met),
            Node::Amount(&Amount::Tally(_, Tally::ZoneMoves(moves), _))
                if !found.moves.contains(&moves) =>
            {
                found.moves.push(moves);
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
        if found.moves.len() > crate::trackers::MOVE_PLACES
            || found.removed.len() > crate::trackers::REMOVED_KIND_PLACES
        {
            return Err(TableError::Rule {
                card: def.name,
                unchecked: Unchecked::Rules,
            });
        }
    }
    Ok(found)
}

/// Each question a face of `defs` asks as its spell becomes cast ([`AskedAsCast`]), once for each
/// face. No game is played with a face that asks more than its spell has bits for
/// ([`AS_CAST_QUESTIONS`]).
fn questions_as_cast(defs: &[&CardDef]) -> Result<Vec<AsCast>, TableError> {
    let mut asked: Vec<AsCast> = Vec::new();
    for (card, def) in defs.iter().enumerate() {
        for (face, at) in def.faces.iter().zip(0..) {
            let first = asked.len();
            for ability in face.abilities {
                ability.walk(&mut |node| {
                    let question = if let Node::Condition(&Condition::AsCast(condition)) = node {
                        AskedAsCast::Held(condition)
                    } else if let Node::Amount(&Amount::AsCast(amount)) = node {
                        AskedAsCast::Amount(amount)
                    } else {
                        return;
                    };
                    if !(asked[first..].iter()).any(|other| other.question == question) {
                        asked.push(AsCast {
                            card,
                            face: FaceIx::of_index(at),
                            question,
                        });
                    }
                });
            }
            if asked.len() - first > AS_CAST_QUESTIONS {
                return Err(TableError::Rule {
                    card: def.name,
                    unchecked: Unchecked::Rules,
                });
            }
        }
    }
    Ok(asked)
}

/// Adds the count of this turn to `reads`, once.
fn read_this_turn(reads: &mut Vec<(Count, Span)>, count: Count) {
    if !reads.contains(&(count, Span::ThisTurn)) {
        reads.push((count, Span::ThisTurn));
    }
}

/// The filter of each trigger on the nth matching spell ([`CastNumber::ByCasterMatching`]),
/// each tally of matching spells ([`Tally::SpellsCastMatching`]), and each filtered
/// [`Governed::SpellCap`] counted by filter, each once (at most
/// [`crate::trackers::CAST_FILTER_PLACES`]).
pub(in crate::table) fn counted_casts(defs: &[&CardDef]) -> Result<Vec<Filter>, TableError> {
    let mut filters = Vec::new();
    for def in defs {
        for face in def.faces {
            for trigger in (face.abilities.iter().chain(face.grants)).filter_map(Ability::trigger) {
                if matches!(trigger.cast_number, Some(CastNumber::ByCasterMatching(_)))
                    && let Subject::A(filter) = trigger.subject
                    && !filters.contains(&filter)
                {
                    filters.push(filter);
                }
            }
            super::rule_facts::push_spell_cap_filters(face, &mut filters);
        }
        def.walk(&mut |node| {
            if let Node::Amount(&Amount::Tally(_, Tally::SpellsCastMatching(filter), _)) = node
                && !filters.contains(filter)
            {
                filters.push(*filter);
            }
        });
        if filters.len() > crate::trackers::CAST_FILTER_PLACES {
            return Err(TableError::Rule {
                card: def.name,
                unchecked: Unchecked::Rules,
            });
        }
    }
    Ok(filters)
}

/// The filter of each tally of the permanents it accepts that entered the battlefield this turn
/// ([`Tally::EnteredMatching`]), each once. No game is played with more than there are places for
/// ([`crate::trackers::ENTERED_FILTER_PLACES`]).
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

/// A visitor that adds to `reads` each count and span a tally node reads, with the kinds of spell
/// and attacker a condition asks about ([`Count::SpellKindsCast`], [`Count::AttackerKinds`]) and of source of combat
/// damage ([`Count::CombatDamagerKinds`], [`Count::CombatDamageDealtKinds`]), skipping the tally of a comparison read
/// from its flag, and sets `seen` if any [`Amount::Tally`] is visited.
fn tally_reader<'a>(
    reads: &'a mut Vec<(Count, Span)>,
    seen: &'a mut bool,
) -> impl FnMut(Node<'_>) + 'a {
    let mut flagged: Option<*const Amount> = None;
    move |node| {
        if let Node::Condition(Condition::Compare(
            left @ Amount::Tally(_, tally, span),
            cmp,
            Amount::Fixed(n),
        )) = node
            && tally.reads_flag(*span, *cmp, i64::from(*n)).is_some()
        {
            *seen = true;
            flagged = Some(core::ptr::from_ref(left));
        } else if matches!(node, Node::Condition(Condition::CastSpellThisTurn(..))) {
            // A static ability's "as long as you've cast" may begin to apply with the cast.
            *seen = true;
            let read = (Count::SpellKindsCast, Span::ThisTurn);
            if !reads.contains(&read) {
                reads.push(read);
            }
        } else if let Node::Condition(Condition::AttackedWith(..)) = node {
            let read = (Count::AttackerKinds, Span::ThisTurn);
            if !reads.contains(&read) {
                reads.push(read);
            }
        } else if let Node::Condition(&Condition::EnteredThisTurnUnder { another, .. }) = node {
            read_this_turn(reads, Count::EnteredKinds);
            if another {
                read_this_turn(reads, Count::EnteredKindsAgain);
            }
        } else if let Node::Condition(Condition::AttackedWithThisCombat(..)) = node {
            read_this_turn(reads, Count::AttackerKindsThisCombat);
        } else if let Node::Condition(Condition::AttackedWithTotalPower(..)) = node {
            read_this_turn(reads, Count::AttackedPowerThisCombat);
        } else if let Node::Condition(Condition::SacrificedThisTurn(..)) = node {
            read_this_turn(reads, Count::SacrificedKinds);
        } else if let Node::Condition(Condition::DealtExcessDamage(_)) = node {
            read_this_turn(reads, Count::ExcessDamaged);
        } else if let Node::Condition(&Condition::FirstCastThisTurn { besides_this, .. }) = node {
            read_this_turn(reads, Count::SpellKindsCast);
            if besides_this {
                read_this_turn(reads, Count::SpellKindsCastAgain);
            }
        } else if let Node::Condition(Condition::DealtCombatDamageBy { .. }) = node {
            read_this_turn(reads, Count::CombatDamagerKinds);
        } else if let Node::Condition(Condition::DealtCombatDamageWith { .. }) = node {
            read_this_turn(reads, Count::CombatDamageDealtKinds);
        } else if let Node::Players(Players::OpponentsWhoAttackedYou) = node {
            *seen = true;
            read_this_turn(reads, Count::AttackedPlayers);
        } else if let Node::Condition(Condition::AttackedPlayerThisTurn { .. }) = node {
            *seen = true;
            read_this_turn(reads, Count::AttackedPlayersThemselves);
        } else if let Node::Condition(Condition::FaceDownPlay(_)) = node {
            read_this_turn(reads, Count::FaceDownPlays);
        } else if let Node::Amount(Amount::YourInstantsAndSorceriesCastBefore) = node {
            read_this_turn(reads, Count::InstantsAndSorceriesCast);
        } else if let Node::Condition(Condition::BentAll(_)) = node {
            if !reads.contains(&(Count::Bends, Span::ThisTurn)) {
                reads.push((Count::Bends, Span::ThisTurn));
            }
        } else if let Node::Amount(amount @ Amount::Tally(_, tally, span)) = node {
            *seen = true;
            // A count of its own, which the turns between leave as it is.
            if *span == Span::SinceYourLastTurn {
                read_this_turn(reads, Count::CombatDamageSinceOwnTurn);
            } else if flagged != Some(core::ptr::from_ref(amount))
                && let Some(count) = Count::of_tally(*tally)
                && *span != Span::ThisGame
                && !reads.contains(&(count, *span))
            {
                reads.push((count, *span));
            }
        }
    }
}

pub(super) fn is_counter_payment(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::PayCounters(..) | CostPart::PayCountersFor(..) | CostPart::PayCountersX(_)
    )
}
