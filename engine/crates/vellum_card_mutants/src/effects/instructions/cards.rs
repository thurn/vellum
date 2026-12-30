//! The neighbours of a choice of several objects ([`Effect::ChooseCards`]).

use vellum_card::{Amount, Effect, Objects, PickLimit, Stat};

use super::super::super::Kind;
use super::super::super::operands::{amounts, chooser, objects_in, objects_of, players};

/// Another number, another set to choose from, for "any number of" exactly one or all of them in
/// place of as many as the player likes, and for a total one more or less, another characteristic
/// added up and no total at all.
#[allow(clippy::too_many_lines, reason = "one block for each pick limit")]
pub(super) fn chosen(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::ChooseCards {
        player,
        among,
        count,
        limit,
        prompt,
    } = effect
    else {
        unreachable!("only a choice of several objects has these neighbours");
    };
    let build = |among, count, limit| Effect::ChooseCards {
        player,
        among,
        count,
        limit,
        prompt,
    };
    if let PickLimit::OnePerValue(quality) = limit {
        // The count is not read, so only the limit has neighbours.
        add(
            Kind::Amount,
            "any number of them".to_owned(),
            build(among, count, PickLimit::Distinct(quality)),
        );
        add(
            Kind::Amount,
            "values that may be the same".to_owned(),
            build(among, count, PickLimit::Exactly),
        );
    } else if matches!(limit, PickLimit::OneOfEachInOrder | PickLimit::MostOfEach) {
        add(
            Kind::Amount,
            "up to one of each kind".to_owned(),
            build(among, count, PickLimit::OneOfEach),
        );
        add(
            Kind::Amount,
            "as many as there are".to_owned(),
            build(among, count, PickLimit::Exactly),
        );
    } else if limit.is_up_to() {
        add(
            Kind::Amount,
            "up to one".to_owned(),
            build(among, Amount::Fixed(1), limit),
        );
        add(
            Kind::Amount,
            "as many as there are".to_owned(),
            build(among, count, PickLimit::Exactly),
        );
    } else {
        for (name, count) in amounts(count) {
            add(Kind::Amount, name, build(among, count, limit));
        }
    }
    if limit == PickLimit::DifferentNames {
        add(
            Kind::Amount,
            "names that may be the same".to_owned(),
            build(among, count, PickLimit::UpTo),
        );
    }
    if matches!(limit, PickLimit::Distinct(_)) {
        add(
            Kind::Amount,
            "values that may be the same".to_owned(),
            build(among, count, PickLimit::UpTo),
        );
    }
    if limit == PickLimit::OneOfEach {
        add(
            Kind::Amount,
            "any of the kinds".to_owned(),
            build(among, count, PickLimit::UpTo),
        );
    }
    if let PickLimit::UpToTotal(stat, total) = limit {
        let other = if stat == Stat::ManaValue {
            Stat::Power
        } else {
            Stat::ManaValue
        };
        for (name, limit) in [
            ("no total".to_owned(), PickLimit::UpTo),
            (
                format!("total {} or less", total + 1),
                PickLimit::UpToTotal(stat, total + 1),
            ),
            (
                format!("total {} or less", total.saturating_sub(1)),
                PickLimit::UpToTotal(stat, total.saturating_sub(1)),
            ),
            (
                format!("total {other:?}"),
                PickLimit::UpToTotal(other, total),
            ),
        ] {
            add(Kind::Amount, name, build(among, count, limit));
        }
    }
    for (name, among) in objects_in(among, &|among| build(among, count, limit)) {
        add(Kind::EffectObjects, name, build(among, count, limit));
    }
}

/// The neighbours of a manifest or cloak ([`Effect::Manifest`]).
pub(super) fn manifested(m: vellum_card::Manifest, add: &mut impl FnMut(Kind, String, Effect)) {
    // Manifest and cloak differ by ward {2} on the face-down permanent.
    let other = vellum_card::Manifest {
        way: m.way.other(),
        ..m
    };
    add(
        Kind::Keyword,
        format!("{:?}", other.way),
        Effect::Manifest(other),
    );
    // Each owner manifests their own top card, so other manifesters can't change yours.
    let alternatives = match m.cards {
        Objects::LibraryTop { players: owner, .. } if *owner == m.player => chooser(m.player),
        _ => players(m.player),
    };
    if let Objects::LibraryTop { .. } = m.cards {
        let from = |cards| Effect::Manifest(vellum_card::Manifest { cards, ..m });
        objects_of(m.cards, from, add);
    }
    for (name, player) in alternatives {
        add(
            Kind::EffectPlayers,
            name,
            Effect::Manifest(vellum_card::Manifest { player, ..m }),
        );
    }
}
