//! Neighbours of library and outside-the-game search instructions.

use vellum_card::{Amount, ByType, Effect, ExileMatch, Filter, Found, PutTo, Types};

use super::super::super::Kind;
use super::super::super::operands::{amounts, amounts_matching, conditions_matching, recipients};
use super::super::super::targets::{Scope, filters_matching};
use super::super::accepted;
use crate::leak;

#[allow(
    clippy::too_many_lines,
    reason = "one arm per search instruction, each with its filter and count"
)]
pub(super) fn neighbours(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::Wish { filter } => {
            let mut saw_any = false;
            for (name, changed) in filters_matching(filter, Scope::Card, &|f| {
                accepted(vellum_card::prelude::wish(f))
            }) {
                saw_any |= changed == Filter::Any;
                add(
                    Kind::SearchFilter,
                    name,
                    vellum_card::prelude::wish(changed),
                );
            }
            if filter != Filter::Any && !saw_any {
                add(
                    Kind::SearchFilter,
                    "filter Filter::Any".to_owned(),
                    vellum_card::prelude::wish(Filter::Any),
                );
            }
        }
        Effect::Search {
            player,
            filter,
            count,
            found,
        } => {
            let with = |filter, count| Effect::Search {
                player,
                filter,
                count,
                found,
            };
            let mut saw_any = false;
            for (name, changed) in
                filters_matching(filter, Scope::Card, &|f| accepted(with(f, count)))
            {
                saw_any |= changed == Filter::Any;
                add(Kind::SearchFilter, name, with(changed, count));
            }
            if filter != Filter::Any && !saw_any {
                add(
                    Kind::SearchFilter,
                    "filter Filter::Any".to_owned(),
                    with(Filter::Any, count),
                );
            }
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, with(filter, count));
            }
            // A card that enters with no counter.
            if let Found::TappedWithCounters { .. } = found {
                let changed = Effect::Search {
                    player,
                    filter,
                    count,
                    found: Found::OntoBattlefieldTapped,
                };
                add(
                    Kind::SearchFilter,
                    "arriving with no counter".to_owned(),
                    changed,
                );
            }
            // A card that enters with no counter, untapped as before.
            if let Found::OntoBattlefieldWithCounters { .. }
            | Found::OntoBattlefieldWithCounted { .. } = found
            {
                let changed = Effect::Search {
                    player,
                    filter,
                    count,
                    found: Found::OntoBattlefield,
                };
                add(
                    Kind::SearchFilter,
                    "arriving with no counter".to_owned(),
                    changed,
                );
            }
            // A card that goes to one of the two places without asking.
            if found == Found::RevealToHandOrGraveyard {
                for (name, found) in [
                    ("found into hand", Found::RevealToHand),
                    ("found into the graveyard", Found::IntoGraveyard),
                ] {
                    let changed = Effect::Search {
                        player,
                        filter,
                        count,
                        found,
                    };
                    add(Kind::SearchFilter, name.to_owned(), changed);
                }
            }
            // A card that enters without asking, and one offered whatever its card type.
            if let Found::MayEnterElseHand(types) = found {
                let with = |found| Effect::Search {
                    player,
                    filter,
                    count,
                    found,
                };
                let always = Found::ByType(ByType {
                    types,
                    matching: PutTo::Battlefield { tapped: false },
                    otherwise: PutTo::Hand { reveal: false },
                });
                add(
                    Kind::SearchFilter,
                    "enters unasked".to_owned(),
                    with(always),
                );
                let other = if types == types.union(Types::CREATURE) {
                    Types::LAND
                } else {
                    types.union(Types::CREATURE)
                };
                let other = with(Found::MayEnterElseHand(other));
                add(Kind::SearchFilter, "other card types".to_owned(), other);
            }
            // A card that goes to the hand whatever the condition says, or that enters tapped, and
            // one offered under another condition.
            if let Found::MayEnterInsteadOfHandIf(condition) = found {
                let with = |found| Effect::Search {
                    player,
                    filter,
                    count,
                    found,
                };
                for (name, found) in [
                    ("found into hand", Found::RevealToHand),
                    ("enters tapped", Found::MayEnterTappedIfElseHand(condition)),
                ] {
                    add(Kind::SearchFilter, name.to_owned(), with(found));
                }
                let build = |c| with(Found::MayEnterInsteadOfHandIf(leak(c)));
                for (name, changed) in conditions_matching(*condition, &|c| accepted(build(c))) {
                    add(Kind::EffectCondition, name, build(changed));
                }
            }
            // A card that goes to the hand, or onto the battlefield, whatever it is and whatever
            // was paid, one that may enter, and another condition or another kind of card.
            if let Found::EntersInsteadOfHandIf {
                condition,
                filter: kind,
            } = found
            {
                let with = |found| Effect::Search {
                    player,
                    filter,
                    count,
                    found,
                };
                for (name, found) in [
                    ("found into hand", Found::RevealToHand),
                    ("may enter", Found::MayEnterInsteadOfHandIf(condition)),
                ] {
                    add(Kind::SearchFilter, name.to_owned(), with(found));
                }
                let build =
                    |condition, filter| with(Found::EntersInsteadOfHandIf { condition, filter });
                for (name, changed) in
                    conditions_matching(*condition, &|c| accepted(build(leak(c), kind)))
                {
                    add(Kind::EffectCondition, name, build(leak(changed), kind));
                }
                add(
                    Kind::SearchFilter,
                    "any card enters".to_owned(),
                    build(condition, &Filter::Any),
                );
            }
            if let Found::ByType(places) = found {
                by_type(
                    places,
                    &|found| Effect::Search {
                        player,
                        filter,
                        count,
                        found,
                    },
                    add,
                );
            }
            // One card fewer goes to the first place.
            if let Found::SplitMany {
                count: some,
                first,
                rest,
            } = found
            {
                let changed = Effect::Search {
                    player,
                    filter,
                    count,
                    found: if some == 2 {
                        Found::Split { first, rest }
                    } else {
                        Found::SplitMany {
                            count: some - 1,
                            first,
                            rest,
                        }
                    },
                };
                add(
                    Kind::SearchFilter,
                    "one card fewer to the first place".to_owned(),
                    changed,
                );
            }
            // One card for each kind goes elsewhere.
            if let Found::OneOfEach(PutTo::Graveyard) = found {
                let changed = Effect::Search {
                    player,
                    filter,
                    count,
                    found: Found::OneOfEach(PutTo::Hand { reveal: false }),
                };
                add(Kind::SearchFilter, "found into hand".to_owned(), changed);
            }
            // A mana value one higher or lower.
            if let Found::Sorted {
                mana_value_at_most,
                then,
                otherwise,
            } = found
            {
                for (name, most) in [
                    ("mana value one higher", mana_value_at_most + 1),
                    ("mana value one lower", mana_value_at_most - 1),
                ] {
                    let changed = Effect::Search {
                        player,
                        filter,
                        count,
                        found: Found::Sorted {
                            mana_value_at_most: most,
                            then,
                            otherwise,
                        },
                    };
                    add(Kind::SearchFilter, name.to_owned(), changed);
                }
            }
            // The two places swapped.
            if let Found::Sorted {
                mana_value_at_most,
                then,
                otherwise,
            } = found
            {
                let changed = Effect::Search {
                    player,
                    filter,
                    count,
                    found: Found::Sorted {
                        mana_value_at_most,
                        then: otherwise,
                        otherwise: then,
                    },
                };
                add(Kind::SearchFilter, "places swapped".to_owned(), changed);
            }
            // A card exiled with nothing to name it later.
            if matches!(
                found,
                Found::ExileWithThis | Found::DifferentNamesExileWithThis
            ) {
                let changed = Effect::Search {
                    player,
                    filter,
                    count,
                    found: Found::Exile,
                };
                add(
                    Kind::SearchFilter,
                    "exiled with nothing".to_owned(),
                    changed,
                );
            }
            // Cards that may share a name.
            let shared = match found {
                Found::TappedSharingLandType | Found::DifferentNamesOntoBattlefieldTapped => {
                    Some(Found::OntoBattlefieldTapped)
                }
                Found::DifferentNamesOntoBattlefield => Some(Found::OntoBattlefield),
                Found::DifferentNamesExileWithThis => Some(Found::ExileWithThis),
                Found::DifferentNamesRevealToHand => Some(Found::RevealToHand),
                _ => None,
            };
            if let Some(found) = shared {
                let changed = Effect::Search {
                    player,
                    filter,
                    count,
                    found,
                };
                add(
                    Kind::SearchFilter,
                    "names that may be the same".to_owned(),
                    changed,
                );
            }
        }
        Effect::SearchZones { .. } => search_zones(effect, add),
        Effect::ExileUntil {
            player,
            matching,
            when_found,
        } => exile_until(player, matching, when_found, add),
        Effect::RevealUntil {
            player,
            filter,
            then,
        } => reveal_until(player, filter, then, add),
        Effect::Discover {
            player,
            value,
            then,
        } => discover(player, value, then, add),
        _ => unreachable!("only search instructions"),
    }
}

