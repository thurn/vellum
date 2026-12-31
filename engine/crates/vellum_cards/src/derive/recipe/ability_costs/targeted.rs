//! Additional activation-cost witnesses appended after existing openings:
//! - direct main-phase exact and one-short mana checks when upkeep triggers (such as Echo)
//!   would otherwise spend the activation mana during the preamble;
//! - stack-hold checks for self-sacrifice and counter-removal costs whose resolution removes
//!   the source or ends the game, plus one-short counter contrasts;
//! - exact, one-short and tapped checks for abilities whose targets need combat, a spell on
//!   the stack, a graveyard card, or a filtered permanent partner.

use vellum_card::Removed;
use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, CardDef, Colors, CostAction, CostPart, CounterKind, Filter, ManaCost,
    Node, TargetKind, Timing, Types, Zone,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Pick};
use vellum_scenario_types::ME;

use super::super::Opening;
use super::super::opening::{lands_for_mana_spent, source_name};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, with_filter_partners};
use crate::{CARDS, names, props};

pub(super) fn append_targeted_and_self_cost_openings(
    def: &'static CardDef,
    openings: &mut Vec<Opening>,
) {
    for place in Place::of(def) {
        let (face, zone) = match place {
            Place::Hand => (def.front(), Zone::Hand),
            Place::Graveyard => (def.front(), Zone::Graveyard),
            Place::Exile => (def.front(), Zone::Exile),
            Place::Battlefield(f) => (def.face(f), Zone::Battlefield),
            Place::Mana(..) => continue,
        };
        let source = source_name(def, place);
        let is_early = !Opening::new(def, place, "probe").stimuli.is_empty();
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !ability.zones().contains(zone) {
                continue;
            }
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            append_for_ability(
                def, place, source, source, index, ability, is_early, openings,
            );
        }
    }
}

/// Give the source an unblocked attack before trying its restricted player target.
fn after_combat_damage(
    def: &'static CardDef,
    place: Place,
    source: &'static str,
    index: u8,
    lands: &[Permanent],
) -> Opening {
    let mut opening = Opening::new(def, place, "activate after dealing combat damage");
    opening.fund(def, lands);
    opening.start.setup.players[P1.index()].permanents = &[];
    opening.stimuli = vec![
        Stimulus::PassUntil(TURN, TurnStep::PostcombatMain),
        Stimulus::Try(Action::activate(P0, source, index)),
    ];
    opening
}

#[allow(clippy::too_many_arguments)]
fn append_for_ability(
    def: &'static CardDef,
    place: Place,
    face_name: &'static str,
    source: &'static str,
    index: u8,
    ability: &Ability,
    is_early: bool,
    openings: &mut Vec<Opening>,
) {
    let fixed = ManaCost {
        x: 0,
        ..ability.cost().mana
    };
    let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
        return;
    };
    if matches!(place, Place::Battlefield(_))
        && ability
            .targets()
            .contains(&vellum_card::TargetSpec::player_damaged_by_this())
    {
        openings.push(after_combat_damage(def, place, source, index, &lands));
        return;
    }
    let self_sac = ability.cost().does(CostAction::Sacrifice);
    let taps = ability.cost().does(CostAction::Tap);
    let pay_counters = ability.cost().parts().iter().find_map(|part| match *part {
        CostPart::PayCounters(kind, n)
        | CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::Exactly(n))) => {
            Some((kind, n))
        }
        CostPart::This(CostAction::RemoveCounter(Some(kind))) => Some((kind, 1)),
        CostPart::This(CostAction::RemoveCounter(None)) => Some((CounterKind::PlusOne, 1)),
        CostPart::This(CostAction::RemoveCounters(None, Removed::Exactly(n))) => {
            Some((CounterKind::PlusOne, n))
        }
        // Enough for a target "with mana value X" of up to three.
        CostPart::PayCountersX(kind)
        | CostPart::This(CostAction::RemoveCounters(Some(kind), _)) => Some((kind, 3)),
        _ => None,
    });
    let combat_step = ability_combat_step(ability);
    let spell_filter = ability_spell_target_filter(ability);
    let has_gy_target = ability
        .targets()
        .iter()
        .any(|t| t.kind == TargetKind::GraveyardCard);
    let has_perm_filter = ability.targets().iter().any(|t| {
        matches!(
            t.kind,
            TargetKind::Permanent | TargetKind::PermanentOrPlayer
        ) && t.filter != Filter::Any
    });
    let needs_direct = is_early
        || combat_step.is_some()
        || spell_filter.is_some()
        || has_gy_target
        || has_perm_filter
        || self_sac
        || pay_counters.is_some();
    if !(needs_direct || taps && matches!(place, Place::Battlefield(_))) {
        return;
    }

    let activate = Action::activate(P0, source, index);
    if let Some(step) = combat_step {
        append_combat_targeted_openings(
            def,
            place,
            face_name,
            index,
            ability,
            fixed,
            &lands,
            activate,
            self_sac || pay_counters.is_some(),
            taps,
            step,
            openings,
        );
        return;
    }
    if let Some(filter) = spell_filter {
        append_spell_targeted_openings(
            def, place, face_name, index, fixed, &lands, activate, taps, filter, openings,
        );
        return;
    }
    append_main_phase_targeted_openings(
        def,
        place,
        face_name,
        index,
        ability,
        fixed,
        &lands,
        activate,
        is_early,
        has_gy_target,
        has_perm_filter,
        self_sac,
        taps,
        pay_counters,
        openings,
    );
}

