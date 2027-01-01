//! Contrasting activation-cost openings for total-power bounds, `AbilityCondition` gates,
//! and sacrifice-cost fodder counts and filters.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Comparison, Condition, CostAction, CostPart,
    CounterKind, Face, Filter, ManaCost, Measure, Modification, Node, Objects, Players, Span,
    Supertypes, Tally, Types, Zone,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, Permanent};
use vellum_scenario_types::ME;

use super::super::Opening;
use super::super::opening::{lands_for_mana_spent, matches, source_name};
use super::{admit_spare, spare_sources};
use crate::derive::play::Stimulus;
use crate::derive::position::apart::opponents_artifact_apart;
use crate::derive::position::{Place, TURN};
use crate::{CARDS, names, props};

/// Contrasting openings for crew/saddle total-power costs (one short of the required power,
/// and a non-artifact creature of sufficient power) and for activated abilities gated by an
/// `AbilityCondition` (empty hand, snow permanent count, or creature-died tally).
pub(super) fn append_power_and_condition_openings(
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
        let all_battlefield_tap = matches!(place, Place::Battlefield(_))
            && face
                .abilities
                .iter()
                .filter(|a| {
                    a.kind() == AbilityKind::Activated && a.zones().contains(Zone::Battlefield)
                })
                .all(|a| a.cost().does(CostAction::Tap));
        let source = source_name(def, place);
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !ability.zones().contains(zone) {
                continue;
            }
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            let price = ability.cost().mana;
            let fixed = ManaCost { x: 0, ..price };
            let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
                continue;
            };

            // Crew / saddle total-power bounds and creature-vs-artifact filter contrast.
            if let Some(Measure::TotalPower(power)) = ability.cost().measure()
                && power > 0
                && matches!(place, Place::Battlefield(_))
            {
                // A non-artifact creature of sufficient power kills `Creature -> Artifact` on
                // the materials filter, which Ornithopter (an artifact creature) cannot kill.
                let mut non_artifact = Opening::new(
                    def,
                    place,
                    format!("pay ability {index} with a non-artifact creature"),
                );
                let mut res = lands.clone();
                let extra_counters = power.saturating_sub(2);
                res.push(
                    Permanent::new(props::VANILLA.card)
                        .counters(CounterKind::PlusOne, extra_counters),
                );
                clear_other_creatures(&mut non_artifact, def);
                non_artifact.fund(def, &res);
                non_artifact
                    .stimuli
                    .push(Stimulus::Try(Action::activate(P0, source, index)));
                openings.push(non_artifact);

                // When `power >= 2`, a single creature with `power - 1` cannot pay the cost,
                // killing `TotalPower(n)` -> `TotalPower(n - 1)`.
                if power >= 2
                    && let Some(creature) = short_creature(face, power - 1)
                {
                    let mut short = Opening::new(
                        def,
                        place,
                        format!("cannot pay ability {index} with power {}", power - 1),
                    );
                    let mut res = lands.clone();
                    res.push(creature);
                    clear_other_creatures(&mut short, def);
                    short.fund(def, &res);
                    // The assertion asks about every ability of the source, and a tapped source
                    // can still be crewed but can't activate an ability whose cost has {T}.
                    if another_ability_taps(face, usize::from(index)) {
                        tap_source(&mut short, def);
                    }
                    // For the same reason it starts without the counters that another ability
                    // of it removes as a cost, as Meldweb Strider's oil counter.
                    if another_ability_removes_counters(face, usize::from(index)) {
                        clear_source_counters(&mut short, def);
                    }
                    short.stimuli = vec![
                        Stimulus::Act(ME.can_activate(source, false)),
                        Stimulus::Keep,
                    ];
                    openings.push(short);
                }
            }

            // Activated abilities gated by an `AbilityCondition`.
            if let Some(cond) = ability.condition()
                && let Some(kind) = classify_condition(cond)
            {
                emit_condition_openings(
                    def,
                    place,
                    source,
                    source,
                    index,
                    ability,
                    fixed,
                    &lands,
                    all_battlefield_tap,
                    kind,
                    openings,
                );
            }
        }
    }
}

