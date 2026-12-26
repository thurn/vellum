//! Generated openings that need an opponent's turn or a spell targeting the source.

use vellum_card::words::{ColorWords, SubtypeWord, Words};
use vellum_card::{
    AbilityKind, CardDef, CastingOption, Castings, Colors, Comparison, Condition, CostAction,
    CostPart, Effect, FaceIx, Filter, Governed, Keywords, ManaCost, Objects, Players, RuleChange,
    Seat, Stat, Subtype, TargetKind, TargetSpec, TriggerEvent, Types, When, Zone,
};
use vellum_engine::{CardTable, DecisionKind, TurnStep};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};

use super::opening::{Opening, matches};
use crate::derive::PREFIX;
use crate::derive::play::Stimulus;
use crate::derive::position::partners::{missed, narrowed, sides, type_swapped};
use crate::derive::position::targets::without_targets;
use crate::derive::position::{LAST_TURN, Place, start};
use crate::{CARDS, names, props};

pub(super) mod aimed;

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for face_ix in def.printed_face_ixs() {
        let face = def.face(face_ix);
        for (option_index, option) in face.casting.iter().enumerate() {
            if matches!(
                option,
                CastingOption::Alternative { condition: Some(Condition::Not(condition)), .. }
                    if **condition == Condition::TurnOf(Players::You)
            ) {
                let mut opening = opponent_lead(
                    def,
                    "pay an alternative cost on the opponent's turn",
                    props::ARTIFACT.card,
                );
                add_pitch_cards(def, &mut opening, option.parts());
                opening.stimuli.push(Stimulus::TryRespond(
                    P0,
                    Action::Cast {
                        player: P0,
                        card: def.name,
                        face: face_ix,
                        costs: Castings::only(
                            u8::try_from(option_index).expect("casting option index"),
                        ),
                    },
                ));
                openings.push(opening);
            }
        }
        if face.abilities.iter().any(|ability| {
            matches!(
                ability.rule(),
                Some(RuleChange {
                    what: Governed::Counter(Objects::This),
                    when: When::Never,
                    ..
                })
            )
        }) {
            let cast = Action::cast_face(P0, def.name, face_ix);
            let needs_spell = face.abilities.iter().any(|ability| {
                ability
                    .targets()
                    .iter()
                    .any(|target| target.kind == TargetKind::Spell)
            });
            let mut opening = if needs_spell {
                let mut opening = opponent_lead(
                    def,
                    "respond with a spell that can't be countered",
                    props::ARTIFACT.card,
                );
                opening.stimuli.push(Stimulus::TryRespond(P0, cast));
                opening
            } else {
                let mut opening =
                    Opening::new(def, Place::Hand, "cast a spell that can't be countered");
                let setup = &mut opening.start.setup.players[P0.index()];
                let mut permanents = setup.permanents.to_vec();
                let required_mana = usize::from(face.cost.mana_value());
                let extra = required_mana.saturating_sub(permanents.len());
                permanents.extend(std::iter::repeat_n(Permanent::new(names::PLAINS), extra));
                setup.permanents = Vec::leak(permanents);
                opening.stimuli.push(Stimulus::Try(cast));
                opening
            };
            opening.stimuli.extend([
                Stimulus::TryRespond(P1, Action::cast(P1, props::INSTANT.card)),
                Stimulus::Aim(Action::choose(
                    P1,
                    DecisionKind::Target,
                    def.face_name(face_ix),
                )),
            ]);
            openings.push(opening);
        }
        let response = Stimulus::TryRespond(P0, Action::cast_face(P0, def.name, face_ix));
        if face.spell_ability().is_some_and(needs_red_lead) {
            let lead = names::MONSS_GOBLIN_RAIDERS;
            let mut opening = opponent_lead(def, "respond to a red spell", lead);
            opening.permanent(P1, names::MOUNTAIN);
            opening.admit(def, lead);
            opening.stimuli.push(response);
            openings.push(opening);
        }
        if face.spell_ability().is_some_and(needs_colorless_lead) {
            let mut opening = opponent_lead(
                def,
                "respond to a colorless spell",
                props::COLORLESS_CREATURE.card,
            );
            opening.stimuli.push(response);
            openings.push(opening);
        }
    }
    openings.extend(face_spell_targets_by_mana_value(def));
    openings
}