fn search_zones(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::SearchZones {
        searcher,
        owner,
        zones,
        filter,
        count,
        found,
        either,
    } = effect
    else {
        unreachable!("a search of zones");
    };
    let with = |filter, count| Effect::SearchZones {
        searcher,
        owner,
        zones,
        filter,
        count,
        found,
        either,
    };
    // The cards counted from a zone other than the one named.
    if let Found::ExileCounting { from } = found {
        for &other in zones.iter().filter(|&&zone| zone != from) {
            add(
                Kind::SearchFilter,
                format!("counted from the {other:?}"),
                Effect::SearchZones {
                    searcher,
                    owner,
                    zones,
                    filter,
                    count,
                    found: Found::ExileCounting { from: other },
                    either,
                },
            );
        }
    }
    // Another number of counters, or none.
    if let Found::OntoBattlefieldWithCounted {
        kind,
        count: counters,
    } = found
    {
        let counted = (amounts(*counters).into_iter()).map(|(name, count)| {
            let count = leak(count);
            (name, Found::OntoBattlefieldWithCounted { kind, count })
        });
        let none = (
            "arriving with no counter".to_owned(),
            Found::OntoBattlefield,
        );
        for (name, found) in counted.chain([none]) {
            let changed = Effect::SearchZones {
                searcher,
                owner,
                zones,
                filter,
                count,
                found,
                either,
            };
            add(Kind::Amount, name, changed);
        }
    }
    // "Library and/or graveyard" against searching both without asking.
    if either {
        add(
            Kind::SearchFilter,
            "either false".to_owned(),
            Effect::SearchZones {
                searcher,
                owner,
                zones,
                filter,
                count,
                found,
                either: false,
            },
        );
    }
    let mut saw_any = false;
    for (name, changed) in filters_matching(filter, Scope::Card, &|f| accepted(with(f, count))) {
        saw_any |= changed == Filter::Any;
        add(Kind::SearchFilter, name, with(changed, count));
    }
    if filter != Filter::Any && !saw_any {
        add(
            Kind::SearchFilter,
            "filter Filter::Any".to_owned(),
            with(Filter::Any, count),
        );
    }
    for (name, count) in amounts(count) {
        add(Kind::Amount, name, with(filter, count));
    }
}

