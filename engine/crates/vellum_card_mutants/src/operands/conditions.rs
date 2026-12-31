//! Neighbouring values of [`Condition`]s: negation and inner operand mutations.

use vellum_card::{CastingKind, Colors, Condition, Players, Subtype, Zone};

use super::super::targets::{self, Scope};
use super::super::{Neighbours, here, leak, leak_slice, noted};

mod attacked;
mod history;
mod parts;

use history::{attacked_with_at_least_parts, history_parts};
use parts::{
    any_was_controlled_by_parts, compare_parts, compound_parts, is_parts, object_condition,
    player_condition, was_controlled_by_parts,
};

/// Negation and one-at-a-time inner operand substitutions for `condition`, keeping and
/// counting only candidates that satisfy `valid`.
pub(in super::super) fn conditions_matching(
    condition: Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let mut out = Vec::new();
    if !matches!(condition, Condition::Not(_)) {
        let negated = Condition::Not(leak(condition));
        if valid(negated) {
            out.push(("condition negated".to_owned(), negated));
        }
    }
    out.extend(parts_with(condition, &|c| c, valid));
    here("Condition", &condition, out)
}

fn build_compound(parts: Vec<Condition>, any: bool) -> Condition {
    match parts.as_slice() {
        [one] => *one,
        _ if any => Condition::Any(leak_slice(parts)),
        _ => Condition::All(leak_slice(parts)),
    }
}