/// An untapped creature with `power` as the source with `face` leaves it, which can't pay a cost
/// that asks for more: one whose power no static ability of `face` changes, as "Other artifact creatures
/// you control get +2/+2." would. `None` where the face affects each creature tried.
fn short_creature(face: &Face, power: u8) -> Option<Permanent> {
    let affected = |card: &'static str| {
        let def = CARDS.get(card);
        (face.abilities.iter())
            .filter_map(Ability::layer)
            .filter(|spec| spec.modifications.iter().any(changes_power))
            .any(|spec| {
                let (Objects::All { filter, .. } | Objects::Other(&Objects::All { filter, .. })) =
                    spec.affected
                else {
                    return false;
                };
                def.is_some_and(|def| matches(filter, def, P0, Zone::Battlefield))
            })
    };
    [
        (props::COLORLESS_CREATURE.card, 0),
        (props::VANILLA.card, 2),
    ]
    .into_iter()
    .filter(|&(card, _)| !affected(card))
    .find_map(|(card, printed)| {
        let counters = power.checked_sub(printed)?;
        Some(Permanent::new(card).counters(CounterKind::PlusOne, counters))
    })
}

/// Whether `modification` changes a creature's power or may do so.
fn changes_power(modification: &Modification) -> bool {
    matches!(
        modification,
        Modification::DefinePt { .. }
            | Modification::ModifyPt(..)
            | Modification::ModifyPtLarge(..)
            | Modification::MultiplyPt { .. }
            | Modification::ModifyPtBy { .. }
            | Modification::SetBasePt(..)
            | Modification::SwitchPt
    )
}

/// Whether an activated ability of `face` other than the one at `index` has {T} in its cost.
fn another_ability_taps(face: &Face, index: usize) -> bool {
    (face.abilities.iter().enumerate()).any(|(i, a)| {
        i != index && a.kind() == AbilityKind::Activated && a.cost().does(CostAction::Tap)
    })
}

/// Whether an activated ability of `face` other than the one at `index` removes counters from the
/// permanent it is on as a cost.
fn another_ability_removes_counters(face: &Face, index: usize) -> bool {
    (face.abilities.iter().enumerate()).any(|(i, a)| {
        i != index && a.kind() == AbilityKind::Activated && a.cost().removes().is_some()
    })
}

/// Starts with no counters on player 0's permanents named as `def`.
fn clear_source_counters(out: &mut Opening, def: &CardDef) {
    let mine = &mut out.start.setup.players[P0.index()];
    let mut board = mine.permanents.to_vec();
    for perm in board.iter_mut().filter(|p| p.card == def.name) {
        perm.counters = None;
    }
    mine.permanents = Vec::leak(board);
}

/// Starts with player 0's permanents named as `def` tapped.
fn tap_source(out: &mut Opening, def: &CardDef) {
    let mine = &mut out.start.setup.players[P0.index()];
    let mut board = mine.permanents.to_vec();
    for perm in board.iter_mut().filter(|p| p.card == def.name) {
        perm.tapped = true;
    }
    mine.permanents = Vec::leak(board);
}