fn exile_until(
    player: vellum_card::Players,
    matching: ExileMatch,
    when_found: &'static Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, player) in recipients(player) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::ExileUntil {
                player,
                matching,
                when_found,
            },
        );
    }
    if let ExileMatch::Cards { filter, count } = matching {
        let with = |matching| Effect::ExileUntil {
            player,
            matching,
            when_found,
        };
        let of = |filter, count| with(ExileMatch::Cards { filter, count });
        let one = ExileMatch::Card {
            filter,
            below: None,
        };
        add(
            Kind::Amount,
            "one match, whatever the amount".to_owned(),
            with(one),
        );
        for (name, changed) in filters_matching(filter, Scope::Card, &|f| accepted(of(f, count))) {
            add(Kind::SearchFilter, name, of(changed, count));
        }
    }
    if let ExileMatch::Card { filter, below } = matching {
        let with = |filter, below| Effect::ExileUntil {
            player,
            matching: ExileMatch::Card { filter, below },
            when_found,
        };
        for (name, changed) in filters_matching(filter, Scope::Card, &|f| accepted(with(f, below)))
        {
            add(Kind::SearchFilter, name, with(changed, below));
        }
        if let Some(below) = below {
            for (name, changed) in amounts_matching(below, &|b| accepted(with(filter, Some(b)))) {
                add(Kind::Amount, name, with(filter, Some(changed)));
            }
        }
    }
}