#[allow(clippy::too_many_lines, reason = "one arm per condition")]
fn parts_with(
    condition: Condition,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    match condition {
        Condition::Not(inner) => not_parts(inner, rebuild, valid),
        Condition::All(parts) => compound_parts(parts, false, rebuild, valid),
        Condition::Any(parts) => compound_parts(parts, true, rebuild, valid),
        Condition::Compare(left, cmp, right) => compare_parts(left, cmp, right, rebuild, valid),
        Condition::Is(which, filter) => is_parts(which, filter, rebuild, valid),
        Condition::ExiledMatching(filter) => {
            targets::filters_matching(filter, Scope::Battlefield, &|f| {
                valid(rebuild(Condition::ExiledMatching(f)))
            })
            .into_iter()
            .map(|(name, f)| (name, Condition::ExiledMatching(f)))
            .collect()
        }
        // Read of the permanent and not of the card behind it, which a face-down one always
        // passes as a creature; and other kinds of card.
        Condition::CardIs(which, filter) => {
            let mut out = is_parts(
                which,
                filter,
                &|c| {
                    let Condition::Is(o, f) = c else {
                        return rebuild(c);
                    };
                    rebuild(Condition::CardIs(o, f))
                },
                valid,
            );
            for (_, c) in &mut out {
                if let Condition::Is(o, f) = *c {
                    *c = Condition::CardIs(o, f);
                }
            }
            let permanent = Condition::Is(which, filter);
            if valid(rebuild(permanent)) {
                out.push(("the permanent, not its card".to_owned(), permanent));
            }
            out
        }
        Condition::EnteredThisTurn(which) => {
            object_condition(which, Condition::EnteredThisTurn, rebuild, valid)
        }
        Condition::StrictlyGreatestPower(which) => {
            object_condition(which, Condition::StrictlyGreatestPower, rebuild, valid)
        }
        Condition::FirstCountersThisTurn(which) => {
            object_condition(which, Condition::FirstCountersThisTurn, rebuild, valid)
        }
        Condition::ReceivedCounterThisTurn(o) if valid(rebuild(Condition::EnteredThisTurn(o))) => {
            vec![("entered".to_owned(), Condition::EnteredThisTurn(o))]
        }
        Condition::FirstTimeTappedThisTurn(which) => {
            object_condition(which, Condition::FirstTimeTappedThisTurn, rebuild, valid)
        }
        Condition::FirstCountersOfKindThisTurn(which, kind) => {
            let mut out = object_condition(
                which,
                |o| Condition::FirstCountersOfKindThisTurn(o, kind),
                rebuild,
                valid,
            );
            let any = Condition::FirstCountersThisTurn(which);
            if valid(rebuild(any)) {
                out.push(("counters of any kind".to_owned(), any));
            }
            out
        }
        Condition::PutCounterThisTurn(who, which, kind) => {
            let other = if who == Players::You {
                Players::EachOpponent
            } else {
                Players::You
            };
            let changed = Condition::PutCounterThisTurn(other, which, kind);
            let ok = valid(rebuild(changed));
            ok.then(|| (format!("put by {other:?}"), changed))
                .into_iter()
                .collect()
        }
        Condition::WasCastWith(which, kind) => {
            let mut out =
                object_condition(which, |o| Condition::WasCastWith(o, kind), rebuild, valid);
            let other = if kind == CastingKind::Dash {
                CastingKind::Warp
            } else {
                CastingKind::Dash
            };
            let changed = Condition::WasCastWith(which, other);
            if valid(rebuild(changed)) {
                out.push((format!("cast for {other:?}"), changed));
            }
            out
        }
        Condition::Token(which) => object_condition(which, Condition::Token, rebuild, valid),
        Condition::StartedTurnUntapped(which) => {
            let mut out = object_condition(which, Condition::StartedTurnUntapped, rebuild, valid);
            // What is untapped now was untapped by the untap step, whatever it was before.
            let now = Condition::OnBattlefield(which);
            if valid(rebuild(now)) {
                out.push(("whether or not it was untapped".to_owned(), now));
            }
            out
        }
        Condition::OnBattlefield(which) => {
            object_condition(which, Condition::OnBattlefield, rebuild, valid)
        }
        Condition::Cast(which) => object_condition(which, Condition::Cast, rebuild, valid),
        Condition::CastFrom(which, zone) => {
            object_condition(which, |o| Condition::CastFrom(o, zone), rebuild, valid)
        }
        Condition::EnteredOrCastFromYour(zone) => {
            let other = if zone == Zone::Hand {
                Zone::Graveyard
            } else {
                Zone::Hand
            };
            let changed = Condition::EnteredOrCastFromYour(other);
            let ok = valid(rebuild(changed));
            ok.then(|| (format!("from {other:?}"), changed))
                .into_iter()
                .collect()
        }
        // The permanent is gone by the time the effect reads it, so only its filter could change.
        // "If it wasn't cast" and "if another player spent mana to cast it" have no operand to change.
        Condition::UnattachedFrom(_)
        | Condition::ReturnedLandHadNonbasicType
        | Condition::AnotherPlayerSpentManaToCast
        | Condition::EnteredUncast => Vec::new(),
        Condition::YouDiscarded(which) => {
            object_condition(which, Condition::YouDiscarded, rebuild, valid)
        }
        Condition::HasGranted { object, ability } => object_condition(
            object,
            |object| Condition::HasGranted { object, ability },
            rebuild,
            valid,
        ),
        Condition::Monstrous(which) => {
            object_condition(which, Condition::Monstrous, rebuild, valid)
        }
        Condition::AttackingBattle(which) => {
            object_condition(which, Condition::AttackingBattle, rebuild, valid)
        }
        Condition::AttackingAlone(which) => {
            object_condition(which, Condition::AttackingAlone, rebuild, valid)
        }
        Condition::AttackingThatPlayerAlone(which) => {
            object_condition(which, Condition::AttackingThatPlayerAlone, rebuild, valid)
        }
        Condition::FoughtAlone(which) => {
            object_condition(which, Condition::FoughtAlone, rebuild, valid)
        }
        Condition::Sacrificed(which) => {
            object_condition(which, Condition::Sacrificed, rebuild, valid)
        }
        Condition::AttackedOrBlockedThisCombat(which) => object_condition(
            which,
            Condition::AttackedOrBlockedThisCombat,
            rebuild,
            valid,
        ),
        Condition::HadToAttackThisCombat(which) => {
            object_condition(which, Condition::HadToAttackThisCombat, rebuild, valid)
        }
        // One attacker more or less.
        Condition::AttackedAlongside(which, least) => {
            let wrap = |o| Condition::AttackedAlongside(o, least);
            let mut out = object_condition(which, wrap, rebuild, valid);
            for n in [least.checked_sub(1), least.checked_add(1)]
                .into_iter()
                .flatten()
            {
                let changed = Condition::AttackedAlongside(which, n);
                if valid(rebuild(changed)) {
                    out.push((format!("alongside {n}"), changed));
                }
            }
            out
        }
        Condition::AttackedBattleThisTurn(which) => {
            object_condition(which, Condition::AttackedBattleThisTurn, rebuild, valid)
        }
        Condition::DealtCombatDamageToCreatureThisTurn(which) => object_condition(
            which,
            Condition::DealtCombatDamageToCreatureThisTurn,
            rebuild,
            valid,
        ),
        Condition::FoughtThisTurn(which) => {
            object_condition(which, Condition::FoughtThisTurn, rebuild, valid)
        }
        Condition::ReceivedExcessThisTurn(which) => {
            object_condition(which, Condition::ReceivedExcessThisTurn, rebuild, valid)
        }
        Condition::DamagedAnotherCreatureThisTurn(which) => object_condition(
            which,
            Condition::DamagedAnotherCreatureThisTurn,
            rebuild,
            valid,
        ),
        Condition::Renowned(which) => object_condition(which, Condition::Renowned, rebuild, valid),
        Condition::ColoredManaSymbolsAtLeast(which, least) => {
            [least.checked_sub(1), Some(least + 1)]
                .into_iter()
                .flatten()
                .map(|n| (n, Condition::ColoredManaSymbolsAtLeast(which, n)))
                .filter(|&(_, changed)| valid(rebuild(changed)))
                .map(|(n, changed)| (format!("at least {n} colored symbols"), changed))
                .collect()
        }
        Condition::TargetsControlledCommander(which) => {
            object_condition(which, Condition::TargetsControlledCommander, rebuild, valid)
        }
        Condition::WouldDestroy { spell, objects } => {
            let of = |spell| Condition::WouldDestroy { spell, objects };
            let mut out = object_condition(spell, of, rebuild, valid);
            let destroying = |objects| Condition::WouldDestroy { spell, objects };
            out.extend(object_condition(objects, destroying, rebuild, valid));
            out
        }
        Condition::ControlsNoneOf(which) => {
            object_condition(which, Condition::ControlsNoneOf, rebuild, valid)
        }
        Condition::HasSingleTarget(which) => {
            object_condition(which, Condition::HasSingleTarget, rebuild, valid)
        }
        Condition::Paired(which) => object_condition(which, Condition::Paired, rebuild, valid),
        Condition::PairedWithSoulbond(which) => {
            let mut near = object_condition(which, Condition::PairedWithSoulbond, rebuild, valid);
            if valid(rebuild(Condition::Paired(which))) {
                near.push(("with any creature".to_owned(), Condition::Paired(which)));
            }
            near
        }
        Condition::ShareNameAtLeast { among, count } => {
            [count.checked_sub(1), count.checked_add(1)]
                .into_iter()
                .flatten()
                .map(|n| (n, Condition::ShareNameAtLeast { among, count: n }))
                .filter(|&(_, changed)| valid(rebuild(changed)))
                .map(|(n, changed)| (format!("at least {n} with a common name"), changed))
                .collect()
        }
        Condition::ShareCardType(which) => {
            object_condition(which, Condition::ShareCardType, rebuild, valid)
        }
        // "Two of them share a card type" is its neighbour, as is the same of other objects.
        Condition::AllShareCardType(which) => {
            let mut near = object_condition(which, Condition::AllShareCardType, rebuild, valid);
            near.push(("two share".to_owned(), Condition::ShareCardType(which)));
            near
        }
        Condition::ShareColor(which) => {
            object_condition(which, Condition::ShareColor, rebuild, valid)
        }
        Condition::SameColors(which) => {
            object_condition(which, Condition::SameColors, rebuild, valid)
        }
        Condition::HasChosenName(which) => {
            object_condition(which, Condition::HasChosenName, rebuild, valid)
        }
        Condition::AnyWasControlledBy(which, who) => {
            any_was_controlled_by_parts(which, who, rebuild, valid)
        }
        Condition::WasControlledBy(which, who) => {
            was_controlled_by_parts(which, who, rebuild, valid)
        }
        Condition::RemovedLoyaltyAtLeast(count) => {
            super::libraries::removed_loyalty(count, &|c| valid(rebuild(c)))
        }
        Condition::ActivationSpentFrom(from) => {
            let other = if from == Subtype::Clue {
                Subtype::Treasure
            } else {
                Subtype::Clue
            };
            let changed = Condition::ActivationSpentFrom(other);
            if valid(rebuild(changed)) {
                vec![(format!("mana from {}", other.name()), changed)]
            } else {
                Vec::new()
            }
        }
        Condition::SpentSnowMana | Condition::SpentSnowManaOfSpellsColor => {
            let other = Condition::Not(if condition == Condition::SpentSnowMana {
                &Condition::SpentSnowMana
            } else {
                &Condition::SpentSnowManaOfSpellsColor
            });
            if valid(rebuild(other)) {
                vec![("snow mana not spent".to_owned(), other)]
            } else {
                Vec::new()
            }
        }
        Condition::MeldPair(partner) => {
            targets::filters_matching(partner, Scope::Battlefield, &|f| {
                valid(rebuild(Condition::MeldPair(f)))
            })
            .into_iter()
            .map(|(name, f)| (name, Condition::MeldPair(f)))
            .collect()
        }
        _ => player_condition_parts(condition, rebuild, valid),
    }
}

