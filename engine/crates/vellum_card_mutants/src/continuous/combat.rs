//! Neighbours of combat requirements, restrictions and costs to attack.

use vellum_card::{
    Amount, BlockedBy, Chosen, CostAction, CostPart, Filter, Governed, ManaCost, Objects,
    SeatDirection,
};

use super::{
    Neighbours, affected, assigns, blocked_by_neighbours, costs, here, leak, objects_of, operands,
    targets,
};

/// "Can't attack or block alone" in place of "unless a creature with greater power also does".
pub(super) fn alone_instead(attack: bool, block: bool, creatures: Objects) -> Neighbours<Governed> {
    vec![(
        "alone instead of greater power".to_owned(),
        Governed::Alone {
            attack,
            block,
            creatures,
        },
    )]
}

/// "Unless at least [others] other creatures attack" with one more or fewer, and of the other
/// declarations.
pub(super) fn other_company(
    (attack, block): (bool, bool),
    creatures: Objects,
    others: u8,
) -> Neighbours<Governed> {
    operands::fixed_object(creatures);
    let of = |attack, block, others| Governed::UnlessOthers {
        attack,
        block,
        creatures,
        others,
    };
    let numbers = costs::unsigned(others)
        .filter(|&n| n > 0)
        .map(|n| (format!("others {n}"), of(attack, block, n)));
    let sides = [(true, false), (false, true), (true, true)]
        .into_iter()
        .filter(|&sides| sides != (attack, block))
        .map(|(attack, block)| {
            (
                format!("others attack {attack} block {block}"),
                of(attack, block, others),
            )
        });
    numbers.chain(sides).collect()
}

/// Swaps `Objects::This` and `Objects::AttachedTo` for combat rules that the kernel accepts
/// only on a creature or on the Aura or Equipment attached to it.
pub(super) fn self_or_attached(
    objects: Objects,
    build: impl Fn(Objects) -> Governed,
) -> Neighbours<Governed> {
    let swapped = match objects {
        Objects::This => vec![("Objects::AttachedTo".to_owned(), Objects::AttachedTo)],
        Objects::AttachedTo => vec![("Objects::This".to_owned(), Objects::This)],
        _ => Vec::new(),
    };
    here("Objects", &objects, swapped)
        .into_iter()
        .map(|(name, objects)| (name, build(objects)))
        .collect()
}

/// The neighbours of the filter of a rule about a set of permanents ([`Governed::group`]), but
/// those that read more than a permanent has, which the card table refuses.
fn other_groups(objects: Objects, build: impl Fn(Objects) -> Governed) -> Neighbours<Governed> {
    affected(objects)
        .into_iter()
        .map(|(name, objects)| (name, build(objects)))
        .filter(|(_, what)| {
            (what.group()).is_some_and(|group| {
                !group.filter.needs_a_resolution() && !group.filter.reads_source_power()
            })
        })
        .collect()
}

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

/// Neighbours of the `Objects` operand on a combat rule that accepts a static battlefield
/// filter as well as `This`/`AttachedTo`, or any object set when started by a resolved effect.
fn affected_combat(
    objects: Objects,
    is_static: bool,
    build: impl Fn(Objects) -> Governed,
) -> Neighbours<Governed> {
    if is_static && matches!(objects, Objects::This | Objects::AttachedTo) {
        return self_or_attached(objects, build);
    }
    let candidates = if is_static {
        affected(objects)
            .into_iter()
            .filter(|(_, o)| match *o {
                Objects::All { filter, .. } => {
                    !filter.needs_a_resolution() && !filter.reads_source_power()
                }
                _ => true,
            })
            .collect()
    } else {
        operands::objects(objects)
    };
    candidates
        .into_iter()
        .map(|(name, objects)| (name, build(objects)))
        .collect()
}

/// Whether a `BlocksOnly` attacker filter reads the source object's controller, power or text words,
/// which the kernel allows only of a static ability. Such a rule of a creature is not turned into
/// one about what the creature is attached to.
fn reads_block_rule_source(filter: Filter) -> bool {
    match filter {
        Filter::SubtypeWord(_) | Filter::ColorWords(_) | Filter::Whose(_) | Filter::Owned(_) => {
            true
        }
        Filter::Not(inner) => reads_block_rule_source(*inner),
        Filter::All(parts) | Filter::AnyOf(parts) => {
            parts.iter().copied().any(reads_block_rule_source)
        }
        _ => filter.reads_source_power(),
    }
}