/// The ordinary leads are white or blue. A spell that checks for red at
/// resolution needs another spell on the stack to exercise its counter effect.
fn needs_red_lead(ability: &vellum_card::Ability) -> bool {
    crate::derive::instructions(ability).any(|(effect, targets)| {
        let Effect::If {
            condition: Condition::Is(Objects::Target(spec), filter),
            ..
        } = effect
        else {
            return false;
        };
        targets[spec.index()].kind.spells() && *filter == Filter::Colors(vellum_card::Colors::RED)
    })
}

/// A free spell satisfies a colorless restriction and leaves the opponent mana to pay
/// an "unless" cost. Countering your own spell cannot distinguish who is asked to pay.
fn needs_colorless_lead(ability: &vellum_card::Ability) -> bool {
    crate::derive::instructions(ability).any(|(effect, targets)| {
        targets
            .iter()
            .any(|target| target.kind.spells() && target.filter == Filter::Colorless)
            || matches!(
                effect,
                Effect::Unless { player: Players::ControllerOf(Objects::Target(spec)), .. }
                    if targets[spec.index()].kind.spells()
            )
    })
}

/// Whether a filter restricts by mana value, however deeply it is combined.
fn restricts_mana_value(filter: Filter) -> bool {
    match filter {
        Filter::Stat {
            stat: Stat::ManaValue,
            ..
        } => true,
        Filter::Not(inner) => restricts_mana_value(*inner),
        Filter::All(parts) | Filter::AnyOf(parts) => parts.iter().any(|&p| restricts_mana_value(p)),
        _ => false,
    }
}

/// A spell ability that targets a spell by its mana value, as a counterspell for mana value
/// four or greater does, responds to a spell of the opponent's that the filter accepts. The
/// default leads, a sorcery and a vanilla creature, cost too little for such a filter.
fn face_spell_targets_by_mana_value(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for face_ix in def.printed_face_ixs() {
        let face = def.face(face_ix);
        let Some(filter) = face.spell_ability().and_then(|ability| {
            ability
                .targets()
                .iter()
                .find(|t| t.kind.spells() && restricts_mana_value(t.filter))
                .map(|t| t.filter)
        }) else {
            continue;
        };
        // The first prop that the filter accepts and the opponent can afford with a few lands:
        // a scenario names only its card, its tokens, basic lands and props.
        let Some(lead) = props::ALL
            .iter()
            .filter_map(|prop| CARDS.get(prop.card))
            .find(|card| {
                let front = card.front();
                card.name != def.name
                    && !front.types.contains(Types::LAND)
                    && !front.types.intersects(Types::INSTANT.union(Types::SORCERY))
                    && front.cost.mana_value() <= 6
                    && matches(filter, card, P1, Zone::Stack)
            })
        else {
            continue;
        };
        let mut opening = opponent_lead(def, "respond to an expensive spell", lead.name);
        let setup = &mut opening.start.setup.players[P1.index()];
        let mut permanents = setup.permanents.to_vec();
        let needed = usize::from(lead.front().cost.mana_value()).saturating_sub(permanents.len());
        permanents.extend(std::iter::repeat_n(Permanent::new(names::PLAINS), needed));
        setup.permanents = Vec::leak(permanents);
        opening.stimuli.push(Stimulus::TryRespond(
            P0,
            Action::cast_face(P0, def.name, face_ix),
        ));
        openings.push(opening);
    }
    openings
}

