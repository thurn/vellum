//! Small rule-change neighbour tables split out of `continuous.rs`.

use vellum_card::{
    Ability, AbilitySources, Added, ChosenKind, DamageMatch, Filter, Governed, ManaChange,
    ManaColor, Objects, PermanentRule, PlayerRules, Recipients, Replaced, Rewrite, Tapped,
    TriggerCause, TriggerSources, Types, Zone,
};

use super::{Kind, Neighbours, affected, costs, filters, leak};

/// "Loyalty abilities cost an additional [+N]": one more, and the opposite.
pub(super) fn loyalty_costs(added: i8) -> Neighbours<Governed> {
    let opposite = added.checked_neg().filter(|&other| other != added);
    ([added.checked_add(1), opposite].into_iter().flatten())
        .map(|other| {
            (
                format!("loyalty costs {other:+}"),
                Governed::LoyaltyCosts(other),
            )
        })
        .collect()
}

/// "[Objects] can't be the target of [spells] your opponents control": other objects and other
/// spells.
pub(super) fn untargetable(objects: Objects, spells: Filter) -> Neighbours<Governed> {
    let mut out = objects_of(objects, |objects| {
        Governed::CantBeTargetedByOpponentsSpells { objects, spells }
    });
    out.extend(filters(spells).into_iter().map(|(name, spells)| {
        (
            name,
            Governed::CantBeTargetedByOpponentsSpells { objects, spells },
        )
    }));
    out
}

/// "[Objects] can't be the target of abilities from [sources] your opponents control": other
/// objects and other sources.
pub(super) fn untargetable_by_abilities(objects: Objects, sources: Filter) -> Neighbours<Governed> {
    let mut out = objects_of(objects, |objects| {
        Governed::CantBeTargetedByOpponentsAbilities { objects, sources }
    });
    out.extend(filters(sources).into_iter().map(|(name, sources)| {
        (
            name,
            Governed::CantBeTargetedByOpponentsAbilities { objects, sources },
        )
    }));
    out
}

/// "[Objects] can't be the target of [quality] spells or abilities from [quality] sources": other
/// objects and other sources.
pub(super) fn untargetable_by_source(objects: Objects, sources: Filter) -> Neighbours<Governed> {
    let mut out = objects_of(objects, |objects| {
        Governed::TargetedBySource(objects, sources)
    });
    out.extend(
        filters(sources)
            .into_iter()
            .map(|(name, sources)| (name, Governed::TargetedBySource(objects, sources))),
    );
    out
}

/// Hexproof that stops nothing, or ward that doesn't trigger, for other objects.
pub(super) fn hexproof_or_ward(what: Governed) -> Neighbours<Governed> {
    if let Governed::IgnoreHexproof(objects) = what {
        objects_of(objects, Governed::IgnoreHexproof)
    } else if let Governed::TriggerWard(objects) = what {
        objects_of(objects, Governed::TriggerWard)
    } else {
        unreachable!("a rule about hexproof or ward");
    }
}

/// "You may activate loyalty abilities N more times", or each power-up ability: another number.
/// The definition check refuses none.
pub(super) fn activations(what: Governed) -> Neighbours<Governed> {
    let (n, said, of): (u8, &str, fn(u8) -> Governed) = match what {
        Governed::ExtraLoyaltyActivations(n) => (n, "loyalty", Governed::ExtraLoyaltyActivations),
        Governed::ExtraPowerUpActivations(n) => (n, "power-up", Governed::ExtraPowerUpActivations),
        _ => unreachable!("a rule that adds activations"),
    };
    costs::unsigned(n)
        .filter(|&n| n > 0)
        .map(|n| (format!("extra {said} activations {n}"), of(n)))
        .collect()
}