#[allow(clippy::too_many_arguments)]
fn append_combat_targeted_openings(
    def: &'static CardDef,
    place: Place,
    face_name: &'static str,
    index: u8,
    ability: &Ability,
    fixed: ManaCost,
    lands: &[Permanent],
    activate: Action,
    hold_on_stack: bool,
    taps: bool,
    step: TurnStep,
    openings: &mut Vec<Opening>,
) {
    let mut exact = Opening::new(
        def,
        place,
        format!("pay exactly in combat for ability {index}"),
    );
    exact.start = exact.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
    exact.fund(def, lands);
    prepare_non_stack_targets(&mut exact, def, place, ability);
    exact.stimuli = vec![
        Stimulus::PassUntil(LAST_TURN, step),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(activate),
    ];
    if hold_on_stack && ability.targets().is_empty() {
        exact.stimuli.push(Stimulus::Hold);
    }
    openings.push(exact);

    if fixed.generic > 0
        && let Some(short_lands) = one_short_lands(fixed)
    {
        let mut short = Opening::new(
            def,
            place,
            format!("one mana short in combat for ability {index}"),
        );
        short.start = short.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
        short.fund(def, &short_lands);
        prepare_non_stack_targets(&mut short, def, place, ability);
        short.stimuli = vec![
            Stimulus::PassUntil(LAST_TURN, step),
            Stimulus::PassPriorityTo(P0),
            Stimulus::Try(ME.can_activate(face_name, false)),
            Stimulus::Keep,
        ];
        openings.push(short);
    }

    if taps && matches!(place, Place::Battlefield(_)) {
        let mut tapped = Opening::new(
            def,
            place,
            format!("cannot activate ability {index} in combat while tapped"),
        );
        tapped.start = tapped.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
        let mut res = lands.to_vec();
        res.push(Permanent::new(names::PLAINS));
        tapped.fund(def, &res);
        // Give P0 a legal instant so auto-pass stops at P0's priority during combat.
        tapped.hand(P0, props::REGENERATION.card);
        prepare_non_stack_targets(&mut tapped, def, place, ability);
        tap_source(&mut tapped, def);
        tapped.stimuli = vec![
            Stimulus::PassUntil(LAST_TURN, step),
            Stimulus::PassPriorityTo(P0),
            Stimulus::Try(ME.can_activate(face_name, false)),
            Stimulus::Keep,
        ];
        openings.push(tapped);
    }
}

