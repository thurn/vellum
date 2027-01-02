//! The histories a game's cards read: the counts of its turns, and the filters of what happened
//! in one or entered the battlefield.
//!
//! Implements: none. Finds which records of past events the stores of a game must keep.

use super::super::super::TableError;
use super::tallies::{read_this_turn, tally_reader};
use super::{own_types, tallies, triggers};
use crate::memos::Met;
use crate::rule_changes::Unchecked;
use crate::subtypes::SubtypeNumbers;
use crate::trackers::{AsCast, Count, HistoryFilters};
use vellum_card::{
    Ability, Amount, Behavior, CardDef, ChoiceEffect, Condition, CostKeyword, CostedAbilities,
    Effect, EquipRule, Filter, Governed, ManaEvent, Node, Players, Span, Tally, TriggerEvent,
};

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
/// found ([`super::facts_read_by`]): each face's abilities and granted abilities, the conditions of
/// the face, its casting options and the keywords whose costs it gives spells, and the abilities
/// those options trigger.
pub(in crate::table) fn tallies_read(defs: &[&CardDef]) -> (Vec<(Count, Span)>, bool) {
    let mut reads = Vec::new();
    let mut layers = false;
    for face in defs.iter().flat_map(|def| def.faces) {
        for ability in face.abilities.iter().chain(face.grants) {
            if ability.trigger().is_some_and(|trigger| {
                matches!(trigger.event, TriggerEvent::Mana(ManaEvent::Expends(_)))
            }) && !reads.contains(&(Count::ManaSpentOnSpells, Span::ThisTurn))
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
            if (ability.rule()).is_some_and(super::super::rule_facts::counts_own_creatures_aimed) {
                read_this_turn(&mut reads, Count::OwnCreatureAimed);
            }
            if (ability.rule()).is_some_and(super::super::rule_facts::counts_power_ups) {
                read_this_turn(&mut reads, Count::PowerUpActivations);
            }
            if (ability.rule()).is_some_and(super::super::rule_facts::counts_foretelling) {
                read_this_turn(&mut reads, Count::CardsForetold);
            }
            if super::super::rule_facts::caps_ventures(ability) {
                read_this_turn(&mut reads, Count::Ventures);
            }
            super::super::rule_facts::first_time_tallies(ability, &mut reads);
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

/// The spells of which `def` deals half the damage that one dealt
/// ([`ChoiceEffect::DealHalfOfSpellsDamage`]).
fn spells_of_halved_damage(def: &CardDef) -> Vec<&'static Filter> {
    let found = std::cell::RefCell::new(Vec::new());
    let note = |instruction: &Effect| {
        if let Effect::Choice(ChoiceEffect::DealHalfOfSpellsDamage { spells }) = instruction {
            found.borrow_mut().push(*spells);
        }
        false
    };
    for ability in (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants)) {
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&note);
        }
        for mode in ability.modes().into_iter().flat_map(|modal| modal.modes) {
            mode.effect.any(&note);
        }
    }
    found.into_inner()
}

