//! Neighbours of bans on attacking and blocking, of combat limits and of prevented damage.

use vellum_card::{Amount, Filter, Governed, Objects};

use super::combat::{other_groups, self_or_attached};
use super::{Neighbours, costs, here, leak, objects_of, operands};

/// The neighbours of the permanents that don't untap: of a set, other sets, and of the permanent
/// itself or the one it is attached to, the other of the two.
pub(super) fn kept_tapped(objects: Objects) -> Neighbours<Governed> {
    let build = Governed::UntapInUntapStep;
    match objects {
        Objects::This | Objects::AttachedTo => self_or_attached(objects, build),
        _ if build(objects).group().is_some() => other_groups(objects, build),
        _ => objects_of(objects, build),
    }
}

/// A resolving effect can stop its source or another target from blocking instead of
/// its target. When it already names its source, try making that source unblockable.
/// A static ban can name the attached creature, and a ban on a group can name another group.
pub(super) fn banned_blocker(objects: Objects, is_static: bool) -> Neighbours<Governed> {
    if Governed::Block(objects).group().is_some() {
        return other_groups(objects, Governed::Block);
    }
    if !is_static && matches!(objects, Objects::This) {
        return vec![("can't be blocked".to_owned(), Governed::BeBlocked(objects))];
    }
    if is_static || !matches!(objects, Objects::Target(_)) {
        return self_or_attached(objects, Governed::Block);
    }
    objects_of(objects, Governed::Block)
}

/// The neighbours of "can block an additional creature each combat": one creature more, any number
/// of them, and the other creature or another group of creatures.
pub(super) fn blocks_more(objects: Objects, more: u8) -> Neighbours<Governed> {
    let build = |objects| Governed::BlockAdditional(objects, more);
    let of_group = build(objects).group().is_some();
    let mut out = if of_group {
        other_groups(objects, build)
    } else {
        objects_of(objects, build)
    };
    out.push((
        format!("{} additional creatures", more + 1),
        Governed::BlockAdditional(objects, more + 1),
    ));
    // No rule lets each creature of a group block any number.
    if !of_group {
        out.push((
            "any number of creatures".to_owned(),
            Governed::BlockAnyNumber(objects),
        ));
    }
    out
}

/// The neighbours of "can block an additional creature each combat for each [object]": another
/// number, one creature whatever the count, any number of them, and another creature or group.
pub(super) fn blocks_counted(objects: Objects, more: &'static Amount) -> Neighbours<Governed> {
    let build = |objects| Governed::BlockAdditionalAmount(objects, more);
    let of_group = build(objects).group().is_some();
    let mut out = if of_group {
        other_groups(objects, build)
    } else {
        self_or_attached(objects, build)
    };
    out.extend(
        operands::amounts_matching(*more, &|amount| !amount.needs_a_resolution())
            .into_iter()
            .map(|(name, amount)| (name, Governed::BlockAdditionalAmount(objects, leak(amount)))),
    );
    out.push((
        "1 additional creature".to_owned(),
        Governed::BlockAdditional(objects, 1),
    ));
    // No rule lets each creature of a group, or an attached creature, block any number.
    if objects == Objects::This {
        out.push((
            "any number of creatures".to_owned(),
            Governed::BlockAnyNumber(objects),
        ));
    }
    out
}

/// The neighbours of "can't attack or block": only one of the two bans, and the other creature.
pub(super) fn either_ban(objects: Objects) -> Neighbours<Governed> {
    let mut out = vec![
        ("only can't block".to_owned(), Governed::Block(objects)),
        ("only can't attack".to_owned(), Governed::Attack(objects)),
    ];
    out.extend(self_or_attached(objects, Governed::AttackOrBlock));
    out
}

/// The neighbours of "can't attack you or planeswalkers you control": a ban on attacking anyone,
/// and the same ban of other creatures.
pub(super) fn ban_on_attacking_you(attackers: Objects) -> Neighbours<Governed> {
    let mut out = vec![(
        "can't attack at all".to_owned(),
        Governed::Attack(attackers),
    )];
    out.extend(objects_of(
        attackers,
        Governed::AttackYouOrYourPlaneswalkers,
    ));
    out
}

