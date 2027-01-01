//! Neighbouring values of damage and prevention instructions.

use vellum_card::{
    AbilityIx, Amount, Colors, CounterEffect, DamageInstruction, DamageMatch, Duration, Effect,
    Filter, Follow, Objects, Players, PreventSide, Prevention, Recipients, RedirectedAmount,
    Rewrite,
};

use super::super::super::operands::{self, conditions_matching, objects_in, recipient_players};
use super::super::super::targets::{Scope, filters_matching};
use super::super::super::{leak, leak_slice};
use super::super::accepted;
use super::{Kind, Neighbours, amounts, objects_of, player_count, players};

/// The neighbours of an [`DamageInstruction::DealDamageToPlayerOrPlaneswalker`]: another player and amount.
pub(super) fn or_walker(
    player: Players,
    amount: Amount,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |player, amount| {
        Effect::Damage(DamageInstruction::DealDamageToPlayerOrPlaneswalker { player, amount })
    };
    player_count(player, amount, build, add);
}

pub(super) fn dealing(to: Recipients, amount: Amount, add: &mut impl FnMut(Kind, String, Effect)) {
    if let Amount::Divided { spec, total } = amount {
        // The distribution and both recipients must name the same spec.
        // Changing just one reference fails the divided-target check.
        if let Recipients::Both(player, _) = to {
            operands::fixed_player(player);
        }
        if let Recipients::Both(_, objects) | Recipients::Permanents(objects) = to {
            operands::fixed_object(objects);
        }
        let (full, more) = match total {
            vellum_card::DividedTotal::Fixed(n) => (Amount::Fixed(n), Amount::Fixed(n + 1)),
            vellum_card::DividedTotal::X => (Amount::X, Amount::Plus(1, &Amount::X)),
            vellum_card::DividedTotal::Carried => {
                (Amount::Carried, Amount::Plus(1, &Amount::Carried))
            }
            vellum_card::DividedTotal::Of(amount) | vellum_card::DividedTotal::UpTo(amount) => {
                (*amount, Amount::Plus(1, amount))
            }
        };
        let to = match super::super::super::targets::targets()
            .get(spec.index())
            .map(|t| t.kind)
        {
            Some(vellum_card::TargetKind::Permanent) => {
                Recipients::Permanents(vellum_card::Objects::Target(spec))
            }
            Some(vellum_card::TargetKind::Player) => Recipients::Players(Players::Target(spec)),
            _ => Recipients::target(spec),
        };
        let all_each = Effect::DealDamage { to, amount: full };
        add(
            Kind::DamageRecipients,
            "all damage to each target".to_owned(),
            all_each,
        );
        let more_each = Effect::DealDamage { to, amount: more };
        let count = usize::from(accepted(more_each));
        super::super::super::noted("Amount", &amount, count);
        add(Kind::Amount, format!("{more:?} to each target"), more_each);
        return;
    }
    for (name, to) in recipients(to, operands::recipients, |to| Effect::DealDamage {
        to,
        amount,
    }) {
        add(
            Kind::DamageRecipients,
            name,
            Effect::DealDamage { to, amount },
        );
    }
    for (name, amount) in amounts(amount) {
        add(Kind::Amount, name, Effect::DealDamage { to, amount });
    }
}