/// Keep the starting hand when it already contains a card that can pay the exile cost.
fn add_pitch_cards(def: &CardDef, opening: &mut Opening, parts: &[CostPart]) {
    for part in parts {
        let CostPart::Chosen(CostAction::Exile, chosen) = part else {
            continue;
        };
        if chosen.zone != Zone::Hand {
            continue;
        }
        let eligible = |name: &str| {
            name != def.name
                && CARDS
                    .get(name)
                    .is_some_and(|card| matches(chosen.filter, card, P0, Zone::Hand))
        };
        let hand = opening.start.setup.players[P0.index()].hand;
        if !hand.iter().any(|card| eligible(card))
            && let Some(prop) = props::ALL.iter().find(|prop| eligible(prop.card))
        {
            opening.hand(P0, prop.card);
        }
    }
}

/// Give the active opponent a spell with no cast-time choices for the source to answer.
/// Leave Counterspell available so the walk records passing priority to resolve the
/// response even when the caster had no choices to make while paying for it.
pub(super) fn opponent_lead(def: &'static CardDef, label: &str, lead: &'static str) -> Opening {
    let mut opening = Opening::new(def, Place::Hand, label);
    opening.start = opening
        .start
        .at(LAST_TURN, P1, TurnStep::PrecombatMain)
        .hand(P1, Vec::leak(vec![lead, props::INSTANT.card]));
    let setup = &mut opening.start.setup.players[P1.index()];
    // XMage untaps the active player's permanents at the start of a scenario.
    let mut permanents = setup.permanents.to_vec();
    for permanent in &mut permanents {
        permanent.tapped = false;
    }
    permanents.push(Permanent::new(names::PLAINS));
    setup.permanents = Vec::leak(permanents);
    opening.stimuli.push(Stimulus::Act(Action::cast(P1, lead)));
    opening
}

/// One spell-targeting ability (or mode) on `def` that can respond to a spell on the stack.
struct SpellTarget {
    place: Place,
    face_ix: FaceIx,
    action: Action,
    mode: Option<usize>,
    spec: TargetSpec,
    /// Only spells and activated abilities can be asserted unavailable on a near-miss spell;
    /// a flash creature with an enters trigger can still be cast even with no target.
    check_unavailable: bool,
}

fn spell_targets(def: &'static CardDef) -> Vec<SpellTarget> {
    let mut out = Vec::new();
    for face_ix in def.printed_face_ixs() {
        let face = def.face(face_ix);
        for (ability_ix, ability) in face.abilities.iter().enumerate() {
            let (place, action, check_unavailable) = match ability.kind() {
                AbilityKind::Spell => (Place::Hand, Action::cast_face(P0, def.name, face_ix), true),
                AbilityKind::Activated if ability.zones().contains(Zone::Battlefield) => {
                    let Ok(ix) = u8::try_from(ability_ix) else {
                        continue;
                    };
                    (
                        Place::Battlefield(face_ix),
                        Action::activate(P0, def.face_name(face_ix), ix),
                        true,
                    )
                }
                AbilityKind::Triggered
                    if face.keywords.contains(Keywords::FLASH)
                        && ability
                            .trigger()
                            .is_some_and(|t| matches!(t.event, TriggerEvent::Enters)) =>
                {
                    (Place::Hand, Action::cast_face(P0, def.name, face_ix), false)
                }
                _ => continue,
            };
            for &spec in ability.targets() {
                if spec.kind.spells() {
                    out.push(SpellTarget {
                        place,
                        face_ix,
                        action,
                        mode: None,
                        spec,
                        check_unavailable,
                    });
                }
            }
            if let Some(modal) = ability.modes() {
                for (mode_ix, mode) in modal.modes.iter().enumerate() {
                    for &spec in mode.targets {
                        if spec.kind.spells() {
                            out.push(SpellTarget {
                                place,
                                face_ix,
                                action,
                                mode: Some(mode_ix),
                                spec,
                                check_unavailable,
                            });
                        }
                    }
                }
            }
        }
    }
    out
}