/// What the cards of `defs` ask about what happened earlier in the turn: the filters of the
/// spells cast ([`Condition::CastSpellThisTurn`], [`Condition::FirstCastThisTurn`]), of the
/// attackers declared ([`Condition::AttackedWith`], [`Condition::AttackedWithThisCombat`],
/// [`Condition::AttackedPlayerThisTurnWith`]), of the sources that dealt a player combat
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
/// counts the permanents a player sacrificed ([`Tally::SacrificedMatching`]), and the names of the
/// creatures that dealt a player combat damage ([`Tally::CombatVictimsByName`]), each once, in the
/// order the cards name them. No game is played with more of the moves, counters removed,
/// permanents counted once and sacrifices counted than there are places
/// for ([`crate::trackers::MOVE_PLACES`], [`crate::trackers::REMOVED_KIND_PLACES`],
/// [`crate::trackers::MET_PLACES`], [`crate::trackers::SACRIFICED_FILTER_PLACES`]). What each
/// face asks as its spell becomes cast ([`crate::trackers::AskedAsCast`]) is found with them.
///
/// `numbers` are the game's subtypes, any of whose creature types a player may choose for a spell.
pub(in crate::table) fn history_filters(
    defs: &[&CardDef],
    numbers: &SubtypeNumbers,
) -> Result<HistoryFilters, TableError> {
    fn add(filters: &mut Vec<&'static Filter>, filter: &'static Filter) {
        if !filters.contains(&filter) {
            filters.push(filter);
        }
    }
    let mut found = HistoryFilters {
        as_cast: AsCast::asked_by(defs)?,
        cycled: super::super::turn_facts::asking_cycles(defs),
        named_casts: super::super::turn_facts::asking_named_casts(defs),
        ..HistoryFilters::default()
    };
    for def in defs {
        let mut visit = |node: Node<'_>| match node {
            Node::Condition(&Condition::CastSpellThisTurn(_, filter)) => {
                add(&mut found.cast, filter);
            }
            Node::Condition(
                &(Condition::AttackedWith(_, filter)
                | Condition::AttackedWithThisCombat(_, filter)
                | Condition::AttackedPlayerThisTurnWith { filter, .. }),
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
            Node::Condition(&Condition::DamageHistory(damage)) => {
                if let Some(spells) = damage.spells()
                    && !found.met.contains(&Met::SpellDamage(spells))
                {
                    found.met.push(Met::SpellDamage(spells));
                }
            }
            Node::Condition(&Condition::CrewedThisTurnBy(filter)) => {
                add(&mut found.crewer, filter);
            }
            Node::Condition(Condition::FirstTimeTappedThisTurn(_))
                if !found.met.contains(&Met::BecameTapped) =>
            {
                found.met.push(Met::BecameTapped);
            }
            Node::Condition(Condition::FoughtThisTurn(_)) if !found.met.contains(&Met::Fought) => {
                found.met.push(Met::Fought);
            }
            Node::Condition(Condition::ReceivedExcessThisTurn(_))
                if !found.met.contains(&Met::ReceivedExcess) =>
            {
                found.met.push(Met::ReceivedExcess);
            }
            Node::Amount(&Amount::Tally(_, Tally::CombatSourcesToPlayers, _)) => {
                found.count_once(Met::DealtCombatDamageToPlayer);
            }
            Node::Filter(&filter) => {
                Met::add_asked(filter, &mut found.met);
                if let Filter::ControlledByDealtCombatDamageBy { sources, .. } = filter {
                    found.count_once(Met::DealtCombatDamage(sources));
                }
                if let Filter::SpellCastOrdinalThisTurn(vellum_card::CastNumber::ByCasterPaidFrom(
                    _,
                    subtype,
                )) = filter
                    && !found.paid_from.contains(&subtype)
                {
                    found.paid_from.push(subtype);
                }
            }
            Node::Amount(
                &(Amount::Tally(_, Tally::DamageTakenFrom(sources), _)
                | Amount::DamageTakenThisTurnFrom(_, sources)),
            ) => found.ask(Met::DamageFrom(sources)),
            Node::Amount(&Amount::Tally(_, Tally::ZoneMoves(moves), _))
                if !found.moves.contains(&moves) =>
            {
                found.moves.push(moves);
            }
            Node::Amount(&Amount::Tally(_, Tally::SacrificedMatching(filter), _)) => {
                add(&mut found.sacrificed, filter);
            }
            Node::Amount(&Amount::Tally(_, Tally::CreatedMatching(filter), _)) => {
                add(&mut found.created, filter);
            }
            Node::Amount(&Amount::Tally(_, Tally::GreatestCastManaValue(filter), _)) => {
                add(&mut found.greatest_casts, filter);
            }
            Node::Amount(&Amount::Tally(_, Tally::CombatVictimsByName(name), _))
                if !found.combat_victims.contains(name) =>
            {
                found.combat_victims.push(*name);
            }
            Node::Amount(&Amount::Tally(_, Tally::PowerDied(filter), _)) => {
                add(&mut found.power_died, filter);
            }
            Node::Amount(&Amount::Tally(_, Tally::CountersRemoved(kind), _))
                if !found.removed.contains(&kind) =>
            {
                found.removed.push(kind);
            }
            Node::Amount(&Amount::Tally(_, Tally::RolledValue(value), _))
                if !found.rolled.contains(&value) =>
            {
                found.rolled.push(value);
            }
            Node::Amount(&Amount::Tally(_, Tally::SpellsPaidFrom(subtype), _))
                if !found.paid_from.contains(&subtype) =>
            {
                found.paid_from.push(subtype);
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
            Node::Condition(&Condition::CastAnother(_)) => {
                found.cast_another = true;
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
        for spells in spells_of_halved_damage(def) {
            found.ask(Met::CastAs(spells));
        }
        found.payments |= triggers::watches_payments(def);
        found.activation_mana |= triggers::counts_activation_mana(def);
        super::super::rule_facts::add_first_arrivals(def, &mut found.moves);
        super::super::rule_facts::add_first_discards(def, &mut found.discarded);
        if found.moves.len() > crate::trackers::MOVE_PLACES
            || found.removed.len() > crate::trackers::REMOVED_KIND_PLACES
            || found.rolled.len() > crate::trackers::ROLLED_VALUE_PLACES
            || found.met_counts.len() > crate::trackers::MET_PLACES
            || found.sacrificed.len() > crate::trackers::SACRIFICED_FILTER_PLACES
            || found.discarded.len() > crate::trackers::DISCARDED_FILTER_PLACES
            || found.greatest_casts.len() > crate::trackers::GREATEST_CAST_PLACES
            || found.paid_from.len() > crate::trackers::PAID_FROM_PLACES
            || found.created.len() > crate::trackers::CREATED_FILTER_PLACES
            || found.power_died.len() > crate::trackers::POWER_DIED_FILTERS
        {
            return Err(TableError::Rule {
                card: def.name,
                unchecked: Unchecked::Rules,
            });
        }
    }
    // A source of a kind past the last bit would stop the game, where one that is not noted only
    // leaves a spell without its prowl. The kinds most asked for come first.
    let asked = own_types::asked_by(defs, numbers);
    for filter in asked.filters {
        if found.damager.len() < crate::trackers::MOST_KINDS {
            add(&mut found.damager, filter);
        }
    }
    found.unnamed_damager = asked.unnamed && found.damager.len() < crate::trackers::MOST_KINDS;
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