/// "Your devotion is increased by N": one more.
pub(super) fn extra_devotion(added: u32) -> Neighbours<Governed> {
    added
        .checked_add(1)
        .into_iter()
        .map(|other| {
            (
                format!("extra devotion {other}"),
                Governed::ExtraDevotion(other),
            )
        })
        .collect()
}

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
    // Less than protection from opponents: no protection from the damage they deal.
    let from_opponents = (changes == PlayerRules::PROTECTION_FROM_OPPONENTS).then(|| {
        [
            ("hexproof", PlayerRules::HEXPROOF),
            (
                "protection from everything",
                PlayerRules::PROTECTION_FROM_EVERYTHING,
            ),
        ]
        .map(|(name, rule)| (name.to_owned(), Governed::Player(rule)))
    });
    // Another rule of the player's own turn, which lets no ability be activated again.
    let exhausts = (changes == PlayerRules::ACTIVATE_EXHAUST_AGAIN).then(|| {
        (
            "no maximum hand size".to_owned(),
            Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        )
    });
    // Another rule of the player, which leaves foretelling to their own turn.
    let foretells = (changes == PlayerRules::FORETELL_ANY_TURN).then(|| {
        (
            "no maximum hand size".to_owned(),
            Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        )
    });
    // Another look at what is hidden from the player.
    let looks = (changes == PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN).then(|| {
        (
            "look at the top of your library".to_owned(),
            Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
        )
    });
    // Another thing the player shows to everyone.
    let hand = (changes == PlayerRules::HAND_REVEALED).then(|| {
        (
            "the top of the library revealed".to_owned(),
            Governed::Player(PlayerRules::TOP_CARD_REVEALED),
        )
    });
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
        .chain(exhausts)
        .chain(foretells)
        .chain(looks)
        .chain(hand)
        .chain(from_opponents.into_iter().flatten())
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

pub(super) fn skipped_phases(phase: vellum_card::TurnPhase) -> Neighbours<Governed> {
    [vellum_card::TurnPhase::Main, vellum_card::TurnPhase::Combat]
        .into_iter()
        .filter(|&other| other != phase)
        .map(|other| (format!("skip {other:?}"), Governed::TakePhase(other)))
        .collect()
}

pub(super) fn maximum_hand_size(size: vellum_card::HandSize) -> Neighbours<Governed> {
    match size {
        vellum_card::HandSize::Plus(n) => crate::costs::signed(n)
            .map(|n| {
                (
                    format!("adjust hand size by {n}"),
                    Governed::MaximumHandSize(vellum_card::HandSize::Plus(n)),
                )
            })
            .collect(),
        vellum_card::HandSize::Set(n) => crate::costs::unsigned(n)
            .map(|n| {
                (
                    format!("set hand size to {n}"),
                    Governed::MaximumHandSize(vellum_card::HandSize::Set(n)),
                )
            })
            .collect(),
        vellum_card::HandSize::SetTo(amount) => crate::operands::amounts(*amount)
            .into_iter()
            .map(|(name, amount)| {
                (
                    format!("set hand size to {name}"),
                    Governed::MaximumHandSize(vellum_card::HandSize::SetTo(leak(amount))),
                )
            })
            .collect(),
        vellum_card::HandSize::SevenMinus(amount) => crate::operands::amounts(*amount)
            .into_iter()
            .map(|(name, amount)| {
                (
                    format!("seven minus {name}"),
                    Governed::MaximumHandSize(vellum_card::HandSize::SevenMinus(leak(amount))),
                )
            })
            .collect(),
    }
}

/// `ability` with `changed` as its change to mana, and the same "if" and instruction after the mana.
fn changing(ability: &Ability, changed: ManaChange) -> Ability {
    let mut new = Ability::mana_change(leak(changed));
    if let Some(condition) = ability.condition() {
        new = new.only_if(condition);
    }
    if let Some(effect) = ability.after_added_mana() {
        new = new.effect(effect);
    }
    new
}