#[allow(clippy::too_many_lines, reason = "one arm per condition")]
fn player_condition_parts(
    condition: Condition,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    match condition {
        Condition::During {
            turn: Some(who),
            point,
        } => player_condition(
            who,
            |p| Condition::During {
                turn: Some(p),
                point,
            },
            rebuild,
            valid,
        ),
        Condition::HadNoCardsInHandAtTurnStart(who) => {
            player_condition(who, Condition::HadNoCardsInHandAtTurnStart, rebuild, valid)
        }
        Condition::BeganAsMonarch(who) => {
            player_condition(who, Condition::BeganAsMonarch, rebuild, valid)
        }
        Condition::PlayerCastSameNameThisTurn(who, objects) => player_condition(
            who,
            |who| Condition::PlayerCastSameNameThisTurn(who, objects),
            rebuild,
            valid,
        ),
        Condition::DrewInDrawStep(who) => {
            player_condition(who, Condition::DrewInDrawStep, rebuild, valid)
        }
        // "If it's the first combat phase of the turn" read as every one.
        Condition::FirstOfTurn(step) => {
            let point = if step == vellum_card::TurnStep::BeginningOfCombat {
                vellum_card::TurnPoint::Phase(vellum_card::TurnPhase::Combat)
            } else {
                vellum_card::TurnPoint::Step(step)
            };
            let every = Condition::During { turn: None, point };
            vec![("not only the first".to_owned(), every)]
        }
        Condition::BentAll(who) => player_condition(who, Condition::BentAll, rebuild, valid),
        Condition::FaceDownPlay(who) => {
            player_condition(who, Condition::FaceDownPlay, rebuild, valid)
        }
        Condition::DealtExcessDamage(who) => {
            player_condition(who, Condition::DealtExcessDamage, rebuild, valid)
        }
        // One time fewer, or one more.
        Condition::ActivatedAtLeastThisTurn(n) => [n.checked_sub(1), n.checked_add(1)]
            .into_iter()
            .flatten()
            .map(|n| {
                (
                    format!("{n} or more"),
                    Condition::ActivatedAtLeastThisTurn(n),
                )
            })
            .collect(),
        Condition::CycledThisNameAtLeast(n) => [n.checked_sub(1), n.checked_add(1)]
            .into_iter()
            .flatten()
            .map(|n| (format!("{n} or more"), Condition::CycledThisNameAtLeast(n)))
            .collect(),
        Condition::OneSourceDealtAtLeast(n) => [n.checked_sub(1), n.checked_add(1)]
            .into_iter()
            .flatten()
            .map(|n| (format!("{n} or more"), Condition::OneSourceDealtAtLeast(n)))
            .collect(),
        // The first spell with the name is enough.
        Condition::CastAnotherOfThisName => vec![(
            "not cast another".to_owned(),
            Condition::Not(&Condition::CastAnotherOfThisName),
        )],
        // A spell of another kind.
        Condition::CastAnother(filter) => history_parts(
            Players::You,
            filter,
            |_, filter| Condition::CastAnother(filter),
            Scope::Stack,
            rebuild,
            valid,
        )
        .into_iter()
        .filter(|&(_, other)| other != condition)
        .collect(),
        Condition::PowerBecameThisWay(n) => [n.checked_sub(1), n.checked_add(1)]
            .into_iter()
            .flatten()
            .map(|n| (n.to_string(), Condition::PowerBecameThisWay(n)))
            .collect(),
        Condition::StartingDeckAtLeast(n) => [n.checked_sub(1), n.checked_add(1)]
            .into_iter()
            .flatten()
            .map(|n| (n.to_string(), Condition::StartingDeckAtLeast(n)))
            .collect(),
        Condition::BeenAttackedThisStep(_)
        | Condition::AttackedPlayerThisTurn { .. }
        | Condition::AttackedPlayerThisTurnWith { .. }
        | Condition::AttackedYouLastTurn(_)
        | Condition::AttackedYouThisCombat(_)
        | Condition::HigherLifeThanAnotherOpponent(_) => attacked::of(condition, rebuild, valid),
        Condition::TurnOf(who) => player_condition(who, Condition::TurnOf, rebuild, valid),
        Condition::StartingPlayer(who) => {
            player_condition(who, Condition::StartingPlayer, rebuild, valid)
        }
        Condition::IsPlayer(who, among) => {
            let mut out = player_condition(who, |p| Condition::IsPlayer(p, among), rebuild, valid);
            let whom = |p| Condition::IsPlayer(who, p);
            out.extend(player_condition(among, whom, rebuild, valid));
            out
        }
        Condition::Holds(who, designation) => {
            player_condition(who, |p| Condition::Holds(p, designation), rebuild, valid)
        }
        Condition::RingTempted {
            players: who,
            at_least,
        } => player_condition(
            who,
            |p| Condition::RingTempted {
                players: p,
                at_least,
            },
            rebuild,
            valid,
        ),
        Condition::TurnsBegun(who, comparison, n) => player_condition(
            who,
            |p| Condition::TurnsBegun(p, comparison, n),
            rebuild,
            valid,
        ),
        Condition::BegunExtraTurnThisGame(who) => {
            player_condition(who, Condition::BegunExtraTurnThisGame, rebuild, valid)
        }
        Condition::CompletedDungeon(who) => {
            player_condition(who, Condition::CompletedDungeon, rebuild, valid)
        }
        Condition::CompletedDungeonNamed(who, name) => player_condition(
            who,
            |p| Condition::CompletedDungeonNamed(p, name),
            rebuild,
            valid,
        ),
        // The next of the five colors.
        Condition::MostCommonColor(color) => {
            let at = Colors::EACH.iter().position(|&each| each == color);
            let next = Colors::EACH[at.map_or(0, |at| (at + 1) % Colors::EACH.len())];
            let other = Condition::MostCommonColor(next);
            if valid(rebuild(other)) {
                vec![(format!("most common color {next:?}"), other)]
            } else {
                Vec::new()
            }
        }
        Condition::CastSpellOfColor(who, colors) => player_condition(
            who,
            |p| Condition::CastSpellOfColor(p, colors),
            rebuild,
            valid,
        ),
        Condition::CastSpellThisTurn(who, filter) => history_parts(
            who,
            filter,
            Condition::CastSpellThisTurn,
            Scope::Stack,
            rebuild,
            valid,
        ),
        Condition::AttackedWith(who, filter) | Condition::AttackedWithThisCombat(who, filter) => {
            let build = if matches!(condition, Condition::AttackedWith(..)) {
                Condition::AttackedWith
            } else {
                Condition::AttackedWithThisCombat
            };
            history_parts(who, filter, build, Scope::Battlefield, rebuild, valid)
        }
        Condition::AttackedWithAtLeast(who, filter, least) => {
            attacked_with_at_least_parts(who, filter, least, rebuild, valid)
        }
        Condition::PutCounterOnThisTurn(who, filter) => history_parts(
            who,
            filter,
            Condition::PutCounterOnThisTurn,
            Scope::Battlefield,
            rebuild,
            valid,
        ),
        // Another player's attack, or one point of power more or less.
        Condition::AttackedWithThis(who) => {
            let any = Condition::AttackedWith(who, &vellum_card::Filter::Any);
            let other = if who == Players::You {
                Players::EachOpponent
            } else {
                Players::You
            };
            [
                ("attacked with any creature".to_owned(), any),
                (
                    format!("attacked by {other:?}"),
                    Condition::AttackedWithThis(other),
                ),
            ]
            .into_iter()
            .filter(|&(_, changed)| valid(rebuild(changed)))
            .collect()
        }
        Condition::AttackedWithTotalPower(who, least) => {
            let whose = |p| Condition::AttackedWithTotalPower(p, least);
            let mut out = player_condition(who, whose, rebuild, valid);
            for n in [least.checked_sub(1), least.checked_add(1)]
                .into_iter()
                .flatten()
            {
                let changed = Condition::AttackedWithTotalPower(who, n);
                if valid(rebuild(changed)) {
                    out.push((format!("total power {n}"), changed));
                }
            }
            out
        }
        Condition::DealtCombatDamageBy { players, sources } => history_parts(
            players,
            sources,
            |players, sources| Condition::DealtCombatDamageBy { players, sources },
            Scope::Battlefield,
            rebuild,
            valid,
        ),
        Condition::DealtCombatDamageByThis(who) => {
            player_condition(who, Condition::DealtCombatDamageByThis, rebuild, valid)
        }
        Condition::DealtCombatDamageWith { players, sources } => history_parts(
            players,
            sources,
            |players, sources| Condition::DealtCombatDamageWith { players, sources },
            Scope::Battlefield,
            rebuild,
            valid,
        ),
        // One trigger however many counters the instruction before put.
        Condition::DidEach if valid(rebuild(Condition::Did)) => {
            vec![("once".to_owned(), Condition::Did)]
        }
        // Damage dealt by the instruction before alone, as "if you do" reads it.
        Condition::DealtDamageToPlayer if valid(rebuild(Condition::Did)) => {
            vec![(
                "damage by the instruction before".to_owned(),
                Condition::Did,
            )]
        }
        Condition::SacrificedThisTurn(who, filter) => history_parts(
            who,
            filter,
            Condition::SacrificedThisTurn,
            Scope::Battlefield,
            rebuild,
            valid,
        ),
        Condition::CrewedThisTurnBy(filter) => history_parts(
            vellum_card::Players::EachPlayer,
            filter,
            |_, filter| Condition::CrewedThisTurnBy(filter),
            Scope::Battlefield,
            rebuild,
            valid,
        )
        .into_iter()
        .filter(|&(_, other)| other != condition)
        .collect(),
        Condition::EnteredThisTurnUnder {
            players: who,
            filter,
            another,
        } => {
            let mut out = history_parts(
                who,
                filter,
                |players, filter| Condition::EnteredThisTurnUnder {
                    players,
                    filter,
                    another,
                },
                Scope::Battlefield,
                rebuild,
                valid,
            );
            let flipped = Condition::EnteredThisTurnUnder {
                players: who,
                filter,
                another: !another,
            };
            if valid(rebuild(flipped)) {
                out.push(("another flipped".to_owned(), flipped));
            }
            out
        }
        Condition::EnteredLastTurnUnder {
            players: who,
            filter,
            another,
        } => {
            let entered = |players, filter, another| Condition::EnteredLastTurnUnder {
                players,
                filter,
                another,
            };
            let mut out = history_parts(
                who,
                filter,
                |players, filter| entered(players, filter, another),
                Scope::Battlefield,
                rebuild,
                valid,
            );
            let this_turn = Condition::EnteredThisTurnUnder {
                players: who,
                filter,
                another,
            };
            for (name, changed) in [
                ("another flipped", entered(who, filter, !another)),
                ("this turn", this_turn),
            ] {
                if valid(rebuild(changed)) {
                    out.push((name.to_owned(), changed));
                }
            }
            out
        }
        Condition::AsCast(inner) => {
            let mut out = Vec::new();
            // Asked as the spell resolves, not as it was cast.
            if valid(rebuild(*inner)) {
                out.push(("asked later".to_owned(), *inner));
            }
            let inner_rebuild = |c: Condition| rebuild(Condition::AsCast(leak(c)));
            let changed = parts_with(*inner, &inner_rebuild, valid);
            out.extend(
                changed
                    .into_iter()
                    .map(|(name, c)| (format!("as cast {name}"), Condition::AsCast(leak(c)))),
            );
            out
        }
        Condition::FirstCastThisTurn {
            filters,
            besides_this,
        } => {
            let mut out = Vec::new();
            let flipped = Condition::FirstCastThisTurn {
                filters,
                besides_this: !besides_this,
            };
            if valid(rebuild(flipped)) {
                out.push(("besides this flipped".to_owned(), flipped));
            }
            for dropped in 0..filters.len() {
                let mut fewer = filters.to_vec();
                fewer.remove(dropped);
                let without = Condition::FirstCastThisTurn {
                    filters: leak_slice(fewer),
                    besides_this,
                };
                if valid(rebuild(without)) {
                    out.push((format!("first cast kind {dropped} dropped"), without));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

fn not_parts(
    inner: &'static Condition,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let mut out = Vec::new();
    let dropped = valid(rebuild(*inner));
    if dropped {
        out.push(("condition negated".to_owned(), *inner));
    }
    let inner_rebuild = |c: Condition| rebuild(Condition::Not(leak(c)));
    let inner_found = parts_with(*inner, &inner_rebuild, valid);
    noted("Condition", inner, inner_found.len() + usize::from(dropped));
    for (name, changed) in inner_found {
        out.push((format!("not {name}"), Condition::Not(leak(changed))));
    }
    out
}