/// The openings of each activated ability whose condition `classify` accepts: the condition met
/// with exactly the mana the ability costs and with one more, and the condition not met.
pub(super) fn append_condition_openings(
    def: &'static CardDef,
    classify: fn(&Condition) -> Option<ActivatedCondition>,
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
        let activated =
            |a: &Ability| a.kind() == AbilityKind::Activated && a.zones().contains(zone);
        let all_battlefield_tap = zone == Zone::Battlefield
            && face
                .abilities
                .iter()
                .filter(|a| activated(a))
                .all(|a| a.cost().does(CostAction::Tap));
        for (index, ability) in face.abilities.iter().enumerate() {
            let Some(kind) = ability.condition().and_then(classify) else {
                continue;
            };
            let fixed = ManaCost {
                x: 0,
                ..ability.cost().mana
            };
            if let (true, Ok(index), Some(lands)) = (
                activated(ability),
                u8::try_from(index),
                lands_for_mana_spent(fixed, ManaCost::NONE),
            ) {
                emit_condition_openings(
                    def,
                    place,
                    source_name(def, place),
                    source_name(def, place),
                    index,
                    ability,
                    fixed,
                    &lands,
                    all_battlefield_tap,
                    kind,
                    openings,
                );
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum ActivatedCondition {
    EmptyHand,
    SnowAtLeast(u8),
    CreaturesDied,
    LifeGained(u8),
}

fn classify_condition(cond: &Condition) -> Option<ActivatedCondition> {
    if let Condition::Compare(
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Hand,
            players: Players::You,
            ..
        }),
        Comparison::Equal,
        Amount::Fixed(0),
    ) = cond
    {
        return Some(ActivatedCondition::EmptyHand);
    }
    if let Condition::Compare(
        Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        Comparison::AtLeast,
        Amount::Fixed(n),
    ) = cond
        && *n > 0
    {
        let (mut snow, mut yours) = (false, false);
        filter.walk(&mut |node| match node {
            Node::Filter(Filter::Supertypes(s)) if s.contains(Supertypes::SNOW) => snow = true,
            Node::Filter(Filter::Whose(Players::You | Players::YouAnd(Players::EachTeammate))) => {
                yours = true;
            }
            _ => {}
        });
        if snow && yours {
            return Some(ActivatedCondition::SnowAtLeast(*n));
        }
    }
    if cond.any(&|c| {
        matches!(
            *c,
            Condition::Compare(Amount::Tally(_, Tally::CreaturesDied, Span::ThisTurn), _, _,)
        )
    }) {
        return Some(ActivatedCondition::CreaturesDied);
    }
    None
}

fn snow_land_name(def: &CardDef) -> Option<&'static str> {
    crate::derive::partner_cards()
        .iter()
        .copied()
        .find(|c| {
            c.name != def.name
                && c.front().types.contains(Types::LAND)
                && c.front().supertypes.contains(Supertypes::SNOW)
        })
        .map(|c| c.name)
}

/// Player 0 exiles a creature of theirs whose power is `n`, or one less where the condition is
/// not to be met, and gains that much life. False where the position would show nothing.
fn gain_life(
    out: &mut Opening,
    def: &'static CardDef,
    n: u8,
    satisfied: bool,
    mut resources: Vec<Permanent>,
) -> bool {
    // Only a permanent's abilities have an assertion that they are not offered.
    if !satisfied && !matches!(out.place, Place::Battlefield(_)) {
        return false;
    }
    let gain = if satisfied { n } else { n - 1 };
    let creature =
        Permanent::new(props::COLORLESS_CREATURE.card).counters(CounterKind::PlusOne, gain);
    if gain > 0 {
        resources.extend([creature, Permanent::new(names::PLAINS)]);
    }
    out.fund(def, &resources);
    if gain > 0 {
        out.cast(def, P0, names::SWORDS_TO_PLOWSHARES);
        out.aim(P0, creature.card);
    }
    true
}