#[allow(clippy::too_many_arguments)]
fn append_spell_targeted_openings(
    def: &'static CardDef,
    place: Place,
    face_name: &'static str,
    index: u8,
    fixed: ManaCost,
    lands: &[Permanent],
    activate: Action,
    taps: bool,
    filter: Filter,
    openings: &mut Vec<Opening>,
) {
    let Some((spell, spell_lands)) = matching_spell_for_stack(def, filter) else {
        return;
    };
    let mut exact = Opening::new(
        def,
        place,
        format!("respond with exact mana for ability {index}"),
    );
    exact.start = exact.start.at(TURN + 1, P1, TurnStep::PrecombatMain);
    exact.fund(def, lands);
    setup_opponent_spell(&mut exact, def, spell, &spell_lands);
    exact.stimuli = vec![
        Stimulus::Act(Action::cast(P1, spell)),
        Stimulus::TryRespond(P0, activate),
    ];
    openings.push(exact);

    if fixed.generic > 0
        && let Some(short_lands) = one_short_lands(fixed)
    {
        let mut short = Opening::new(
            def,
            place,
            format!("respond one mana short for ability {index}"),
        );
        short.start = short.start.at(TURN + 1, P1, TurnStep::PrecombatMain);
        short.fund(def, &short_lands);
        setup_opponent_spell(&mut short, def, spell, &spell_lands);
        short.stimuli = vec![
            Stimulus::Act(Action::cast(P1, spell)),
            Stimulus::TryRespond(P0, ME.can_activate(face_name, false)),
            Stimulus::Keep,
        ];
        openings.push(short);
    }

    if taps && matches!(place, Place::Battlefield(_)) {
        let mut tapped = Opening::new(
            def,
            place,
            format!("cannot respond with ability {index} while tapped"),
        );
        tapped.start = tapped.start.at(TURN + 1, P1, TurnStep::PrecombatMain);
        let mut res = lands.to_vec();
        res.push(Permanent::new(names::PLAINS));
        tapped.fund(def, &res);
        // Give P0 a legal instant so auto-pass stops at P0's priority in response.
        tapped.hand(P0, props::REGENERATION.card);
        setup_opponent_spell(&mut tapped, def, spell, &spell_lands);
        tap_source(&mut tapped, def);
        tapped.stimuli = vec![
            Stimulus::Act(Action::cast(P1, spell)),
            Stimulus::TryRespond(P0, ME.can_activate(face_name, false)),
            Stimulus::Keep,
        ];
        openings.push(tapped);
    }
}

