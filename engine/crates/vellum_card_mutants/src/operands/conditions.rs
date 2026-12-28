//! Neighbouring values of [`Condition`]s: negation and inner operand mutations.

use vellum_card::{
    Amount, CastingKind, Comparison, Condition, Filter, Objects, Players, Subtype, Zone,
};

use super::super::targets::{self, Scope};
use super::super::{Neighbours, here, leak, leak_slice, noted};
use super::{amounts_matching, chooser_matching, objects_matching};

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
        Condition::FirstCountersThisTurn(which) => {
            object_condition(which, Condition::FirstCountersThisTurn, rebuild, valid)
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
        Condition::UnattachedFrom(_) => Vec::new(),
        Condition::YouDiscarded(which) => {
            object_condition(which, Condition::YouDiscarded, rebuild, valid)
        }
        Condition::Monstrous(which) => {
            object_condition(which, Condition::Monstrous, rebuild, valid)
        }
        Condition::AttackingBattle(which) => {
            object_condition(which, Condition::AttackingBattle, rebuild, valid)
        }
        Condition::AttackingAlone(which) => {
            object_condition(which, Condition::AttackingAlone, rebuild, valid)
        }
        Condition::AttackedOrBlockedThisCombat(which) => object_condition(
            which,
            Condition::AttackedOrBlockedThisCombat,
            rebuild,
            valid,
        ),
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
        Condition::BeenAttackedThisStep(who) => {
            player_condition(who, Condition::BeenAttackedThisStep, rebuild, valid)
        }
        // Another attacker, another player attacked, or the attack the other way round.
        Condition::AttackedPlayerThisTurn { attacker, defender } => {
            let who = |attacker| Condition::AttackedPlayerThisTurn { attacker, defender };
            let whom = |defender| Condition::AttackedPlayerThisTurn { attacker, defender };
            let mut out = player_condition(attacker, who, rebuild, valid);
            out.extend(player_condition(defender, whom, rebuild, valid));
            out
        }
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

fn compound_parts(
    parts: &'static [Condition],
    any: bool,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let mut out = Vec::new();
    for (i, &part) in parts.iter().enumerate() {
        // BeenAttackedThisStep already requires the declare attackers step. Dropping
        // the time restriction would leave the same legal casts, so negate it instead.
        let implied =
            !any && matches!(
                part,
                Condition::During {
                    turn: None,
                    point: vellum_card::TurnPoint::Step(vellum_card::TurnStep::DeclareAttackers),
                }
            ) && parts
                .iter()
                .any(|c| matches!(c, Condition::BeenAttackedThisStep(_)));
        let dropped = if parts.len() > 1 && !implied {
            let mut rest = parts.to_vec();
            rest.remove(i);
            let candidate = build_compound(rest, any);
            valid(rebuild(candidate)).then_some((format!("drop condition {i}"), candidate))
        } else {
            None
        };
        let inner_rebuild = |changed: Condition| {
            let mut changed_parts = parts.to_vec();
            changed_parts[i] = changed;
            rebuild(build_compound(changed_parts, any))
        };
        let mut inner = parts_with(part, &inner_rebuild, valid);
        if dropped.is_none() && inner.is_empty() && !matches!(part, Condition::Not(_)) {
            let negated = Condition::Not(leak(part));
            if valid(inner_rebuild(negated)) {
                inner.push(("condition negated".to_owned(), negated));
            }
        }
        noted(
            "Condition",
            &part,
            inner.len() + usize::from(dropped.is_some()),
        );
        if let Some(item) = dropped {
            out.push(item);
        }
        for (name, changed) in inner {
            let mut changed_parts = parts.to_vec();
            changed_parts[i] = changed;
            out.push((
                format!("condition {i} {name}"),
                build_compound(changed_parts, any),
            ));
        }
    }
    out
}

fn compare_parts(
    left: Amount,
    cmp: Comparison,
    right: Amount,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let mut out: Neighbours<Condition> =
        amounts_matching(left, &|a| valid(rebuild(Condition::Compare(a, cmp, right))))
            .into_iter()
            .map(|(name, a)| (name, Condition::Compare(a, cmp, right)))
            .collect();
    // A prime-number test reads no right amount.
    if cmp == Comparison::Prime {
        return out;
    }
    if let (Amount::Tally(_, tally, span), Amount::Fixed(n)) = (left, right)
        && tally.is_flag()
        && let Some(flag) = tally.reads_flag(span, cmp, i64::from(n))
    {
        let (flipped_cmp, flipped_n) = if flag {
            (Comparison::Equal, 0)
        } else {
            (Comparison::AtLeast, 1)
        };
        let flipped = Condition::Compare(left, flipped_cmp, Amount::Fixed(flipped_n));
        let ok = valid(rebuild(flipped));
        noted("Amount", &right, usize::from(ok));
        if ok {
            out.push((format!("flag {}", !flag), flipped));
        }
        return out;
    }
    out.extend(
        amounts_matching(right, &|a| valid(rebuild(Condition::Compare(left, cmp, a))))
            .into_iter()
            .map(|(name, a)| (name, Condition::Compare(left, cmp, a))),
    );
    out
}

fn is_parts(
    which: Objects,
    filter: Filter,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let scope = match which {
        Objects::Target(spec) => targets::targets()
            .get(spec.index())
            .map_or(Scope::Battlefield, |t| Scope::Target(t.kind)),
        _ => Scope::Battlefield,
    };
    let mut out: Neighbours<Condition> =
        targets::filters_matching(filter, scope, &|f| valid(rebuild(Condition::Is(which, f))))
            .into_iter()
            .map(|(name, f)| (name, Condition::Is(which, f)))
            .collect();
    out.extend(
        objects_matching(which, &|o| valid(rebuild(Condition::Is(o, filter))))
            .into_iter()
            .map(|(name, o)| (name, Condition::Is(o, filter))),
    );
    out
}

/// The neighbours of "[who] cast a spell [filter] this turn" and "[who] attacked with a
/// [filter] this turn", which `condition` builds: its players and its filter, whose objects are
/// in `scope`.
fn history_parts(
    who: Players,
    filter: &'static Filter,
    condition: impl Fn(Players, &'static Filter) -> Condition,
    scope: Scope,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let players = |p| condition(p, filter);
    let spell = |f| condition(who, leak(f));
    let mut out = player_condition(who, players, rebuild, valid);
    out.extend(
        targets::filters_matching(*filter, scope, &|f| valid(rebuild(spell(f))))
            .into_iter()
            .map(|(name, f)| (name, spell(f))),
    );
    out
}

fn was_controlled_by_parts(
    which: Objects,
    who: &'static Players,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let mut out: Neighbours<Condition> = objects_matching(which, &|o| {
        valid(rebuild(Condition::WasControlledBy(o, who)))
    })
    .into_iter()
    .map(|(name, o)| (name, Condition::WasControlledBy(o, who)))
    .collect();
    out.extend(
        chooser_matching(*who, &|p| {
            valid(rebuild(Condition::WasControlledBy(which, leak(p))))
        })
        .into_iter()
        .map(|(name, p)| (name, Condition::WasControlledBy(which, leak(p)))),
    );
    out
}

fn any_was_controlled_by_parts(
    which: Objects,
    who: &Players,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let each = Condition::WasControlledBy(which, leak(*who));
    let mut out: Neighbours<Condition> = chooser_matching(*who, &|p| {
        valid(rebuild(Condition::AnyWasControlledBy(which, leak(p))))
    })
    .into_iter()
    .map(|(name, p)| (name, Condition::AnyWasControlledBy(which, leak(p))))
    .collect();
    if valid(rebuild(each)) {
        out.push(("each of them, not any".to_owned(), each));
    }
    out
}

fn object_condition(
    which: Objects,
    wrap: impl Fn(Objects) -> Condition,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    objects_matching(which, &|o| valid(rebuild(wrap(o))))
        .into_iter()
        .map(|(name, o)| (name, wrap(o)))
        .collect()
}

fn player_condition(
    who: Players,
    wrap: impl Fn(Players) -> Condition,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    chooser_matching(who, &|p| valid(rebuild(wrap(p))))
        .into_iter()
        .map(|(name, p)| (name, wrap(p)))
        .collect()
}