impl ActivatedCondition {
    /// Set up `lands` and a position where the condition is met, or just misses being met where
    /// `satisfied` is false. False where no such position can be set up.
    fn arrange(
        self,
        out: &mut Opening,
        def: &'static CardDef,
        satisfied: bool,
        lands: &[Permanent],
    ) -> bool {
        let mut res = lands.to_vec();
        match self {
            ActivatedCondition::EmptyHand => {
                out.start.setup.players[P0.index()].hand = if satisfied {
                    &[]
                } else {
                    &[props::VANILLA.card]
                };
                out.fund(def, &res);
            }
            ActivatedCondition::SnowAtLeast(n) => {
                let Some(snow) = snow_land_name(def) else {
                    return false;
                };
                let count = if satisfied { n } else { n.saturating_sub(1) };
                for _ in 0..count {
                    res.push(Permanent::new(snow).tapped());
                }
                out.fund(def, &res);
                out.admit(def, snow);
            }
            ActivatedCondition::CreaturesDied => {
                if satisfied {
                    res.push(Permanent::new(props::GREEN_CREATURE.card));
                    res.push(Permanent::new(names::PLAINS));
                    res.push(Permanent::new(names::PLAINS));
                }
                out.fund(def, &res);
                if satisfied {
                    out.cast(def, P0, names::GET_LOST);
                    out.aim(P0, props::GREEN_CREATURE.card);
                }
            }
            ActivatedCondition::LifeGained(n) => return gain_life(out, def, n, satisfied, res),
        }
        true
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_condition_openings(
    def: &'static CardDef,
    place: Place,
    face_name: &'static str,
    source: &'static str,
    index: u8,
    ability: &Ability,
    fixed: ManaCost,
    lands: &[Permanent],
    all_battlefield_tap: bool,
    kind: ActivatedCondition,
    openings: &mut Vec<Opening>,
) {
    let apply = |out: &mut Opening, satisfied: bool, lands: &[Permanent]| {
        kind.arrange(out, def, satisfied, lands)
    };

    let activate = Stimulus::Try(Action::activate(P0, source, index));
    // 1. Exact mana with condition satisfied.
    let mut exact = Opening::new(
        def,
        place,
        format!("satisfy condition and pay exactly for ability {index}"),
    );
    if apply(&mut exact, true, lands) {
        exact.stimuli.push(activate);
        openings.push(exact);
    }

    // 2. Spare mana with condition satisfied.
    if fixed.generic > 0
        && def.name != names::LEONIN_SCIMITAR
        && let Some(sources) = spare_sources(fixed)
    {
        let mut spare = Opening::new(
            def,
            place,
            format!("satisfy condition and spend one mana after ability {index}"),
        );
        if apply(&mut spare, true, &sources) {
            admit_spare(&mut spare, def, &sources);
            spare.stimuli.push(activate);
            spare.cast(def, P0, names::LEONIN_SCIMITAR);
            spare.stimuli.push(Stimulus::Quiet);
            openings.push(spare);
        }
    }

    // 3. Tapped source check with condition satisfied.
    if all_battlefield_tap && ability.cost().does(CostAction::Tap) {
        let mut tapped = Opening::new(
            def,
            place,
            format!("satisfy condition and verify tapped ability {index} cannot activate"),
        );
        tapped.start = tapped.start.at(TURN, P0, TurnStep::PrecombatMain);
        if apply(&mut tapped, true, lands) {
            give_an_action(&mut tapped, kind);
            tap_source(&mut tapped, def);
            tapped
                .stimuli
                .push(Stimulus::Act(ME.can_activate(face_name, false)));
            tapped.stimuli.push(Stimulus::Keep);
            openings.push(tapped);
        }
    }

    // 4. Condition violated: cannot activate.
    let mut violated = Opening::new(
        def,
        place,
        format!("cannot activate ability {index} when condition fails"),
    );
    violated.start = violated.start.at(TURN, P0, TurnStep::PrecombatMain);
    if apply(&mut violated, false, lands) {
        give_an_action(&mut violated, kind);
        violated
            .stimuli
            .push(Stimulus::Act(ME.can_activate(face_name, false)));
        violated.stimuli.push(Stimulus::Keep);
        openings.push(violated);
    }
}

/// Give player 0 an equip ability to activate where the condition is about an empty hand. The
/// engine passes for a player who can do nothing, and an assertion that an ability can't be
/// activated needs their priority.
fn give_an_action(out: &mut Opening, kind: ActivatedCondition) {
    if matches!(kind, ActivatedCondition::EmptyHand) {
        for card in [props::EQUIPMENT.card, props::VANILLA.card, names::PLAINS] {
            out.permanent(P0, card);
        }
    }
}

/// Openings for activated abilities that sacrifice tokens, typed permanents, or subtyped
/// permanents: exact count with exact mana, `count - 1` contrast, and artifact/creature
/// filter contrast so `CostPart` and `ActivatedGeneric` mutants are killed.
pub(super) fn append_sacrifice_cost_openings(def: &'static CardDef, openings: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let (face, zone) = match place {
            Place::Hand => (def.front(), Zone::Hand),
            Place::Graveyard => (def.front(), Zone::Graveyard),
            Place::Exile => (def.front(), Zone::Exile),
            Place::Battlefield(f) => (def.face(f), Zone::Battlefield),
            Place::Mana(..) => continue,
        };
        let source = source_name(def, place);
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !ability.zones().contains(zone) {
                continue;
            }
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            let Some((chosen_filter, count, other)) = sacrifice_part(ability) else {
                continue;
            };
            let fixed = ManaCost {
                x: 0,
                ..ability.cost().mana
            };
            let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
                continue;
            };
            let Some((fodder, admit_card)) = sacrifice_fodder(def, chosen_filter) else {
                continue;
            };