/// The preventions a near miss of `prevention` would say, each with its name.
fn near_preventions(prevention: Prevention) -> Vec<(String, Prevention)> {
    match prevention {
        Prevention::AllFrom(_)
        | Prevention::AllFromSources
        | Prevention::AllFromAnySource
        | Prevention::AllFromOthersToYouAndYours
        | Prevention::NextTimeFromSources
        | Prevention::NextTimeThisCombat => Vec::new(),
        // For this turn only is the near miss.
        Prevention::All => vec![("the next time".to_owned(), Prevention::NextTime)],
        Prevention::AllThisCombat
        | Prevention::AllUntilYourNextTurn
        | Prevention::AllWhileSourceRemains => {
            vec![("this turn".to_owned(), Prevention::All)]
        }
        // Whatever causes it.
        Prevention::CausedByTargeting => vec![("all damage".to_owned(), Prevention::All)],
        // Nothing follows.
        Prevention::AllThen(_) => vec![("prevented alone".to_owned(), Prevention::All)],
        Prevention::NextTimeThen(_) => {
            // One shield still covers all of them, and no source is of no color.
            let nothing = Follow::GainLifeFromColors(Colors::NONE);
            vec![(
                "prevented alone".to_owned(),
                Prevention::NextTimeThen(nothing),
            )]
        }
        // Nothing is dealt back.
        Prevention::NextTimeDealtBack => vec![("prevented alone".to_owned(), Prevention::NextTime)],
        // Nothing is dealt back, or it is whatever the source is, or for other sources.
        Prevention::NextTimeDealtBackIf(source) => [
            ("prevented alone".to_owned(), Prevention::NextTime),
            (
                "dealt back by any source".to_owned(),
                Prevention::NextTimeDealtBack,
            ),
        ]
        .into_iter()
        .chain(
            filters_matching(*source, Scope::Battlefield, &|_| true)
                .into_iter()
                .map(|(name, source)| (name, Prevention::NextTimeDealtBackIf(leak(source)))),
        )
        .collect(),
        Prevention::NextTime => vec![("the next 1".to_owned(), Prevention::Next(1))],
        Prevention::NextTimeHalfRoundedDown => vec![
            ("all of it".to_owned(), Prevention::NextTime),
            ("the next 1".to_owned(), Prevention::Next(1)),
        ],
        // All of the next damage, and one more or less left over.
        Prevention::NextTimeAllBut(n) => {
            let mut near = vec![
                ("all of it".to_owned(), Prevention::NextTime),
                (
                    format!("all but {}", n + 1),
                    Prevention::NextTimeAllBut(n + 1),
                ),
            ];
            if n > 0 {
                near.push((
                    format!("all but {}", n - 1),
                    Prevention::NextTimeAllBut(n - 1),
                ));
            }
            near
        }
        // Each near amount.
        Prevention::OfThisDamage(amount) => (amounts(*amount).into_iter())
            .map(|(name, amount)| (name, Prevention::OfThisDamage(leak(amount))))
            .collect(),
        // More or less of it, and damage from any source.
        Prevention::NextFrom(n, source) => {
            let mut near = vec![
                (
                    format!("the next {}", n + 1),
                    Prevention::NextFrom(n + 1, source),
                ),
                ("from any source".to_owned(), Prevention::Next(n)),
            ];
            if n > 1 {
                near.push((
                    format!("the next {}", n - 1),
                    Prevention::NextFrom(n - 1, source),
                ));
            }
            near
        }
        Prevention::NextAndGainLife(n) => vec![("prevented alone".to_owned(), Prevention::Next(n))],
        Prevention::Next(n) => {
            let mut near = vec![
                ("the next time".to_owned(), Prevention::NextTime),
                (format!("the next {}", n + 1), Prevention::Next(n + 1)),
            ];
            if n > 1 {
                near.push((format!("the next {}", n - 1), Prevention::Next(n - 1)));
            }
            near
        }
        // The next instance of damage, and each near amount.
        Prevention::NextAmount(amount) => {
            let mut near = vec![("the next time".to_owned(), Prevention::NextTime)];
            near.extend(
                (amounts(*amount).into_iter())
                    .map(|(name, amount)| (name, Prevention::NextAmount(leak(amount)))),
            );
            near
        }
    }
}

