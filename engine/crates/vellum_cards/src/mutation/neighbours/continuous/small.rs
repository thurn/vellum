//! Small rule-change neighbour tables split out of `continuous.rs`.

use vellum_card::{
    Ability, AbilitySources, Added, ChosenKind, DamageMatch, Filter, Governed, ManaChange,
    ManaColor, PlayerRules, Recipients, Replaced, Rewrite, Tapped, TriggerCause, Types, Zone,
};

use super::{Kind, Neighbours, costs, filters, leak};

pub(super) fn player_rule_neighbours(changes: PlayerRules) -> Neighbours<Governed> {
    let bits = [
        PlayerRules::LIFE_CANT_CHANGE,
        PlayerRules::PROTECTION_FROM_EVERYTHING,
    ];
    let unspent = [ManaColor::Black, ManaColor::Red]
        .into_iter()
        .flat_map(|color| {
            let other = if color == ManaColor::Red {
                ManaColor::Black
            } else {
                ManaColor::Red
            };
            [
                (
                    "keep",
                    PlayerRules::keeps_unspent_mana(color),
                    PlayerRules::keeps_unspent_mana(other),
                ),
                (
                    "turn mana into",
                    PlayerRules::unspent_mana_becomes(color),
                    PlayerRules::unspent_mana_becomes(other),
                ),
            ]
            .map(|(verb, rule, changed)| (format!("{verb} {other:?}"), rule, changed))
        });
    let unspent = unspent
        .filter(|&(_, rule, _)| changes == rule)
        .map(|(name, _, changed)| (name, Governed::Player(changed)));
    bits.into_iter()
        .enumerate()
        .filter(|&(_, bit)| changes.contains(bit))
        .map(|(index, _)| {
            let other = bits[1 - index];
            let action = if changes.contains(other) {
                "drop"
            } else {
                "swap"
            };
            (
                format!("{action} player rule {index}"),
                Governed::Player(other),
            )
        })
        .chain(unspent)
        .collect()
}

pub(super) fn skipped_steps(step: vellum_card::TurnStep) -> Neighbours<Governed> {
    [
        vellum_card::TurnStep::Untap,
        vellum_card::TurnStep::Upkeep,
        vellum_card::TurnStep::Draw,
    ]
    .into_iter()
    .filter(|&other| other != step)
    .map(|other| (format!("skip {other:?}"), Governed::TakeStep(other)))
    .collect()
}

/// Neighbours of a permanent's mana-changing ability ([`ManaChange`]).
pub(super) fn mana_changes(change: &ManaChange) -> Vec<(&'static str, Kind, String, Ability)> {
    let mut out = Vec::new();
    let mut push = |name: String, changed: ManaChange| {
        out.push((
            "mana change",
            Kind::ManaProduct,
            name,
            Ability::mana_change(leak(changed)),
        ));
    };
    match *change {
        ManaChange::Adds { tapped, added } => {
            match tapped {
                Tapped::A(filter) => {
                    push(
                        "your permanents".to_owned(),
                        ManaChange::Adds {
                            tapped: Tapped::Your(filter),
                            added,
                        },
                    );
                    for (name, f) in super::filters(filter) {
                        push(
                            name,
                            ManaChange::Adds {
                                tapped: Tapped::A(f),
                                added,
                            },
                        );
                    }
                }
                Tapped::Your(filter) => {
                    push(
                        "any player's permanents".to_owned(),
                        ManaChange::Adds {
                            tapped: Tapped::A(filter),
                            added,
                        },
                    );
                    for (name, f) in super::filters(filter) {
                        push(
                            name,
                            ManaChange::Adds {
                                tapped: Tapped::Your(f),
                                added,
                            },
                        );
                    }
                }
                Tapped::AttachedTo => {
                    push(
                        "your lands".to_owned(),
                        ManaChange::Adds {
                            tapped: Tapped::Your(Filter::Types(Types::LAND)),
                            added,
                        },
                    );
                }
            }
            if let Added::AnyColor(n) = added {
                for v in costs::unsigned(n).filter(|&v| v > 0) {
                    push(
                        format!("any color {v}"),
                        ManaChange::Adds {
                            tapped,
                            added: Added::AnyColor(v),
                        },
                    );
                }
            }
        }
        ManaChange::Multiplies { tapped, by } => {
            for (name, f) in super::filters(tapped) {
                push(name, ManaChange::Multiplies { tapped: f, by });
            }
            for v in costs::unsigned(by).filter(|&v| v > 1) {
                push(
                    format!("multiply by {v}"),
                    ManaChange::Multiplies { tapped, by: v },
                );
            }
        }
        ManaChange::ReplaceIfAtLeast {
            tapped,
            min_amount,
            replacement,
        } => {
            for (name, f) in super::filters(tapped) {
                push(
                    name,
                    ManaChange::ReplaceIfAtLeast {
                        tapped: f,
                        min_amount,
                        replacement,
                    },
                );
            }
        }
    }
    out
}

