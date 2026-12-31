//! A deterministic sideboard pass over an owned split and the opposing registered main.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use vellum_engine::card::mana::Kinds;
use vellum_engine::card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Effect, Face, FaceIx, Filter, Keywords,
    Players, SpecIx, StatValue, TargetKind, TargetSpec, TargetTone, Types, Words,
};
use vellum_engine::filter::{is_for_without_teams, matches_cast_face, reads};
use vellum_engine::{Decklist, Format, GameTable, LargeCardIx, ManaUnits, Seat, Zone};

use crate::{CardValues, Knowledge};

/// Recommends one-for-one spell swaps from a legal main and sideboard in a two-seat constructed
/// table. The other main must be the public registered list. Only original sideboard copies can
/// enter the main and only original main copies can leave it.
///
/// `accept` validates each proposed main, in canonical name order, against the owned pool and
/// any additional constraints of the caller. Rejected moves are rolled back. Returns the last
/// accepted improvement, or `None` to keep the original split.
pub fn recommend_sideboard<T>(
    table: &GameTable,
    seat: Seat,
    accept: &mut dyn FnMut(&Decklist) -> Option<T>,
) -> Option<T> {
    if table.format() != Format::CONSTRUCTED || table.seats() != 2 || seat.get() >= table.seats() {
        return None;
    }
    let sideboard = table.sideboard::<LargeCardIx>(seat);
    if sideboard.len() == 0 {
        return None;
    }
    let other = Seat::ALL[..usize::from(table.seats())]
        .iter()
        .copied()
        .find(|&other| is_for_without_teams(&Players::EachOpponent, other, seat))?;
    let registered: Vec<_> = table
        .deck::<LargeCardIx>(other)
        .map(|card| table.def(card))
        .collect();
    let mana = main_mana(table, seat);
    let values = CardValues::with(table, Knowledge::Estimate);
    let main = table.deck::<LargeCardIx>(seat);
    let mut counts = BTreeMap::<_, u16>::new();
    for card in table.deck::<LargeCardIx>(seat) {
        *counts.entry(table.def(card).name).or_default() += 1;
    }

    let rank = |card| {
        rank(
            table.def(card),
            values.get(card).value,
            &mana,
            &registered,
            seat,
            other,
        )
    };
    // A copy of a card already in the main has exactly the same matchup score.
    let mut cuts = ranked(main, &rank);
    let mut adds = ranked(sideboard, &rank);
    cuts.sort_by_key(|card| (card.score, card.name));
    adds.retain(|card| card.score.castable && card.score.targets != 0);
    adds.sort_by_key(|card| (Reverse(card.score), card.name));

    let mut result = None;
    for add in adds {
        for _ in 0..add.copies {
            let accepted = cuts.iter_mut().find_map(|cut| {
                if cut.copies == 0 || cut.score >= add.score || cut.cost.abs_diff(add.cost) > 1 {
                    return None;
                }
                *counts
                    .get_mut(cut.name)
                    .expect("the cut started in the main") -= 1;
                *counts.entry(add.name).or_default() += 1;
                let accepted = accept(&deck_rows(&counts));
                if accepted.is_some() {
                    cut.copies -= 1;
                } else {
                    *counts
                        .get_mut(cut.name)
                        .expect("the cut started in the main") += 1;
                    *counts.get_mut(add.name).expect("the addition was counted") -= 1;
                }
                accepted
            });
            let Some(accepted) = accepted else {
                break;
            };
            result = Some(accepted);
        }
    }
    result
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Score {
    castable: bool,
    live: bool,
    value: i32,
    targets: u16,
}

struct Ranked {
    name: &'static str,
    copies: u16,
    cost: u8,
    score: Score,
}

fn ranked(
    cards: impl Iterator<Item = LargeCardIx>,
    rank: &dyn Fn(LargeCardIx) -> Option<Ranked>,
) -> Vec<Ranked> {
    let mut counts = BTreeMap::<_, u16>::new();
    for card in cards {
        *counts.entry(card).or_default() += 1;
    }
    counts
        .into_iter()
        .filter_map(|(card, copies)| {
            let mut card = rank(card)?;
            card.copies = copies;
            Some(card)
        })
        .collect()
}

fn deck_rows(counts: &BTreeMap<&'static str, u16>) -> Vec<(u8, &'static str)> {
    let mut rows = Vec::new();
    for (&name, &count) in counts {
        let mut left = count;
        while left > 0 {
            let row = left.min(u16::from(u8::MAX)) as u8;
            rows.push((row, name));
            left -= u16::from(row);
        }
    }
    rows
}

fn rank(
    card: &CardDef,
    value: i16,
    mana: &ManaUnits,
    registered: &[&CardDef],
    seat: Seat,
    other: Seat,
) -> Option<Ranked> {
    // Keep lands, land backs and mana abilities in the original deck.
    if playable_faces(card).any(|face| {
        face.types.intersects(Types::LAND)
            || face
                .abilities
                .iter()
                .any(|ability| ability.kind() == AbilityKind::Mana)
    }) {
        return None;
    }
    let mut best = None;
    for face in playable_faces(card) {
        let mut cost = face.cost.paying_life(face.cost.phyrexian());
        cost.x = 0;
        let castable = face.has_mana_cost && mana.pays(cost);
        let (targets, live) = answers(face, registered, seat, other);
        let score = Score {
            castable,
            live,
            value: i32::from(value) + 2 * i32::from(targets),
            targets,
        };
        let cost = face.cost.mana_value();
        let key = (score, Reverse(cost));
        best = best.max(Some(key));
    }
    let (score, Reverse(cost)) = best?;
    Some(Ranked {
        name: card.name,
        copies: 0,
        cost,
        score,
    })
}

fn answers(face: &Face, registered: &[&CardDef], seat: Seat, other: Seat) -> (u16, bool) {
    let mut best = 0;
    let mut live = !face.types.intersects(Types::INSTANT.union(Types::SORCERY));
    for ability in face.abilities {
        let mut read = |effect: Option<&Effect>, targets: &[TargetSpec]| {
            let (count, usable) = effect.map_or((0, true), |effect| {
                answer_targets(effect, targets, face, registered, seat, other)
            });
            best = best.max(count);
            live |= ability.kind() == AbilityKind::Spell && usable;
        };

        match ability.targets_or_modes() {
            Ok(targets) => read(effect_of(ability), targets),
            Err(modal) => {
                for mode in modal.modes {
                    read(Some(mode.effect), mode.targets);
                }
            }
        }
    }
    // A spell with no spell ability can still have a use (for example an effect elsewhere on
    // the definition). Only a spell with an identified answer and no live mode is a dead card.
    (
        best,
        live || !face
            .abilities
            .iter()
            .any(|a| a.kind() == AbilityKind::Spell),
    )
}

fn effect_of(ability: &Ability) -> Option<&Effect> {
    match ability.body() {
        Behavior::Data(effect) => Some(effect),
        Behavior::Custom(_) => None,
    }
}

fn graveyard_target(kind: TargetKind) -> bool {
    matches!(
        kind,
        TargetKind::GraveyardCard
            | TargetKind::GraveyardOrExiledCard
            | TargetKind::PermanentOrGraveyardCard
            | TargetKind::SpellPermanentOrGraveyardCard
    )
}

/// Scores the best harmful target specification in a mode. A mandatory hostile target with
/// no suitable opposing cards or players makes the mode unusable for this comparison.
fn answer_targets(
    effect: &Effect,
    specs: &[TargetSpec],
    source: &Face,
    registered: &[&CardDef],
    seat: Seat,
    other: Seat,
) -> (u16, bool) {
    let mut best = 0;
    for (index, spec) in specs.iter().enumerate() {
        let Ok(index) = u8::try_from(index) else {
            continue;
        };
        if effect.target_tone(SpecIx::new(index), spec.kind) != Some(TargetTone::Harmful) {
            continue;
        }
        let can_target_player = match spec.kind {
            TargetKind::PermanentOrPlayer | TargetKind::PermanentOrOpponent => true,
            TargetKind::Player => match spec.filter {
                Filter::Any => true,
                Filter::Whose(players) => {
                    reads(players) && is_for_without_teams(players, other, seat)
                }
                _ => false,
            },
            _ => false,
        };
        let objects = registered
            .iter()
            .filter(|card| {
                playable_faces(card).any(|target| matches_target(spec, source, target, seat, other))
            })
            .count();
        let count = objects + usize::from(can_target_player);
        let minimum = if spec.optional {
            spec.minimum
        } else {
            spec.count
        };
        if count < usize::from(minimum) {
            return (0, false);
        }
        best = best.max(count as u16);
    }
    (best, true)
}

/// Tests a possible target from its printed characteristics in the relevant zone.
/// Board state, protection granted by another card, and the timing of a spell can
/// change which of these candidates the ability can actually choose.
fn matches_target(
    spec: &TargetSpec,
    source: &Face,
    target: &Face,
    seat: Seat,
    other: Seat,
) -> bool {
    let land = target.types.intersects(Types::LAND);
    let permanent = target.types.intersects(Types::PERMANENT);
    let safe = target
        .keywords
        .intersects(Keywords::SHROUD.union(Keywords::HEXPROOF))
        || target
            .keywords
            .hexproof_from_source(source.keywords.define_colors(source.colors), source.types);
    (spec.kind.spells() && !land && matches_filter(&spec.filter, target, seat, other, Zone::Stack))
        || (spec.kind.allows_permanent()
            && permanent
            && !safe
            && matches_filter(&spec.filter, target, seat, other, Zone::Battlefield))
        || (graveyard_target(spec.kind)
            && matches_filter(&spec.filter, target, seat, other, Zone::Graveyard))
}

fn matches_filter(filter: &Filter, face: &Face, seat: Seat, other: Seat, zone: Zone) -> bool {
    let matches = |filter: &Filter| matches_filter(filter, face, seat, other, zone);
    match filter {
        Filter::Whose(players) | Filter::Owned(players) => {
            reads(players) && is_for_without_teams(players, other, seat)
        }
        Filter::InZone(wanted) => *wanted == zone,
        Filter::Stat {
            value: StatValue::ControllerGraveyardCount,
            ..
        } => false,
        Filter::Not(inner) => !matches(inner),
        Filter::All(filters) => filters.iter().all(matches),
        Filter::AnyOf(filters) => filters.iter().any(matches),
        _ => matches_cast_face(filter, face, other, &Words::NONE, 0),
    }
}

#[allow(
    clippy::disallowed_methods,
    reason = "sideboarding reads printed faces available from hand"
)]
fn playable_faces(card: &CardDef) -> impl Iterator<Item = &'static Face> {
    std::iter::once(card.front()).chain(card.shape.can_cast_back().then(|| card.face(FaceIx::BACK)))
}