pub(super) fn preventing(
    to: Recipients,
    prevention: Prevention,
    from: Option<&'static Filter>,
    side: PreventSide,
    combat_only: bool,
    then: Option<AbilityIx>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let prevent = |to, prevention, from, side, combat_only| {
        Effect::Damage(DamageInstruction::PreventDamage {
            to,
            prevention,
            from,
            side,
            combat_only,
            then,
        })
    };
    for (name, to) in recipients(to, shielded, |to| {
        prevent(to, prevention, from, side, combat_only)
    }) {
        if side == PreventSide::To || matches!(to, Recipients::Permanents(_)) {
            add(
                Kind::DamageRecipients,
                name,
                prevent(to, prevention, from, side, combat_only),
            );
        }
    }
    for (name, prevention) in near_preventions(prevention) {
        add(
            Kind::Prevention,
            name,
            prevent(to, prevention, from, side, combat_only),
        );
    }
    if let Prevention::All
    | Prevention::AllThisCombat
    | Prevention::AllUntilYourNextTurn
    | Prevention::AllWhileSourceRemains = prevention
    {
        if side == PreventSide::ToAndBy {
            for (name, side) in [
                ("damage dealt to".to_owned(), PreventSide::To),
                ("damage dealt by".to_owned(), PreventSide::By),
            ] {
                add(
                    Kind::Prevention,
                    name,
                    prevent(to, prevention, from, side, combat_only),
                );
            }
        }
        if combat_only {
            add(
                Kind::Prevention,
                "combat and noncombat damage".to_owned(),
                prevent(to, prevention, from, side, false),
            );
        }
    }
    if let Some(from_filter) = from {
        add(
            Kind::PreventionSource,
            "from any source".to_owned(),
            // With no source filter, all damage is prevented.
            if prevention.covers_each_source() {
                prevent(to, Prevention::All, None, side, combat_only)
            } else {
                prevent(to, prevention, None, side, combat_only)
            },
        );
        for (name, changed) in filters_matching(*from_filter, Scope::Battlefield, &|f| {
            accepted(prevent(to, prevention, Some(leak(f)), side, combat_only))
        }) {
            add(
                Kind::PreventionSource,
                name,
                prevent(to, prevention, Some(leak(changed)), side, combat_only),
            );
        }
    }
}

/// Giving both players a shield would still protect the player targeted. Move that
/// protection to an opponent instead, so a shield cast on yourself no longer protects you.
fn shielded(who: Players) -> Neighbours<Players> {
    if matches!(who, Players::Target(_)) {
        operands::alternative(who, Players::EachOpponent)
    } else {
        players(who)
    }
}

/// The neighbours of who loses every counter, found as those of who is dealt damage are.
pub(super) fn all_counters(from: Recipients, add: &mut impl FnMut(Kind, String, Effect)) {
    for (name, from) in recipients(from, operands::recipients, |o| {
        Effect::Counters(CounterEffect::RemoveAllCountersFrom(o))
    }) {
        add(
            Kind::DamageRecipients,
            name,
            Effect::Counters(CounterEffect::RemoveAllCountersFrom(from)),
        );
    }
}

/// The neighbours of who is dealt damage: other players or objects, and for both, only the
/// players or only the permanents of the two.
fn recipients(
    to: Recipients,
    alternatives: fn(Players) -> Neighbours<Players>,
    build: impl Fn(Recipients) -> Effect,
) -> Neighbours<Recipients> {
    let mut out = recipient_players(to, alternatives);
    match to {
        Recipients::Players(_) => {}
        Recipients::RandomOpponent => out.push((
            "each opponent".to_owned(),
            Recipients::Players(Players::EachOpponent),
        )),
        // The player whose planeswalker is attacked, rather than that planeswalker.
        Recipients::AttackedBy(_) => out.push((
            "the defending player".to_owned(),
            Recipients::Players(Players::DefendingPlayer),
        )),
        Recipients::TargetAndCreatures(spec) => {
            out.push(("only the target".to_owned(), Recipients::target(spec)));
        }
        Recipients::Permanents(o) => out.extend(
            objects_in(o, &|o| build(Recipients::Permanents(o)))
                .into_iter()
                .map(|(n, o)| (n, Recipients::Permanents(o))),
        ),
        Recipients::PlayersWho(who, condition) => {
            out.push((
                "whatever the condition".to_owned(),
                Recipients::Players(who),
            ));
            out.extend(
                conditions_matching(*condition, &|c| {
                    accepted(build(Recipients::PlayersWho(who, leak(c))))
                })
                .into_iter()
                .map(|(n, c)| (n, Recipients::PlayersWho(who, leak(c)))),
            );
        }
        Recipients::Both(p, o) => {
            out.extend([
                ("only players".to_owned(), Recipients::Players(p)),
                ("only permanents".to_owned(), Recipients::Permanents(o)),
            ]);
            out.extend(
                objects_in(o, &|o| build(Recipients::Both(p, o)))
                    .into_iter()
                    .map(|(n, o)| (n, Recipients::Both(p, o))),
            );
        }
    }
    out
}