/// Neighbours of a permanent's mana-changing ability ([`ManaChange`]).
#[allow(clippy::too_many_lines, reason = "one match arm per kind of change")]
pub(super) fn mana_changes(
    ability: &Ability,
    change: &ManaChange,
) -> Vec<(&'static str, Kind, String, Ability)> {
    let mut out = Vec::new();
    let mut push = |name: String, changed: ManaChange| {
        out.push((
            "mana change",
            Kind::ManaProduct,
            name,
            changing(ability, changed),
        ));
    };
    match *change {
        ManaChange::Adds {
            tapped,
            added,
            produced,
        } => {
            let adds = |tapped| ManaChange::Adds {
                tapped,
                added,
                produced,
            };
            // "For {C}" as "for mana": a tap for another type adds the mana too.
            if produced.is_some() {
                push(
                    "any mana produced".to_owned(),
                    ManaChange::Adds {
                        tapped,
                        added,
                        produced: None,
                    },
                );
            }
            match tapped {
                Tapped::A(filter) => {
                    push("your permanents".to_owned(), adds(Tapped::Your(filter)));
                    for (name, f) in super::filters(filter) {
                        push(name, adds(Tapped::A(f)));
                    }
                }
                Tapped::Your(filter) => {
                    push(
                        "any player's permanents".to_owned(),
                        adds(Tapped::A(filter)),
                    );
                    for (name, f) in super::filters(filter) {
                        push(name, adds(Tapped::Your(f)));
                    }
                }
                Tapped::AttachedTo => {
                    push(
                        "your lands".to_owned(),
                        adds(Tapped::Your(Filter::Types(Types::LAND))),
                    );
                }
            }
            if let Added::TypeProducedPerNamesake(filter) = added {
                push(
                    "one mana whatever the namesakes".to_owned(),
                    ManaChange::Adds {
                        tapped,
                        added: Added::TypeProduced,
                        produced,
                    },
                );
                for (name, f) in super::filters(*filter) {
                    push(
                        format!("namesakes: {name}"),
                        ManaChange::Adds {
                            tapped,
                            added: Added::TypeProducedPerNamesake(leak(f)),
                            produced,
                        },
                    );
                }
            }
            if let Added::Counted(color, amount) = added {
                let other = match color {
                    ManaColor::Green => ManaColor::Blue,
                    _ => ManaColor::Green,
                };
                let mut counted = |name, color, amount| {
                    push(
                        name,
                        ManaChange::Adds {
                            tapped,
                            added: Added::Counted(color, amount),
                            produced,
                        },
                    );
                };
                counted(format!("counted mana is {other:?}"), other, amount);
                for (name, neighbour) in crate::operands::amounts(*amount) {
                    counted(format!("counted: {name}"), color, leak(neighbour));
                }
            }
            if let Added::AnyColor(n) = added {
                for v in costs::unsigned(n).filter(|&v| v > 0) {
                    push(
                        format!("any color {v}"),
                        ManaChange::Adds {
                            tapped,
                            added: Added::AnyColor(v),
                            produced,
                        },
                    );
                }
            }
        }
        ManaChange::AddsChosenColor { source } => {
            // Every tap adds the mana, whatever color it made.
            push(
                "any mana produced".to_owned(),
                ManaChange::adds(Tapped::Your(source), Added::ChosenColor),
            );
            for (name, f) in super::filters(source) {
                push(name, ManaChange::AddsChosenColor { source: f });
            }
        }
        ManaChange::AddsWhenTappedForChosenColor { tapped } => {
            // Every tap adds the mana, whatever color it made.
            push(
                "any mana produced".to_owned(),
                ManaChange::adds(Tapped::A(tapped), Added::ChosenColor),
            );
            push(
                "your permanents".to_owned(),
                ManaChange::AddsChosenColor { source: tapped },
            );
            for (name, tapped) in super::filters(tapped) {
                push(name, ManaChange::AddsWhenTappedForChosenColor { tapped });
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
            Recipients::Players(_)
            | Recipients::AttackedBy(_)
            | Recipients::PlayersWho(..)
            | Recipients::RandomOpponent
            | Recipients::TargetAndCreatures(_) => {}
        }
    }
    // "Combat damage" read as any damage, and as noncombat damage.
    if let Some(combat) = matching.combat {
        for (name, combat) in [("any damage", None), ("the other damage", Some(!combat))] {
            let changed = DamageMatch {
                combat,
                ..*matching
            };
            out.push((name.to_owned(), Replaced::Damage(leak(changed))));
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
    // Those of every permanent rather than of the one it is attached to.
    if sources == AbilitySources::AttachedTo {
        out.push((
            "of every permanent".to_owned(),
            Governed::ActivateAbilities {
                sources: AbilitySources::Matching(Filter::Any),
                mana_abilities,
            },
        ));
    }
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
    // Casting alone, so that a land there may still be played.
    if let G::PlayFromZone { zones } = what {
        let spells = Filter::Any;
        return vec![("cast alone".to_owned(), G::CastFromZone { zones, spells })];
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

/// The neighbours of `PlayMatchingLandsFrom`: any land, other lands, and the other zone.
pub(super) fn matching_lands(zone: Zone, lands: Filter) -> Neighbours<Governed> {
    let mut out = vec![("any land".to_owned(), Governed::PlayLandsFrom(zone))];
    out.extend(
        (filters(lands).into_iter())
            .map(|(name, lands)| (name, Governed::PlayMatchingLandsFrom { zone, lands })),
    );
    for (name, other) in lands_from_the_other_zone(zone) {
        if let Governed::PlayLandsFrom(zone) = other {
            out.push((name, Governed::PlayMatchingLandsFrom { zone, lands }));
        }
    }
    out
}

/// The neighbour of a value a permanent chooses as it enters: of a player, an opponent; of an
/// opponent, a player; of a card type or creature type among some, any at all; or a narrower range.
pub(super) fn chosen_rewrite(rewrite: Rewrite) -> Option<(&'static str, Rewrite)> {
    match rewrite {
        Rewrite::Choose(ChosenKind::Player, among) => {
            Some(("Opponent", Rewrite::Choose(ChosenKind::Opponent, among)))
        }
        Rewrite::Choose(ChosenKind::Opponent, among) => {
            Some(("Player", Rewrite::Choose(ChosenKind::Player, among)))
        }
        Rewrite::Choose(ChosenKind::CardType, Some(_)) => {
            Some(("any card type", Rewrite::Choose(ChosenKind::CardType, None)))
        }
        Rewrite::Choose(ChosenKind::CreatureType, Some(_)) => Some((
            "any creature type",
            Rewrite::Choose(ChosenKind::CreatureType, None),
        )),
        Rewrite::Choose(ChosenKind::Number { min, max }, None) if max > min => Some((
            "narrower number range",
            Rewrite::Choose(ChosenKind::Number { min, max: max - 1 }, None),
        )),
        Rewrite::ChooseRandomNumber { min, max } if max > min => Some((
            "narrower random number range",
            Rewrite::ChooseRandomNumber { min, max: max - 1 },
        )),
        _ => None,
    }
}

/// "If a triggered ability of [sources] triggers, that ability triggers an additional time":
/// other sources, another cause, or with or without spells and the permanent that says it.
pub(super) fn triggers_again(
    sources: TriggerSources,
    cause: TriggerCause,
    spells: bool,
    another: bool,
) -> Neighbours<Governed> {
    static ANY: Filter = Filter::Any;
    let mut out: Neighbours<Governed> = Vec::new();
    // Of a dungeon's rooms only one cause makes sense.
    if let TriggerSources::DungeonRoomsYouOwn = sources {
        let what = Governed::TriggersAgain {
            sources: TriggerSources::ThisOrYourEmblem,
            cause,
            spells: false,
            another: false,
        };
        return vec![("emblems".to_owned(), what)];
    }
    let mut add = |name: String, sources, cause| {
        // Only the permanents a filter accepts are said with spells or without this one.
        let filtered = matches!(sources, TriggerSources::Permanents(_));
        let what = Governed::TriggersAgain {
            sources,
            cause,
            spells: spells && filtered,
            another: another && filtered,
        };
        out.push((name, what));
    };
    match sources {
        TriggerSources::Permanents(filter) => {
            for (name, filter) in filters(filter) {
                add(name, TriggerSources::Permanents(filter), cause);
            }
        }
        TriggerSources::ThisOrAttached(filter) => {
            for (name, filter) in filters(*filter) {
                add(name, TriggerSources::ThisOrAttached(leak(filter)), cause);
            }
            add(
                "emblems".to_owned(),
                TriggerSources::ThisOrYourEmblem,
                cause,
            );
        }
        TriggerSources::DungeonRoomsYouOwn | TriggerSources::Object(_) => {}
        // The permanent it is attached to, and those attached to it instead.
        TriggerSources::Host => {
            add(
                "this and attached".to_owned(),
                TriggerSources::ThisOrAttached(&ANY),
                cause,
            );
        }
        TriggerSources::ThisOrYourEmblem => {
            add(
                "attached".to_owned(),
                TriggerSources::ThisOrAttached(&ANY),
                cause,
            );
        }
    }
    let other = match cause {
        TriggerCause::Any => TriggerCause::PermanentEntering(&ANY),
        TriggerCause::PermanentEntering(filter) => {
            for (name, filter) in filters(*filter) {
                let cause = TriggerCause::PermanentEntering(leak(filter));
                add(format!("entering {name}"), sources, cause);
            }
            TriggerCause::Any
        }
        // Of entering alone, and of leaving in any way at all.
        TriggerCause::PermanentEnteringOrLeaving(filter) => {
            for (name, filter) in filters(*filter) {
                let cause = TriggerCause::PermanentEnteringOrLeaving(leak(filter));
                add(format!("entering or leaving {name}"), sources, cause);
            }
            TriggerCause::PermanentEntering(filter)
        }
        TriggerCause::CastOrCopySpell(filter) => {
            for (name, filter) in filters(*filter) {
                let cause = TriggerCause::CastOrCopySpell(leak(filter));
                add(format!("casting or copying {name}"), sources, cause);
            }
            TriggerCause::Any
        }
        TriggerCause::CreatureDying
        | TriggerCause::CreatureAttacking
        | TriggerCause::YouGainLife
        | TriggerCause::CardDrawn
        | TriggerCause::YourCreatureHitsPlayer => TriggerCause::Any,
    };
    add(format!("cause {other:?}"), sources, other);
    if spells || another {
        let changed = |spells, another| Governed::TriggersAgain {
            sources,
            cause,
            spells,
            another,
        };
        out.push(("spells".to_owned(), changed(!spells, another)));
        out.push(("another".to_owned(), changed(spells, !another)));
    }
    out
}

/// The neighbours of "enters tapped unless you control `n` or more [`filter`]": another count,
/// and the filter's neighbours.
pub(super) fn you_control(
    n: u8,
    filter: &'static Filter,
) -> impl Iterator<Item = (String, Rewrite)> {
    let counts = costs::unsigned(n).map(move |n| {
        (
            n.to_string(),
            Rewrite::EntersTappedUnlessYouControl(n, filter),
        )
    });
    let filters = filters(*filter)
        .into_iter()
        .map(move |(name, f)| (name, Rewrite::EntersTappedUnlessYouControl(n, leak(f))));
    counts.chain(filters)
}

/// The neighbours of a rule about some permanents, or of entries that trigger nothing for some.
pub(super) fn permanent_rules(what: Governed) -> Neighbours<Governed> {
    if let Governed::EnteringCausesNoTriggersOf { entering, sources } = what {
        let of = |entering, sources| Governed::EnteringCausesNoTriggersOf { entering, sources };
        let mut out: Neighbours<Governed> = (filters(entering).into_iter())
            .map(|(name, f)| (format!("entering {name}"), of(f, sources)))
            .collect();
        out.extend(
            (filters(sources).into_iter())
                .map(|(name, f)| (format!("sources {name}"), of(entering, f))),
        );
        out.push((
            "whoever controls the abilities".to_owned(),
            Governed::EnteringCausesNoTriggers(entering),
        ));
        return out;
    }
    let Governed::OfPermanents { permanents, rule } = what else {
        unreachable!("a rule about some permanents");
    };
    match rule {
        PermanentRule::AttackedByAtMost(limit) => costs::unsigned(limit)
            .map(|limit| {
                let rule = PermanentRule::AttackedByAtMost(limit);
                (
                    format!("attacked by at most {limit}"),
                    Governed::OfPermanents { permanents, rule },
                )
            })
            .collect(),
        PermanentRule::AttachedOnlyTo(hosts) => (filters(*hosts).into_iter())
            .map(|(name, hosts)| {
                let rule = PermanentRule::AttachedOnlyTo(leak(hosts));
                let name = format!("attached only to {name}");
                (name, Governed::OfPermanents { permanents, rule })
            })
            .collect(),
        // The permanent without the ability is a mutant of its own.
        PermanentRule::CantBeEquipped | PermanentRule::CantBeBeamedUp => Vec::new(),
        PermanentRule::ActivateAsThoughHasty
        | PermanentRule::ActivateLoyaltyTwice
        | PermanentRule::LethalDamageByPower
        | PermanentRule::SurvivesZeroLoyalty
        | PermanentRule::BoastTwice
        | PermanentRule::CantGetCounters(_)
        | PermanentRule::CantGetAnyCounters => objects_of(permanents, |permanents| {
            Governed::OfPermanents { permanents, rule }
        }),
    }
}

/// The neighbours of "can't become suspected", "can't crew Vehicles" and "can't transform": the
/// same ban on other permanents.
///
/// # Panics
///
/// For any other rule change, which no caller gives.
pub(super) fn creature_ban(what: Governed) -> Neighbours<Governed> {
    if let Governed::Crew(objects) = what {
        return super::objects_of(objects, Governed::Crew);
    }
    if let Governed::Transform(objects) = what {
        return super::objects_of(objects, Governed::Transform);
    }
    let Governed::BecomeSuspected(objects) = what else {
        unreachable!("a ban on one thing a permanent does")
    };
    super::objects_of(objects, Governed::BecomeSuspected)
}

/// `build` of each neighbour of `objects`.
pub(super) fn objects_of(
    objects: Objects,
    build: impl Fn(Objects) -> Governed,
) -> Neighbours<Governed> {
    affected(objects)
        .into_iter()
        .map(|(name, objects)| (name, build(objects)))
        .collect()
}

/// `build` of each neighbour of `filter`.
pub(super) fn filters_of(
    filter: Filter,
    build: impl Fn(Filter) -> Governed,
) -> Neighbours<Governed> {
    filters(filter)
        .into_iter()
        .map(|(name, f)| (name, build(f)))
        .collect()
}

/// The neighbours of "chooses artifact, creature, or land during their untap step": the same choice
/// without one of the types.
pub(super) fn fewer_types_to_untap(types: &[Types]) -> Neighbours<Governed> {
    if types.len() < 3 {
        return Vec::new();
    }
    (types.iter())
        .map(|&left_out| {
            let kept: Vec<Types> = (types.iter().copied())
                .filter(|&one| one != left_out)
                .collect();
            let name = format!("a choice without {left_out:?}");
            (name, Governed::UntapOnlyChosenType(kept.leak()))
        })
        .collect()
}