/// Estimates the available mana from fixed production on the starting lands. Each land
/// contributes one group of units shared by its available colors. When its alternatives make
/// different amounts, count the lower amount so either alternative can support those units.
fn main_mana(table: &GameTable, seat: Seat) -> ManaUnits {
    let mut mana = ManaUnits::default();
    for card in table.deck::<LargeCardIx>(seat) {
        let products = playable_faces(table.def(card))
            .filter(|face| face.types.intersects(Types::LAND))
            .flat_map(|face| {
                let intrinsic = face.keywords.intrinsic_mana();
                let printed = face.abilities.iter().filter_map(|ability| {
                    let [term] = ability.product() else {
                        return None;
                    };
                    match (term.kinds, term.amount) {
                        (Kinds::Fixed(kinds), Amount::Fixed(units)) if units > 0 => {
                            Some((kinds, u16::from(units)))
                        }
                        _ => None,
                    }
                });
                (intrinsic != 0)
                    .then_some((intrinsic, 1))
                    .into_iter()
                    .chain(printed)
            });
        let (colors, units) = products.fold((0, u16::MAX), |(colors, units), (kinds, amount)| {
            (colors | kinds, units.min(amount))
        });
        if colors != 0 {
            mana.add(colors, units);
        }
    }
    mana
}