pub(super) fn from_objects(
    from: vellum_card::Objects,
    to: &'static Recipients,
    amount: Amount,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    objects_of(
        from,
        |from| Effect::Damage(DamageInstruction::DealDamageFrom { from, to, amount }),
        add,
    );
    for (name, to) in recipients(*to, operands::recipients, |to| {
        Effect::Damage(DamageInstruction::DealDamageFrom {
            from,
            to: leak(to),
            amount,
        })
    }) {
        add(
            Kind::DamageRecipients,
            name,
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from,
                to: leak(to),
                amount,
            }),
        );
    }
    for (name, amount) in amounts(amount) {
        add(
            Kind::Amount,
            name,
            Effect::Damage(DamageInstruction::DealDamageFrom { from, to, amount }),
        );
    }
}

/// The neighbours of an [`DamageInstruction::DamageTargetAndCreatures`]: one less primary or creature damage.
pub(super) fn target_and_creatures(
    index: vellum_card::SpecIx,
    primary: u8,
    others: u8,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    if primary > 0 {
        add(
            Kind::Amount,
            "less primary damage".to_owned(),
            Effect::Damage(DamageInstruction::DamageTargetAndCreatures {
                index,
                primary: primary - 1,
                others,
            }),
        );
    }
    if others > 0 {
        add(
            Kind::Amount,
            "less creature damage".to_owned(),
            Effect::Damage(DamageInstruction::DamageTargetAndCreatures {
                index,
                primary,
                others: others - 1,
            }),
        );
    }
}

/// The neighbours of an [`DamageInstruction::DealDamageToEach`]: other recipients, or another amount.
pub(super) fn to_each(to: Objects, amount: Amount, add: &mut impl FnMut(Kind, String, Effect)) {
    objects_of(
        to,
        |to| Effect::Damage(DamageInstruction::DealDamageToEach { to, amount }),
        add,
    );
    for (name, amount) in amounts(amount) {
        add(
            Kind::Amount,
            name,
            Effect::Damage(DamageInstruction::DealDamageToEach { to, amount }),
        );
    }
}

/// The neighbours of an [`DamageInstruction::DealDamageSplit`]: another source, and each part dealt to
/// other recipients, in another amount or not at all.
pub(super) fn split(
    from: Objects,
    parts: &'static [(Recipients, Amount)],
    add: &mut impl FnMut(Kind, String, Effect),
) {
    objects_of(
        from,
        |from| Effect::Damage(DamageInstruction::DealDamageSplit { from, parts }),
        add,
    );
    for (i, &(to, amount)) in parts.iter().enumerate() {
        let with = |part: Option<(Recipients, Amount)>| {
            let mut changed = parts.to_vec();
            match part {
                Some(part) => changed[i] = part,
                None => drop(changed.remove(i)),
            }
            Effect::Damage(DamageInstruction::DealDamageSplit {
                from,
                parts: leak_slice(changed),
            })
        };
        if parts.len() > 1 {
            add(
                Kind::DamageRecipients,
                format!("part {i}: dropped"),
                with(None),
            );
        }
        let others = recipients(to, operands::recipients, |to| with(Some((to, amount))));
        for (name, to) in others {
            let changed = with(Some((to, amount)));
            add(Kind::DamageRecipients, format!("part {i}: {name}"), changed);
        }
        for (name, amount) in amounts(amount) {
            let changed = with(Some((to, amount)));
            add(Kind::Amount, format!("part {i}: {name}"), changed);
        }
    }
}