            // Exact count + exact mana, clearing other non-source permanents of P0 so the
            // sacrificed permanent is unambiguously the fodder we supplied.
            let mut exact = Opening::new(
                def,
                place,
                format!("sacrifice exact fodder for ability {index}"),
            );
            clear_p0_non_source(&mut exact, def);
            let mut res = lands.clone();
            for _ in 0..count {
                res.push(fodder);
            }
            exact.fund(def, &res);
            if let Some(card) = admit_card {
                admit_fodder(&mut exact, def, fodder, card);
            }
            exact.start = opponents_artifact_apart(def, ability, &exact.start);
            exact
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            openings.push(exact);

            // When `count >= 2`, one fodder too few cannot activate.
            let own = pays_with_itself(def, place, chosen_filter, other);
            if count >= 2 + own && !another_is_payable(face, index, zone, lands.len()) {
                let fodders = count - own - 1;
                let mut short = Opening::new(
                    def,
                    place,
                    format!("cannot sacrifice {fodders} fodder for ability {index}"),
                );
                clear_p0_non_source(&mut short, def);
                let mut res = lands.clone();
                for _ in 0..fodders {
                    res.push(fodder);
                }
                short.fund(def, &res);
                if let Some(card) = admit_card.filter(|_| fodders > 0) {
                    admit_fodder(&mut short, def, fodder, card);
                }
                // Tried only: a cheaper sacrifice of the permanent's can be offered beside this
                // one, and a card with nothing else to do here gets no priority to ask at.
                short.stimuli = vec![
                    Stimulus::Try(ME.can_activate(source, false)),
                    Stimulus::Keep,
                ];
                openings.push(short);
            }

            // For `AnyOf([Artifact, Creature])` or similar, also supply a pure creature
            // fodder when `fodder` was a pure artifact so dropping either alternative fails.
            if let Filter::AnyOf(parts) = chosen_filter
                && parts.contains(&Filter::Types(Types::ARTIFACT))
                && parts.contains(&Filter::Types(Types::CREATURE))
            {
                let mut creature_only = Opening::new(
                    def,
                    place,
                    format!("sacrifice pure creature for ability {index}"),
                );
                clear_p0_non_source(&mut creature_only, def);
                let mut res = lands.clone();
                for _ in 0..count {
                    res.push(Permanent::new(props::VANILLA.card));
                }
                creature_only.fund(def, &res);
                creature_only
                    .stimuli
                    .push(Stimulus::Try(Action::activate(P0, source, index)));
                openings.push(creature_only);
            }
        }
    }
}

/// The filter and the number of the permanents the cost of `ability` sacrifices, and whether
/// they must be other than the card itself.
pub(super) fn sacrifice_part(ability: &Ability) -> Option<(Filter, u8, bool)> {
    ability.cost().parts().iter().find_map(|part| {
        let CostPart::Chosen(CostAction::Sacrifice, chosen) = *part else {
            return None;
        };
        let count = match chosen.measure {
            Measure::Count(n) if n > 0 => n,
            _ => 1,
        };
        Some((chosen.filter, count, chosen.other))
    })
}

/// How many of the permanents a "sacrifice [number] [filter]" cost asks for the card itself can
/// be: 1 where it is a permanent the filter accepts and the cost doesn't say "other", as Kuldotha
/// Forgemaster can be one of the three artifacts it sacrifices.
pub(super) fn pays_with_itself(def: &CardDef, place: Place, filter: Filter, other: bool) -> u8 {
    u8::from(
        matches!(place, Place::Battlefield(_))
            && !other
            && matches(filter, def, P0, Zone::Battlefield),
    )
}