/// The neighbour of "can't attack its owner": a ban on attacking anyone.
pub(super) fn ban_on_attacking_its_owner(attackers: Objects) -> Neighbours<Governed> {
    vec![(
        "can't attack at all".to_owned(),
        Governed::Attack(attackers),
    )]
}

/// The neighbours of "can't attack its owner or planeswalkers its owner controls": a ban on
/// attacking anyone, and one that leaves the planeswalkers out.
pub(super) fn ban_on_owner_and_planeswalkers(attackers: Objects) -> Neighbours<Governed> {
    let mut out = ban_on_attacking_its_owner(attackers);
    out.push((
        "planeswalkers allowed".to_owned(),
        Governed::AttackItsOwner(attackers),
    ));
    out
}

/// Neighbours of the creatures [`Governed::Attack`] bans.
pub(super) fn attack_objects(attackers: Objects, is_static: bool) -> Neighbours<Governed> {
    if !is_static {
        if Governed::Attack(attackers).group().is_some() {
            return other_groups(attackers, Governed::Attack);
        }
        let others = match attackers {
            Objects::Target(spec) => operands::other_targets(Some(spec)),
            _ => Vec::new(),
        };
        if others.is_empty() {
            operands::fixed_object(attackers);
            return Vec::new();
        }
        return here("Objects", &attackers, others)
            .into_iter()
            .map(|(name, attackers)| (name, Governed::Attack(attackers)))
            .collect();
    }
    if matches!(attackers, Objects::This | Objects::AttachedTo) {
        return self_or_attached(attackers, Governed::Attack);
    }
    objects_of(attackers, Governed::Attack)
}

/// The neighbours of "no more than [attackers] creatures can attack, and [blockers] block, each
/// combat": the limits swapped, and each limit one more or one fewer.
pub(super) fn combat_limit_neighbours(
    attackers: Option<u8>,
    blockers: Option<u8>,
) -> Neighbours<Governed> {
    let limit = |attackers, blockers| Governed::CombatLimit {
        attackers,
        blockers,
    };
    let mut out = Vec::new();
    if attackers != blockers {
        out.push(("limits swapped".to_owned(), limit(blockers, attackers)));
    }
    for n in attackers.into_iter().flat_map(costs::unsigned) {
        out.push((format!("attackers {n}"), limit(Some(n), blockers)));
    }
    for n in blockers.into_iter().flat_map(costs::unsigned) {
        out.push((format!("blockers {n}"), limit(attackers, Some(n))));
    }
    out
}

/// Change either the kind of damage or which sources can deal it through prevention.
pub(super) fn prevention(combat_only: bool, source: Option<Filter>) -> Neighbours<Governed> {
    let switched = match source {
        Some(source) => Governed::PreventDamageBy {
            combat_only: !combat_only,
            source,
        },
        None => Governed::PreventDamage {
            combat_only: !combat_only,
        },
    };
    let mut out = vec![(format!("combat damage only {}", !combat_only), switched)];
    if let Some(source) = source {
        for (name, source) in super::filters(source) {
            out.push((
                name,
                Governed::PreventDamageBy {
                    combat_only,
                    source,
                },
            ));
        }
    }
    out
}

/// "Unless [a matching creature] also does" of the other declarations, of another creature and with
/// any creature beside it.
pub(super) fn other_partner(
    (attack, block): (bool, bool),
    creatures: Objects,
    with: Filter,
) -> Neighbours<Governed> {
    let of = |attack, block, creatures, with| Governed::UnlessAlso {
        attack,
        block,
        creatures,
        with,
    };
    let sides = [(true, false), (false, true), (true, true)]
        .into_iter()
        .filter(|&sides| sides != (attack, block))
        .map(|(attack, block)| {
            (
                format!("partner attack {attack} block {block}"),
                of(attack, block, creatures, with),
            )
        });
    sides
        .chain(self_or_attached(creatures, |creatures| {
            of(attack, block, creatures, with)
        }))
        .chain(std::iter::once((
            "alone instead of a partner".to_owned(),
            Governed::Alone {
                attack,
                block,
                creatures,
            },
        )))
        .chain(
            super::filters(with)
                .into_iter()
                .map(|(name, with)| (name, of(attack, block, creatures, with))),
        )
        .collect()
}