/// The neighbours of an [`Effect::ReplaceDamage`]: about other damage, by another amount or for
/// another time.
pub(super) fn lasting(
    matching: &'static DamageMatch,
    rewrite: Rewrite,
    duration: Duration,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let of = |matching: DamageMatch| Effect::ReplaceDamage {
        matching: leak(matching),
        rewrite,
        duration,
    };
    let from = |source| {
        of(DamageMatch {
            source,
            ..*matching
        })
    };
    let to = |to| {
        of(DamageMatch {
            to: Some(to),
            ..*matching
        })
    };
    for (name, source) in
        filters_matching(matching.source, Scope::Battlefield, &|f| accepted(from(f)))
    {
        add(
            Kind::DamageRecipients,
            format!("source {name}"),
            from(source),
        );
    }
    if let Some(now) = matching.to {
        for (name, changed) in recipients(now, operands::recipients, to) {
            add(Kind::DamageRecipients, name, to(changed));
        }
    }
    let combat = DamageMatch {
        combat: Some(true),
        ..*matching
    };
    add(Kind::DamageRecipients, "combat only".to_owned(), of(combat));
    if matching.combat.is_some() {
        let any = DamageMatch {
            combat: None,
            ..*matching
        };
        add(Kind::DamageRecipients, "any damage".to_owned(), of(any));
    }
    if let Rewrite::PlusAmount(amount) = rewrite {
        for (name, amount) in operands::amounts(*amount) {
            add(
                Kind::Amount,
                name,
                Effect::ReplaceDamage {
                    matching,
                    rewrite: Rewrite::PlusAmount(leak(amount)),
                    duration,
                },
            );
        }
    }
    let more = match rewrite {
        Rewrite::Multiply(n) => Rewrite::Multiply(n + 1),
        Rewrite::Plus(n) => Rewrite::Plus(n + 1),
        Rewrite::RedirectNext {
            amount,
            to,
            choose_source,
        } => Rewrite::RedirectNext {
            amount: match amount {
                RedirectedAmount::Fixed(n) => RedirectedAmount::Fixed(n + 1),
                RedirectedAmount::Of(amount) => RedirectedAmount::Of(amount),
            },
            to,
            choose_source,
        },
        other => other,
    };
    if more != rewrite {
        add(
            Kind::Amount,
            format!("{more:?}"),
            Effect::ReplaceDamage {
                matching,
                rewrite: more,
                duration,
            },
        );
    }
    for other in [Duration::EndOfTurn, Duration::Indefinite] {
        if other != duration {
            add(
                Kind::ModifyDuration,
                format!("lasting {other:?}"),
                Effect::ReplaceDamage {
                    matching,
                    rewrite,
                    duration: other,
                },
            );
        }
    }
}

/// The neighbours of an [`DamageInstruction::DealDamageExcess`]: the excess left on the permanent, and
/// another amount.
pub(super) fn excess(to: Recipients, amount: Amount, add: &mut impl FnMut(Kind, String, Effect)) {
    add(
        Kind::DamageRecipients,
        "the excess stays on the permanent".to_owned(),
        Effect::DealDamage { to, amount },
    );
    for (name, amount) in amounts(amount) {
        add(
            Kind::Amount,
            name,
            Effect::Damage(DamageInstruction::DealDamageExcess { to, amount }),
        );
    }
}

/// The neighbours of a [`KeywordEffect::ExcessToController`](vellum_card::KeywordEffect): the
/// excess left on the creature, and another amount.
pub(super) fn excess_reported(
    to: Objects,
    amount: Amount,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::DamageRecipients,
        "the excess stays on the permanent".to_owned(),
        Effect::DealDamage {
            to: Recipients::Permanents(to),
            amount,
        },
    );
    for (name, amount) in amounts(amount) {
        let changed = vellum_card::KeywordEffect::ExcessToController { to, amount };
        add(Kind::Amount, name, Effect::Keyword(leak(changed)));
    }
}

/// The neighbours of an [`DamageInstruction::DealDamageUnpreventable`]: the same damage that can be prevented,
/// and other recipients and amounts of damage that can't.
pub(super) fn unpreventable(
    to: Recipients,
    amount: Amount,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let same = Effect::DealDamage { to, amount };
    add(
        Kind::DamageRecipients,
        "the damage can be prevented".to_owned(),
        same,
    );
    dealing(to, amount, &mut |kind, name, neighbour| {
        if let Effect::DealDamage { to, amount } = neighbour {
            add(
                kind,
                name,
                Effect::Damage(DamageInstruction::DealDamageUnpreventable { to, amount }),
            );
        }
    });
}