/// Whether `face` has another activated ability that `lands` lands alone can pay for.
/// [`vellum_scenario_types::Assertion::ActivationAvailable`] asks about the whole permanent, so
/// a board that is one fodder short of the ability at `index` would still offer that other one,
/// as The Gold Saucer's coin flip is offered beside its draw.
pub(super) fn another_is_payable(face: &Face, index: u8, zone: Zone, lands: usize) -> bool {
    face.abilities.iter().enumerate().any(|(at, ability)| {
        at != usize::from(index)
            && ability.kind() == AbilityKind::Activated
            && ability.zones().contains(zone)
            && ability.targets().is_empty()
            && ability.condition().is_none()
            && ability
                .cost()
                .parts()
                .iter()
                .all(|&part| part == CostPart::TAP)
            && usize::from(ability.cost().mana.mana_value()) <= lands
    })
}

pub(super) fn admit_fodder(
    out: &mut Opening,
    def: &CardDef,
    fodder: Permanent,
    card: &'static str,
) {
    if fodder.token {
        // The maker must be in the game for the token to exist. Keep it out of play.
        let setup = &mut out.start.setup.players[P0.index()];
        setup.library = Vec::leak([setup.library, &[card]].concat());
    }
    out.admit(def, card);
}

/// The setup needs the card that defines the token. Use the source's own definition
/// before looking for a second card that creates a matching token.
pub(super) fn sacrifice_token(
    def: &CardDef,
    matches: impl Fn(&CardDef) -> bool,
) -> Option<(Permanent, Option<&'static str>)> {
    std::iter::once(def)
        .chain(crate::derive::partner_cards().iter().copied())
        .find_map(|maker| {
            let token = maker.tokens.iter().find(|token| matches(token))?;
            Some((
                Permanent::token(token.name),
                (maker.name != def.name).then_some(maker.name),
            ))
        })
}

fn sacrifice_fodder(def: &CardDef, filter: Filter) -> Option<(Permanent, Option<&'static str>)> {
    match filter {
        Filter::Token => sacrifice_token(def, |t| {
            t.front()
                .abilities
                .iter()
                .all(|a| a.kind() != AbilityKind::Mana)
        }),
        Filter::SubtypeWord(word) => {
            let subtype = word.read(&Words::NONE);
            if let Some(card) = crate::derive::partner_cards().iter().copied().find(|c| {
                c.name != def.name
                    && c.front().subtypes.read(&Words::NONE).contains(subtype)
                    && c.front()
                        .abilities
                        .iter()
                        .all(|a| a.kind() != AbilityKind::Mana)
            }) {
                return Some((Permanent::new(card.name), Some(card.name)));
            }
            // Subtypes that appear only on tokens (such as Treasure).
            sacrifice_token(def, |t| {
                t.front().subtypes.read(&Words::NONE).contains(subtype)
            })
        }
        Filter::Types(types) if types == Types::ARTIFACT => {
            Some((Permanent::new(props::ARTIFACT.card), None))
        }
        Filter::Types(types) if types == Types::CREATURE => {
            Some((Permanent::new(props::VANILLA.card), None))
        }
        Filter::AnyOf(parts)
            if parts.contains(&Filter::Types(Types::ARTIFACT))
                && parts.contains(&Filter::Types(Types::CREATURE)) =>
        {
            Some((Permanent::new(props::ARTIFACT.card), None))
        }
        _ => None,
    }
}

pub(super) fn clear_other_creatures(out: &mut Opening, def: &CardDef) {
    let mine = &mut out.start.setup.players[P0.index()];
    mine.permanents = Vec::leak(
        mine.permanents
            .iter()
            .copied()
            .filter(|p| {
                p.card == def.name
                    || !CARDS
                        .get(p.card)
                        .is_some_and(|c| c.face(p.face).types.contains(Types::CREATURE))
            })
            .collect(),
    );
}

pub(super) fn clear_p0_non_source(out: &mut Opening, def: &CardDef) {
    let mine = &mut out.start.setup.players[P0.index()];
    mine.permanents = Vec::leak(
        mine.permanents
            .iter()
            .copied()
            .filter(|p| p.card == def.name)
            .collect(),
    );
}