/// Neighbours of a [`DamageMatch`]'s source filter and permanent recipients.
pub(super) fn damage_match_neighbours(matching: &'static DamageMatch) -> Neighbours<Replaced> {
    let mut out: Neighbours<Replaced> = super::filters(matching.source)
        .into_iter()
        .map(|(name, source)| {
            (
                format!("damage source {name}"),
                Replaced::Damage(leak(DamageMatch {
                    source,
                    ..*matching
                })),
            )
        })
        .collect();
    if let Some(to) = matching.to {
        match to {
            Recipients::Permanents(objects) => {
                out.extend(super::affected(objects).into_iter().map(|(name, o)| {
                    (
                        format!("damage to {name}"),
                        Replaced::Damage(leak(DamageMatch {
                            to: Some(Recipients::Permanents(o)),
                            ..*matching
                        })),
                    )
                }));
            }
            Recipients::Both(who, objects) => {
                out.extend(super::affected(objects).into_iter().map(|(name, o)| {
                    (
                        format!("damage to {name}"),
                        Replaced::Damage(leak(DamageMatch {
                            to: Some(Recipients::Both(who, o)),
                            ..*matching
                        })),
                    )
                }));
            }
            Recipients::Players(_) => {}
        }
    }
    out
}

/// The neighbours of a prohibition on activating abilities: mana abilities stopped or not, and
/// of a filter, the same prohibition on other permanents.
pub(super) fn activate_abilities(
    sources: AbilitySources,
    mana_abilities: bool,
) -> Neighbours<Governed> {
    let mut out = vec![(
        format!("mana abilities {}", !mana_abilities),
        Governed::ActivateAbilities {
            sources,
            mana_abilities: !mana_abilities,
        },
    )];
    if let AbilitySources::Matching(filter) = sources {
        out.extend(filters(filter).into_iter().map(|(name, f)| {
            (
                name,
                Governed::ActivateAbilities {
                    sources: AbilitySources::Matching(f),
                    mana_abilities,
                },
            )
        }));
    }
    out
}

/// The neighbours of the filter of a restriction on spells or cards from some zones.
pub(super) fn zone_governed(what: Governed) -> Neighbours<Governed> {
    use Governed as G;
    if let G::CastFromZone { zones, spells } = what {
        return filters(spells)
            .into_iter()
            .map(|(name, spells)| (name, G::CastFromZone { zones, spells }))
            .collect();
    }
    let G::EnterFromZone { objects, from } = what else {
        unreachable!("a source-zone restriction");
    };
    filters(objects)
        .into_iter()
        .map(|(name, objects)| (name, G::EnterFromZone { objects, from }))
        .collect()
}

/// `PlayLandsFrom` accepts only a graveyard and a library: the other one.
pub(super) fn lands_from_the_other_zone(zone: Zone) -> Neighbours<Governed> {
    let other = if zone == Zone::Library {
        Zone::Graveyard
    } else {
        Zone::Library
    };
    vec![(format!("from {other:?}"), Governed::PlayLandsFrom(other))]
}

/// The neighbour of a value a permanent chooses as it enters: of a player, an opponent; of an
/// opponent, a player; and of a card type among some, any card type at all.
pub(super) fn chosen_kind(
    kind: ChosenKind,
    among: Option<&'static Filter>,
) -> Option<(&'static str, Rewrite)> {
    match (kind, among) {
        (ChosenKind::Player, _) => Some(("Opponent", Rewrite::Choose(ChosenKind::Opponent, among))),
        (ChosenKind::Opponent, _) => Some(("Player", Rewrite::Choose(ChosenKind::Player, among))),
        (ChosenKind::CardType, Some(_)) => {
            Some(("any card type", Rewrite::Choose(ChosenKind::CardType, None)))
        }
        _ => None,
    }
}

/// "If a triggered ability of [sources] triggers, that ability triggers an additional time":
/// another source, or the other cause.
pub(super) fn triggers_again(sources: Filter, cause: TriggerCause) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(sources)
        .into_iter()
        .map(|(name, sources)| (name, Governed::TriggersAgain { sources, cause }))
        .collect();
    let cause = match cause {
        TriggerCause::Any => TriggerCause::PermanentEntering,
        TriggerCause::PermanentEntering => TriggerCause::Any,
    };
    out.push((
        format!("cause {cause:?}"),
        Governed::TriggersAgain { sources, cause },
    ));
    out
}