/// The neighbours of a combat requirement, restriction or cost to attack: a requirement of the
/// other side, the other declarations it restricts, other limits, other costs and other
/// governed creatures.
#[expect(clippy::too_many_lines, reason = "one arm per combat rule")]
pub(super) fn combat_neighbours(what: Governed, is_static: bool) -> Neighbours<Governed> {
    use Governed as G;
    match what {
        G::MustBlock(o) => {
            let mut out = vec![("must be blocked".to_owned(), G::MustBeBlocked(o))];
            if is_static {
                out.extend(self_or_attached(o, G::MustBlock));
            } else {
                out.extend(
                    operands::objects(o)
                        .into_iter()
                        .map(|(name, o)| (name, G::MustBlock(o))),
                );
            }
            out
        }
        G::RequireBlock { attackers, .. } => vec![(
            "any blocker suffices".to_owned(),
            G::MustBeBlocked(attackers),
        )],
        // Every creature able to, or any one creature.
        G::MustBlockBy { attackers, .. } => {
            operands::fixed_object(attackers);
            vec![
                ("all must block".to_owned(), G::MustBlock(attackers)),
                (
                    "one blocker suffices".to_owned(),
                    G::MustBeBlocked(attackers),
                ),
            ]
        }
        // Whether or not another creature attacks.
        G::AttacksIfOthersAttack(o) => {
            operands::fixed_object(o);
            vec![("must attack".to_owned(), G::MustAttack(o))]
        }
        G::MustBeBlocked(o) => {
            let mut out = vec![("must block".to_owned(), G::MustBlock(o))];
            if is_static {
                out.extend(self_or_attached(o, G::MustBeBlocked));
            } else {
                out.extend(
                    operands::objects(o)
                        .into_iter()
                        .map(|(name, o)| (name, G::MustBeBlocked(o))),
                );
            }
            out
        }
        // Any creature may obey it, not only the one named.
        G::BlocksIfAble {
            blockers,
            attackers,
        } => {
            let mut out = vec![(
                "must be blocked by any".to_owned(),
                G::MustBeBlocked(attackers),
            )];
            out.extend(
                operands::objects(blockers)
                    .into_iter()
                    .map(|(name, blockers)| {
                        (
                            format!("blockers {name}"),
                            G::BlocksIfAble {
                                blockers,
                                attackers,
                            },
                        )
                    }),
            );
            out.extend(
                operands::objects(attackers)
                    .into_iter()
                    .map(|(name, attackers)| {
                        (
                            format!("attackers {name}"),
                            G::BlocksIfAble {
                                blockers,
                                attackers,
                            },
                        )
                    }),
            );
            out
        }
        // Any player or permanent may be attacked, not only the one named.
        G::AttacksPermanentIfAble(attackers, _) => {
            vec![("attacks anything".to_owned(), G::MustAttack(attackers))]
        }
        // Unblockable, or only harder to block.
        G::BeBlocked(o) => {
            let mut out = vec![(
                "blocked by at least two".to_owned(),
                G::BlockedBy {
                    attackers: o,
                    by: BlockedBy::AtLeast(2),
                },
            )];
            if what.group().is_some() {
                out.extend(other_groups(o, G::BeBlocked));
            } else if is_static {
                out.extend(self_or_attached(o, G::BeBlocked));
            } else {
                out.extend(
                    operands::objects(o)
                        .into_iter()
                        .map(|(name, o)| (name, G::BeBlocked(o))),
                );
            }
            out
        }
        // Other attackers, and another block instead of the reach.
        G::ReachAgainst(blockers, attackers) => {
            targets::filters_in(*attackers, targets::Scope::Battlefield)
                .into_iter()
                .map(|(name, filter)| (name, G::ReachAgainst(blockers, leak(filter))))
                .chain([("no reach".to_owned(), G::BlockAdditional(blockers, 1))])
                .collect()
        }
        // Another block instead of one of a creature with shadow.
        G::BlocksShadow(blockers) | G::BlocksAsThoughShadow(blockers) => {
            vec![("no shadow".to_owned(), G::BlockAdditional(blockers, 1))]
        }
        // Creatures with shadow instead of those with landwalk.
        G::BlockDespiteLandwalk(blockers) => {
            vec![("shadow, no landwalk".to_owned(), G::BlocksShadow(blockers))]
        }
        G::AttackDespiteDefender(o) => {
            let mut out = vec![(
                "blocked by at least two".to_owned(),
                G::BlockedBy {
                    attackers: o,
                    by: BlockedBy::AtLeast(2),
                },
            )];
            out.extend(affected_combat(o, is_static, G::AttackDespiteDefender));
            out
        }
        G::AttackDespiteDefenderAgainst(_) => vec![(
            "any defending player".to_owned(),
            G::AttackDespiteDefender(Objects::This),
        )],
        G::BlockedBy { attackers, by } => {
            let mut out = blocked_by_neighbours(attackers, by);
            out.extend(affected_combat(attackers, is_static, |attackers| {
                G::BlockedBy { attackers, by }
            }));
            out
        }
        G::AssignsCombatDamage { creatures, by } => {
            let mut out = assigns::assigns_neighbours(creatures, by);
            out.extend(affected_combat(creatures, is_static, |creatures| {
                G::AssignsCombatDamage { creatures, by }
            }));
            out
        }
        G::BlocksOnly {
            blockers,
            attackers,
        } => {
            let mut out: Neighbours<Governed> =
                targets::filters_matching(*attackers, targets::Scope::Battlefield, &|filter| {
                    filter != Filter::Types(vellum_card::Types::CREATURE)
                        && !filter.reads_source_power()
                })
                .into_iter()
                .map(|(name, filter)| {
                    (
                        name,
                        G::BlocksOnly {
                            blockers,
                            attackers: leak(filter),
                        },
                    )
                })
                .collect();
            if is_static {
                if blockers == Objects::This && reads_block_rule_source(*attackers) {
                    operands::fixed_object(blockers);
                } else {
                    out.extend(self_or_attached(blockers, |blockers| G::BlocksOnly {
                        blockers,
                        attackers,
                    }));
                }
            } else {
                out.extend(
                    operands::objects(blockers)
                        .into_iter()
                        .map(|(name, blockers)| {
                            (
                                name,
                                G::BlocksOnly {
                                    blockers,
                                    attackers,
                                },
                            )
                        }),
                );
            }
            out
        }
        // Only required to attack, and not somebody else, or other creatures goaded.
        G::GoadedMatching(o) => {
            let mut out = Vec::new();
            if what.group().is_some() {
                out.push(("must attack".to_owned(), G::MustAttack(o)));
                out.extend(other_groups(o, G::GoadedMatching));
            } else if let Objects::And(&one, &other) = o {
                out.push(("only the first".to_owned(), G::GoadedMatching(one)));
                out.push(("only the second".to_owned(), G::GoadedMatching(other)));
            }
            out
        }
        // Of a set of creatures, another rule of the same set, and the same rule of other sets.
        G::MustAttack(o) if what.group().is_some() => {
            let mut out = vec![("can't be blocked".to_owned(), G::BeBlocked(o))];
            out.extend(other_groups(o, G::MustAttack));
            out
        }
        G::MustAttack(o) => {
            let mut out = vec![(
                "can't attack alone".to_owned(),
                G::Alone {
                    attack: true,
                    block: false,
                    creatures: o,
                },
            )];
            if is_static {
                operands::fixed_object(o);
            } else {
                let candidates: Neighbours<Objects> = operands::other_objects(o)
                    .into_iter()
                    .filter(|(_, changed)| {
                        matches!(changed, Objects::This | Objects::Target(_) | Objects::Those)
                    })
                    .collect();
                if candidates.is_empty() {
                    operands::fixed_object(o);
                } else {
                    out.extend(
                        here("Objects", &o, candidates)
                            .into_iter()
                            .map(|(name, o)| (name, G::MustAttack(o))),
                    );
                }
            }
            out
        }
        G::BlocksAnyIfAble(o) if what.group().is_some() => {
            let mut out = vec![("must attack".to_owned(), G::MustAttack(o))];
            out.extend(other_groups(o, G::BlocksAnyIfAble));
            out
        }
        // Only the ability's controller can be the one who chooses. The players whose creatures
        // block are the rule's, whose neighbours are found with it.
        // A player's creatures attacking a permanent has no neighbour either: the permanent is
        // `Objects::This`, and no other requirement is said of players. One to attack "you" names
        // nobody else, and each of two players has only the other to attack.
        G::ChooseBlocks(_)
        | G::ChooseAttackers(_)
        | G::AttackerChoosesBlocks
        | G::BlocksByRandomPiles
        | G::PlayersCreaturesAttackPermanentIfAble(_)
        | G::PlayersCreaturesAttackYouIfAble
        | G::AttackEachOther => Vec::new(),
        // The other half of "attacks or blocks", and another creature.
        G::BlocksAnyIfAble(o) => {
            let mut out = vec![("must attack".to_owned(), G::MustAttack(o))];
            if is_static {
                operands::fixed_object(o);
            } else {
                out.extend(
                    operands::objects_matching(o, &|changed| {
                        matches!(changed, Objects::This | Objects::Target(_) | Objects::Those)
                    })
                    .into_iter()
                    .map(|(name, o)| (name, G::BlocksAnyIfAble(o))),
                );
            }
            out
        }
        G::AttacksOthersIfAble(o) => objects_of(o, G::AttacksOthersIfAble)
            .into_iter()
            .filter(|(_, what)| {
                matches!(what, G::AttacksOthersIfAble(Objects::All { filter, .. })
                    if !filter.needs_a_resolution())
            })
            .collect(),
        G::Alone {
            attack,
            block,
            creatures,
        } => {
            operands::fixed_object(creatures);
            [(true, false), (false, true), (true, true)]
                .into_iter()
                .filter(|&flags| flags != (attack, block))
                .map(|(attack, block)| {
                    (
                        format!("alone attack {attack} block {block}"),
                        G::Alone {
                            attack,
                            block,
                            creatures,
                        },
                    )
                })
                .collect()
        }
        // Only with company instead of only without it.
        G::OnlyAttacksAlone(creatures) => {
            operands::fixed_object(creatures);
            vec![(
                "can't attack alone".to_owned(),
                G::Alone {
                    attack: true,
                    block: false,
                    creatures,
                },
            )]
        }
        G::CombatLimit {
            attackers,
            blockers,
        } => combat_limit_neighbours(attackers, blockers),
        // One creature more or less, and a limit on attacking anyone.
        G::AttackLimitAgainst(players, most) => costs::unsigned(most)
            .map(|n| (format!("attackers {n}"), G::AttackLimitAgainst(players, n)))
            .chain([(
                "against anyone".to_owned(),
                G::CombatLimit {
                    attackers: Some(most),
                    blockers: None,
                },
            )])
            .collect(),
        G::AttackCost(cost) => costs::unsigned(cost.generic)
            .map(|generic| {
                (
                    format!("attack cost {generic}"),
                    G::AttackCost(ManaCost { generic, ..cost }),
                )
            })
            .collect(),
        G::AttackCostBy(amount) => super::attack_prices::neighbours(amount),
        // One mana more or less, and a cost that leaves planeswalkers out.
        G::AttackCostWithPlaneswalkers(cost) => costs::unsigned(cost.generic)
            .map(|generic| {
                (
                    format!("attack cost {generic}"),
                    G::AttackCostWithPlaneswalkers(ManaCost { generic, ..cost }),
                )
            })
            .chain([("planeswalkers free".to_owned(), G::AttackCost(cost))])
            .collect(),
        // A cost that leaves planeswalkers out, of one mana.
        G::AttackCostWithPlaneswalkersBy(_) => {
            vec![(
                "fixed attack cost 1".to_owned(),
                G::AttackCostWithPlaneswalkers(ManaCost::generic(1)),
            )]
        }
        // The neighbours of the amount.
        G::AttackCostAnywhereBy(&amount) => operands::amounts(amount)
            .into_iter()
            .map(|(name, amount)| (name, G::AttackCostAnywhereBy(leak(amount))))
            .collect(),
        // One mana for each creature, whatever counters it has.
        G::AttackTaxPerCounter => vec![(
            "fixed attack cost 1".to_owned(),
            G::AttackCostWithPlaneswalkers(ManaCost::generic(1)),
        )],
        // One mana more or less, and a cost to attack the player too.
        G::WalkerAttackTax(cost) => costs::unsigned(cost)
            .map(|cost| (format!("attack cost {cost}"), G::WalkerAttackTax(cost)))
            .chain([(
                "the player costs too".to_owned(),
                G::AttackCostWithPlaneswalkers(ManaCost::generic(cost)),
            )])
            .collect(),
        // One life more or less, and a cost in mana.
        G::AttackLifeCost { defended, life } => costs::unsigned(life)
            .map(|life| {
                (
                    format!("attack cost {life} life"),
                    G::AttackLifeCost { defended, life },
                )
            })
            .chain([(
                "mana for life".to_owned(),
                G::AttackCostWithPlaneswalkers(ManaCost::generic(life)),
            )])
            .collect(),
        // The other way around the table, which no game of two players tells apart.
        G::AttackNearest(direction) => {
            let other = match direction {
                SeatDirection::Left | SeatDirection::Chosen => SeatDirection::Right,
                SeatDirection::Right => SeatDirection::Left,
            };
            vec![(
                format!("nearest to the {}", other.word()),
                G::AttackNearest(other),
            )]
        }
        // Any opponent, or none in particular.
        G::AttackHighestLifeOpponent => vec![(
            "must attack anyone".to_owned(),
            G::MustAttack(vellum_card::Objects::This),
        )],
        // A cost of the other kind of permanent payment, and other permanents to pay with.
        G::AttackOrBlockCostPart(cost) => {
            let creatures = vellum_card::Objects::This;
            let mut out = combat_neighbours(G::AttackCostPart { creatures, cost }, is_static)
                .into_iter()
                .map(|(name, what)| match what {
                    G::AttackCostPart { cost, .. } => (name, G::AttackOrBlockCostPart(cost)),
                    G::Attack(objects) => (name, G::AttackOrBlock(objects)),
                    what => (name, what),
                })
                .collect::<Vec<_>>();
            out.push((
                "blocks for free".to_owned(),
                G::AttackCostPart { creatures, cost },
            ));
            out
        }
        G::AttackCostPart { creatures, cost } => {
            let Some((action, chosen)) = cost.paid_to_attack() else {
                return Vec::new();
            };
            let with = |action, chosen| G::AttackCostPart {
                creatures,
                cost: leak(CostPart::Chosen(action, chosen)),
            };
            let (name, other) = if action == CostAction::Sacrifice {
                ("returns to attack", CostAction::ReturnToHand)
            } else {
                ("sacrifices to attack", CostAction::Sacrifice)
            };
            let mut out = vec![
                (name.to_owned(), with(other, *chosen)),
                ("can't attack".to_owned(), G::Attack(creatures)),
            ];
            out.extend(
                targets::filters_in(chosen.filter, targets::Scope::Battlefield)
                    .into_iter()
                    .map(|(name, filter)| (name, with(action, Chosen { filter, ..*chosen }))),
            );
            out
        }
        G::BlockCost(cost) => costs::unsigned(cost.generic)
            .map(|generic| {
                (
                    format!("block cost {generic}"),
                    G::BlockCost(ManaCost { generic, ..cost }),
                )
            })
            .collect(),
        G::BlockCostAgainst { .. } | G::AttackCostOn(..) => super::priced::neighbours(what),
        // A cost of one mana, whatever X is.
        G::BlockCostBy(_) => vec![(
            "block cost 1".to_owned(),
            G::BlockCostBy(leak(vellum_card::Amount::Fixed(1))),
        )],
        G::CombatCostOn(objects, cost) => costs::unsigned(cost.generic)
            .map(|generic| {
                (
                    format!("combat cost {generic}"),
                    G::CombatCostOn(objects, ManaCost { generic, ..cost }),
                )
            })
            .collect(),
        // A cost of one mana, however many the amount counts.
        G::CombatCostOnBy(objects, _) => vec![(
            "fixed combat cost 1".to_owned(),
            G::CombatCostOn(objects, ManaCost::generic(1)),
        )],
        _ => unreachable!("a combat rule"),
    }
}

/// The neighbours of "no more than [attackers] creatures can attack, and [blockers] block, each
/// combat": the limits swapped, and each limit one more or one fewer.
fn combat_limit_neighbours(attackers: Option<u8>, blockers: Option<u8>) -> Neighbours<Governed> {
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