/// Another player discovers, for another value, or nothing follows of the discovered card.
fn discover(
    player: vellum_card::Players,
    value: Amount,
    then: Option<&'static Effect>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let with = |player, value, then| Effect::Discover {
        player,
        value,
        then,
    };
    for (name, player) in recipients(player) {
        add(Kind::EffectPlayers, name, with(player, value, then));
    }
    for (name, value) in amounts_matching(value, &|v| accepted(with(player, v, then))) {
        add(Kind::Amount, name, with(player, value, then));
    }
    if then.is_some() {
        let name = "nothing of the discovered card".to_owned();
        add(Kind::SequenceStep, name, with(player, value, None));
    }
}

fn reveal_until(
    player: vellum_card::Players,
    filter: Filter,
    then: Option<&'static vellum_card::Revealed>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    if let Some(&then) = then
        && then.matches > 1
    {
        add(
            Kind::Amount,
            "one match fewer".to_owned(),
            Effect::RevealUntil {
                player,
                filter,
                then: Some(leak(then.matching(then.matches - 1))),
            },
        );
    }
    if let Some(&then) = then
        && let PutTo::BattlefieldUnderYours { tapped } = then.found
    {
        add(
            Kind::EffectPlayers,
            "under the revealing player's control".to_owned(),
            Effect::RevealUntil {
                player,
                filter,
                then: Some(leak(vellum_card::Revealed {
                    found: PutTo::Battlefield { tapped },
                    ..then
                })),
            },
        );
    }
    if let Some(&then) = then
        && then.found == PutTo::BattlefieldAttacking
    {
        add(
            Kind::Destination,
            "tapped and not attacking".to_owned(),
            Effect::RevealUntil {
                player,
                filter,
                then: Some(leak(vellum_card::Revealed {
                    found: PutTo::Battlefield { tapped: true },
                    ..then
                })),
            },
        );
    }
    if let Some(&then) = then
        && let Some(sorting) = then.sorting()
    {
        let with = |found| Effect::RevealUntil {
            player,
            filter,
            then: Some(leak(vellum_card::Revealed { found, ..then })),
        };
        let sorted = |f: Filter| with(PutTo::BattlefieldIfElseHand(leak(f)));
        for (name, changed) in filters_matching(*sorting, Scope::Card, &|f| accepted(sorted(f))) {
            add(
                Kind::Destination,
                format!("enters if {name}"),
                sorted(changed),
            );
        }
        let hand = PutTo::Hand { reveal: false };
        add(
            Kind::Destination,
            "always into the hand".to_owned(),
            with(hand),
        );
    }
    for (name, player) in recipients(player) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::RevealUntil {
                player,
                filter,
                then,
            },
        );
    }
    for (name, changed) in filters_matching(filter, Scope::Card, &|f| {
        accepted(Effect::RevealUntil {
            player,
            filter: f,
            then,
        })
    }) {
        add(
            Kind::SearchFilter,
            name,
            Effect::RevealUntil {
                player,
                filter: changed,
                then,
            },
        );
    }
}

/// A found card that goes by its card type ([`Found::ByType`]): the two places swapped, and
/// creature cards counted with the cards that match.
fn by_type(
    places: ByType,
    with: &impl Fn(Found) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let ByType {
        types,
        matching,
        otherwise,
    } = places;
    let changed = |types, matching, otherwise| {
        with(Found::ByType(ByType {
            types,
            matching,
            otherwise,
        }))
    };
    add(
        Kind::SearchFilter,
        "places swapped".to_owned(),
        changed(types, otherwise, matching),
    );
    let other = if types == types.union(Types::CREATURE) {
        Types::LAND
    } else {
        types.union(Types::CREATURE)
    };
    add(
        Kind::SearchFilter,
        "other card types".to_owned(),
        changed(other, matching, otherwise),
    );
}

/// The neighbours of an [`Effect::RevealUntilCounted`]: one match whatever the count, another
/// player, and the card found entering under the revealing player's control.
#[allow(clippy::trivially_copy_pass_by_ref)] // The instruction holds the reference itself.
pub(super) fn reveal_until_counted(
    player: vellum_card::Players,
    filter: Filter,
    count: vellum_card::Amount,
    then: &'static vellum_card::Revealed,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::Amount,
        "one match, whatever the amount".to_owned(),
        Effect::RevealUntil {
            player,
            filter,
            then: Some(then),
        },
    );
    for (name, player) in recipients(player) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::RevealUntilCounted {
                player,
                filter,
                count,
                then,
            },
        );
    }
}