#[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
fn append_main_phase_targeted_openings(
    def: &'static CardDef,
    place: Place,
    face_name: &'static str,
    index: u8,
    ability: &Ability,
    fixed: ManaCost,
    lands: &[Permanent],
    activate: Action,
    is_early: bool,
    has_gy_target: bool,
    has_perm_filter: bool,
    self_sac: bool,
    taps: bool,
    pay_counters: Option<(CounterKind, u8)>,
    openings: &mut Vec<Opening>,
) {
    if is_early || has_gy_target || has_perm_filter || self_sac || pay_counters.is_some() {
        let mut exact = Opening::new(
            def,
            place,
            format!("pay exact targeted cost for ability {index}"),
        );
        let mut exact_lands = if is_early {
            let combined = add_mana_costs(def.front().cost, fixed);
            lands_for_mana_spent(ManaCost { x: 0, ..combined }, ManaCost::NONE)
                .unwrap_or_else(|| lands.to_vec())
        } else {
            lands.to_vec()
        };
        if is_early && sacrifices_any_land(ability) {
            // The lands left after paying are a tapped and an untapped one of each name.
            exact_lands.push(Permanent::new(names::PLAINS));
        }
        exact.fund(def, &exact_lands);
        prepare_non_stack_targets(&mut exact, def, place, ability);
        exact.stimuli.push(Stimulus::Try(activate));
        if self_sac || pay_counters.is_some() {
            if ability.targets().is_empty() {
                exact.stimuli.push(Stimulus::Hold);
            } else if matches!(ability.targets(), [t] if t.kind == TargetKind::Player) {
                exact.stimuli.push(Stimulus::Aim(Action::answer(
                    P0,
                    DecisionKind::Target,
                    Pick::Player { player: P1 },
                )));
                exact.stimuli.push(Stimulus::Hold);
            }
        }
        openings.push(exact);
    }

    if fixed.generic > 0
        && (is_early || has_gy_target || has_perm_filter)
        && let Some(short_lands) = if is_early {
            let short_cost = ManaCost {
                generic: fixed.generic - 1,
                x: 0,
                ..fixed
            };
            let combined = add_mana_costs(def.front().cost, short_cost);
            lands_for_mana_spent(ManaCost { x: 0, ..combined }, ManaCost::NONE)
        } else {
            one_short_lands(fixed)
        }
    {
        let mut short = Opening::new(def, place, format!("one mana short for ability {index}"));
        if !is_early {
            short.start = short.start.at(TURN, P0, TurnStep::PrecombatMain);
            short.stimuli.clear();
        }
        short.fund(def, &short_lands);
        prepare_non_stack_targets(&mut short, def, place, ability);
        short.stimuli.extend([
            Stimulus::Try(ME.can_activate(face_name, false)),
            Stimulus::Keep,
        ]);
        openings.push(short);
    }

    if taps && matches!(place, Place::Battlefield(_)) {
        let mut tapped = Opening::new(
            def,
            place,
            format!("cannot activate targeted ability {index} while tapped"),
        );
        let upkeep = ability.timing() == Timing::YourUpkeep;
        let step = if upkeep {
            TurnStep::Upkeep
        } else {
            TurnStep::PrecombatMain
        };
        tapped.start = tapped.start.at(TURN, P0, step);
        tapped.fund(def, lands);
        prepare_non_stack_targets(&mut tapped, def, place, ability);
        tap_source(&mut tapped, def);
        tapped.stimuli = Vec::new();
        if upkeep {
            tapped.stimuli.push(Stimulus::PassPriorityTo(P0));
        }
        tapped.stimuli.extend([
            Stimulus::Try(ME.can_activate(face_name, false)),
            Stimulus::Keep,
        ]);
        openings.push(tapped);
    }

    // A cost of X, any number or all of the counters can be paid with none.
    if let Some((kind, n)) = pay_counters
        && n >= 1
        && ability.cost().removes_counted().is_none()
        && matches!(place, Place::Battlefield(_))
    {
        append_counter_short_opening(
            def, place, face_name, index, ability, lands, kind, n, openings,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn append_counter_short_opening(
    def: &'static CardDef,
    place: Place,
    face_name: &'static str,
    index: u8,
    ability: &Ability,
    lands: &[Permanent],
    kind: CounterKind,
    n: u8,
    openings: &mut Vec<Opening>,
) {
    let mut short = Opening::new(
        def,
        place,
        format!("cannot pay counters for ability {index}"),
    );
    short.start = short.start.at(TURN, P0, TurnStep::PrecombatMain);
    short.fund(def, lands);
    prepare_non_stack_targets(&mut short, def, place, ability);
    let fewer = (n > 1).then_some(vellum_scenario::Counters { kind, count: n - 1 });
    let mine = &mut short.start.setup.players[P0.index()];
    // "Pay {E}{E}" is paid from the player's counters, a removal from the permanent's.
    if (ability.cost().parts().iter())
        .any(|part| matches!(part, CostPart::PayCounters(..) | CostPart::PayCountersX(_)))
    {
        mine.counters = Vec::leak(fewer.into_iter().collect());
    } else {
        let mut board = mine.permanents.to_vec();
        for perm in board.iter_mut().filter(|p| p.card == def.name) {
            perm.counters = fewer;
        }
        mine.permanents = Vec::leak(board);
    }
    short.stimuli = vec![
        Stimulus::Try(ME.can_activate(face_name, false)),
        Stimulus::Keep,
    ];
    openings.push(short);
}

pub(super) fn one_short_lands(price: ManaCost) -> Option<Vec<Permanent>> {
    if price.generic == 0 {
        return None;
    }
    let short = ManaCost {
        generic: price.generic - 1,
        x: 0,
        ..price
    };
    lands_for_mana_spent(short, ManaCost::NONE)
}

pub(super) fn prepare_non_stack_targets(
    out: &mut Opening,
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
) {
    if ability.targets().iter().any(|t| {
        matches!(
            t.kind,
            TargetKind::Permanent | TargetKind::PermanentOrPlayer
        ) && t.filter != Filter::Any
    }) && let Some(partnered) = with_filter_partners(def, place, &out.start)
    {
        out.start = partnered;
    }
    for target in ability.targets() {
        if target.kind == TargetKind::GraveyardCard {
            out.graveyard_target(def, target.filter);
        }
    }
}

/// Whether the cost of `ability` sacrifices a land, of whatever type.
fn sacrifices_any_land(ability: &Ability) -> bool {
    ability.cost().parts().iter().any(|part| {
        matches!(part, CostPart::Chosen(CostAction::Sacrifice, chosen)
            if chosen.filter == Filter::Types(Types::LAND))
    })
}

pub(super) fn tap_source(out: &mut Opening, def: &CardDef) {
    let mine = &mut out.start.setup.players[P0.index()];
    let mut board = mine.permanents.to_vec();
    for perm in board.iter_mut().filter(|p| p.card == def.name) {
        perm.tapped = true;
    }
    mine.permanents = Vec::leak(board);
}

pub(super) fn ability_combat_step(ability: &Ability) -> Option<TurnStep> {
    let (mut attacking, mut blocking) = (false, false);
    for target in ability.targets() {
        target.filter.walk(&mut |node| match node {
            Node::Filter(
                Filter::Attacking | Filter::AttackingAlone | Filter::AttackingAnotherPlayerThan(_),
            ) => attacking = true,
            Node::Filter(Filter::Blocking | Filter::Blocked | Filter::InCombatWith(..)) => {
                blocking = true;
            }
            _ => {}
        });
    }
    if attacking {
        Some(TurnStep::DeclareAttackers)
    } else if blocking {
        Some(TurnStep::DeclareBlockers)
    } else {
        None
    }
}

pub(super) fn ability_spell_target_filter(ability: &Ability) -> Option<Filter> {
    ability.targets().iter().find_map(|t| {
        matches!(t.kind, TargetKind::Spell | TargetKind::SpellOrPermanent).then_some(t.filter)
    })
}

fn add_mana_costs(a: ManaCost, b: ManaCost) -> ManaCost {
    let mut symbols = a.symbols;
    for (s, add) in symbols.iter_mut().zip(b.symbols) {
        *s = s.saturating_add(add);
    }
    ManaCost {
        generic: a.generic.saturating_add(b.generic),
        symbols,
        x: a.x.saturating_add(b.x),
        ..a
    }
}

pub(super) fn matching_spell_for_stack(
    def: &CardDef,
    filter: Filter,
) -> Option<(&'static str, Vec<Permanent>)> {
    let mut needed_colors = Colors::NONE;
    let mut needed_types = Types::NONE;
    filter.walk(&mut |node| match node {
        Node::Filter(Filter::ColorWords(w)) => {
            needed_colors = needed_colors.union(w.read(&Words::NONE));
        }
        Node::Filter(Filter::Types(t)) => needed_types = needed_types.union(*t),
        _ => {}
    });
    let preferred = [
        props::VANILLA.card,
        props::FLIER.card,
        props::FLASH_CREATURE.card,
        props::GREEN_CREATURE.card,
        names::GRAY_OGRE,
    ];
    let matches_card = |c: &&CardDef| {
        let f = c.front();
        c.name != def.name
            && !f.types.contains(Types::LAND)
            && f.cost.x == 0
            && f.abilities.iter().all(|a| a.targets().is_empty())
            && (needed_colors == Colors::NONE || f.colors.intersects(needed_colors))
            && (needed_types == Types::NONE || f.types.intersects(needed_types))
            && lands_for_mana_spent(f.cost, ManaCost::NONE).is_some()
    };
    let card = preferred
        .into_iter()
        .filter_map(|name| CARDS.get(name))
        .find(|c| matches_card(c))
        .or_else(|| {
            crate::derive::partner_cards()
                .iter()
                .copied()
                .find(|c| matches_card(c))
        })?;
    let lands = lands_for_mana_spent(card.front().cost, ManaCost::NONE)?;
    Some((card.name, lands))
}

pub(super) fn setup_opponent_spell(
    out: &mut Opening,
    def: &CardDef,
    spell: &'static str,
    spell_lands: &[Permanent],
) {
    out.hand(P1, spell);
    out.admit(def, spell);
    let theirs = &mut out.start.setup.players[P1.index()];
    let mut perms = theirs.permanents.to_vec();
    perms.extend(spell_lands.iter().copied());
    theirs.permanents = Vec::leak(perms);
}