/// Filters that swap one subtype, color or stat comparison leaf of `filter`, matching the
/// neighbours the mutation code generates for target filters.
fn leaf_swapped(filter: Filter) -> Vec<Filter> {
    match filter {
        Filter::SubtypeWord(word) => {
            let other = match word.read(&Words::NONE) {
                Subtype::Aura => Subtype::Equipment,
                _ => Subtype::Aura,
            };
            vec![Filter::SubtypeWord(SubtypeWord::new(other))]
        }
        Filter::ColorWords(words) => {
            let current = words.read(&Words::NONE);
            let other = Colors::EACH
                .into_iter()
                .find(|&c| !current.contains(c))
                .unwrap_or(Colors::WHITE);
            vec![Filter::ColorWords(ColorWords::new(other))]
        }
        Filter::Stat { stat, cmp, value } => {
            let other = match cmp {
                Comparison::AtLeast => Comparison::LessThan,
                Comparison::AtMost | Comparison::Equal => Comparison::MoreThan,
                Comparison::MoreThan => Comparison::AtMost,
                Comparison::LessThan | Comparison::Prime => Comparison::AtLeast,
            };
            vec![Filter::Stat {
                stat,
                cmp: other,
                value,
            }]
        }
        Filter::AnyOf(parts) | Filter::All(parts) => {
            let any_of = matches!(filter, Filter::AnyOf(_));
            parts
                .iter()
                .enumerate()
                .flat_map(|(i, &part)| {
                    leaf_swapped(part).into_iter().map(move |inner| {
                        let mut next = parts.to_vec();
                        next[i] = inner;
                        if any_of {
                            Filter::AnyOf(Vec::leak(next))
                        } else {
                            Filter::All(Vec::leak(next))
                        }
                    })
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Whether `card` is a castable spell on an empty stack without complex cast-time costs.
fn castable_lead(def: &CardDef, card: &CardDef, untargeted_only: bool) -> bool {
    if card.name == def.name {
        return false;
    }
    let face = card.front();
    if face.types.contains(Types::LAND)
        // A card with no mana cost, such as Evermind, can't be cast (see CR 118.6).
        || !face.has_mana_cost
        || face.cast_condition.is_some()
        || face.is_legendary_spell()
        || !face.additional_cost.is_empty()
        || face.cost.x > 0
        || face.cost.mana_value() > 5
    {
        return false;
    }
    let Some(spell) = face.spell_ability() else {
        return true;
    };
    if spell.modes().is_some() {
        return false;
    }
    if untargeted_only {
        return spell.targets().is_empty();
    }
    spell.targets().iter().all(|t| {
        matches!(
            t.kind,
            TargetKind::Permanent | TargetKind::PermanentOrPlayer | TargetKind::Player
        )
    })
}

static LEADS_BY_MV: std::sync::OnceLock<Vec<&'static CardDef>> = std::sync::OnceLock::new();

/// Find a castable spell `(caster, lead)` satisfying `wanted`, preferring `P1` as caster and
/// props before general implemented cards.
fn pick_lead(
    def: &CardDef,
    preferred_seats: &[Seat],
    untargeted_only: bool,
    wanted: impl Fn(Seat, &'static CardDef) -> bool,
) -> Option<(Seat, &'static CardDef)> {
    let props_order = [
        props::VANILLA,
        props::EQUIPMENT,
        props::PLANESWALKER,
        props::FLASH_CREATURE,
        props::REGENERATION,
        props::SORCERY,
        props::UNTARGETED_SPELL,
        props::FLIER,
        props::GREEN_WHITE_CREATURE,
        props::ARTIFACT,
        props::COLORLESS_CREATURE,
    ];
    for &seat in preferred_seats {
        if let Some(card) = props_order
            .into_iter()
            .filter_map(|p| CARDS.get(p.card))
            .find(|&c| castable_lead(def, c, untargeted_only) && wanted(seat, c))
        {
            return Some((seat, card));
        }
        let by_mv = LEADS_BY_MV.get_or_init(|| {
            let mut list = crate::derive::partner_cards().to_vec();
            list.sort_by_key(|c| (c.front().cost.mana_value(), c.name));
            list
        });
        let non_aura = |c: &&CardDef| {
            !c.front()
                .subtypes
                .read(&Words::NONE)
                .contains(Subtype::Aura)
        };
        if let Some(card) = by_mv
            .iter()
            .copied()
            .find(|c| castable_lead(def, c, untargeted_only) && non_aura(c) && wanted(seat, c))
        {
            return Some((seat, card));
        }
        if !untargeted_only
            && let Some(card) = by_mv
                .iter()
                .copied()
                .find(|c| castable_lead(def, c, false) && wanted(seat, c))
        {
            return Some((seat, card));
        }
    }
    None
}

/// Add basic lands to `player`'s battlefield so they can pay `cost` on top of existing costs.
fn add_lands_for_cost(scenario: &mut Scenario, player: Seat, cost: ManaCost) {
    let setup = &mut scenario.setup.players[player.index()];
    let mut permanents = setup.permanents.to_vec();
    let colored = [
        (cost.symbols[0], names::PLAINS),
        (cost.symbols[1], names::ISLAND),
        (cost.symbols[2], names::SWAMP),
        (cost.symbols[3], names::MOUNTAIN),
        (cost.symbols[4], names::FOREST),
        (cost.symbols[5], names::STRIP_MINE),
    ];
    for (count, land) in colored {
        permanents.extend(std::iter::repeat_n(
            Permanent::new(land),
            usize::from(count),
        ));
    }
    permanents.extend(std::iter::repeat_n(
        Permanent::new(names::PLAINS),
        usize::from(cost.generic),
    ));
    setup.permanents = Vec::leak(permanents);
}

/// Appended openings that respond to an exclusive castable spell for each branch and leaf of
/// every spell-targeting ability or mode on `def` (spell, activated, or flash enters trigger).
pub(in crate::derive) fn spell_target_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    let mut seen: Vec<(Place, Option<usize>, Seat, &'static str)> = Vec::new();
    for target in spell_targets(def) {
        let filter = target.spec.filter;
        let seats: Vec<Seat> = {
            let mut s: Vec<Seat> = sides(filter).collect();
            // Prefer P1 so "unless its controller pays" and opponent-spell filters work.
            s.reverse();
            s
        };
        let mut alts: Vec<Filter> = narrowed(filter)
            .into_iter()
            .chain(type_swapped(filter))
            .chain(leaf_swapped(filter))
            .collect();
        if filter == Filter::Any {
            alts.push(Filter::Types(Types::CREATURE));
        }
        let mut leads = Vec::new();
        for alt in alts {
            if let Some(found) = pick_lead(def, &seats, false, |seat, card| {
                matches(filter, card, seat, Zone::Stack) && !matches(alt, card, seat, Zone::Stack)
            }) {
                leads.push(found);
            }
        }
        if leads.is_empty()
            && let Some(found) = pick_lead(def, &seats, false, |seat, card| {
                matches(filter, card, seat, Zone::Stack)
            })
        {
            leads.push(found);
        }
        for (caster, lead) in leads {
            let key = (target.place, target.mode, caster, lead.name);
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let mut opening =
                Opening::new(def, target.place, format!("respond to {} spell", lead.name));
            if caster == P1 {
                opening.start = opening
                    .start
                    .at(LAST_TURN, P1, TurnStep::PrecombatMain)
                    .hand(P1, Vec::leak(vec![lead.name]));
                let setup = &mut opening.start.setup.players[P1.index()];
                let mut permanents = setup.permanents.to_vec();
                for permanent in &mut permanents {
                    permanent.tapped = false;
                }
                setup.permanents = Vec::leak(permanents);
            } else {
                opening.hand(P0, lead.name);
            }
            opening.admit(def, lead.name);
            add_lands_for_cost(&mut opening.start, caster, lead.front().cost);
            opening
                .stimuli
                .push(Stimulus::Try(Action::cast(caster, lead.name)));
            opening
                .stimuli
                .push(Stimulus::TryRespond(P0, target.action));
            if let Some(mode_ix) = target.mode {
                opening.stimuli.push(Stimulus::Aim(Action::answer(
                    P0,
                    DecisionKind::Mode,
                    Pick::Number { n: mode_ix as u64 },
                )));
            }
            openings.push(opening);
        }
    }
    openings
}

/// Appended unavailable scenarios where an otherwise legal spell on the stack violates one
/// predicate of a spell target filter at a time (including spell type and controller), with
/// permanent and graveyard targets removed so a mutant that broadens the filter or makes the
/// target optional becomes castable or activatable and fails the assertion.
pub(in crate::derive) fn spell_target_unavailable(
    cards: &'static CardTable,
    def: &'static CardDef,
    next_index: usize,
) -> Vec<Scenario> {
    let mut scenarios = Vec::new();
    let mut seen: Vec<(Place, Seat, &'static str)> = Vec::new();
    for target in spell_targets(def) {
        if !target.check_unavailable || target.spec.filter == Filter::Any {
            continue;
        }
        let filter = target.spec.filter;
        let mut misses = missed(filter);
        if matches!(filter, Filter::AnyOf(_)) {
            misses.push(Filter::Not(Box::leak(Box::new(filter))));
        }
        let all_seats = [P1, P0];
        for miss in misses {
            let Some((caster, lead)) = pick_lead(def, &all_seats, true, |seat, card| {
                matches(miss, card, seat, Zone::Stack) && !matches(filter, card, seat, Zone::Stack)
            }) else {
                continue;
            };
            let key = (target.place, caster, lead.name);
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let base = start(def, target.place, None);
            let mut scenario = without_targets(def, target.place, &base).unwrap_or(base);
            if caster == P1 {
                scenario = scenario
                    .at(LAST_TURN, P1, TurnStep::PrecombatMain)
                    .hand(P1, Vec::leak(vec![lead.name]));
                let setup = &mut scenario.setup.players[P1.index()];
                let mut permanents = setup.permanents.to_vec();
                for permanent in &mut permanents {
                    permanent.tapped = false;
                }
                setup.permanents = Vec::leak(permanents);
            } else {
                let setup = &mut scenario.setup.players[P0.index()];
                if !setup.hand.contains(&lead.name) {
                    setup.hand = Vec::leak([setup.hand, &[lead.name]].concat());
                }
            }
            if lead.name != def.name && !crate::scenario_names::is_shared(lead.name) {
                scenario.interaction = Vec::leak([scenario.interaction, &[lead.name]].concat());
            }
            add_lands_for_cost(&mut scenario, caster, lead.front().cost);
            let assertion = Action::assert(match target.place {
                Place::Hand => Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: def.name,
                    available: false,
                },
                _ => Assertion::ActivationAvailable {
                    player: P0,
                    card: def.face_name(target.face_ix),
                    available: false,
                },
            });
            let mut actions = vec![Action::cast(caster, lead.name)];
            if caster == P1 {
                actions.push(Action::pass(P1));
            }
            actions.push(assertion);
            let name = String::leak(format!(
                "{PREFIX} {}: unavailable {} on {}",
                next_index + scenarios.len(),
                target.place.words(),
                lead.name,
            ));
            let candidate = Scenario {
                name,
                actions: Vec::leak(actions),
                ..scenario
            };
            if vellum_scenario::run(cards, &candidate).is_ok() {
                scenarios.push(candidate);
            }
        }
    }
    scenarios
}
