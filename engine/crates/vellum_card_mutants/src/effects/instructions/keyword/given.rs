//! Neighbours of the keyword instructions that give an object or a player something: counters
//! copied, a status, a face-down exile, and what the next spell has or costs.

use vellum_card::prelude::may;
use vellum_card::{
    Effect, FaceDownEffect, KeywordEffect, Keywords, NextSpellEffect, Objects, Players,
};

use super::super::super::super::operands::{chooser, objects_in};
use super::super::super::super::{Kind, leak};
use super::other_players;

/// A copy of keyword counters that goes the other way, or that leaves out one of the keywords.
pub(super) fn copied(
    from: Objects,
    to: Objects,
    keywords: Keywords,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let copy = |from, to, keywords| {
        Effect::Keyword(leak(KeywordEffect::CopyKeywordCounters {
            from,
            to,
            keywords,
        }))
    };
    add(
        Kind::EffectObjects,
        "from and to swapped".to_owned(),
        copy(to, from, keywords),
    );
    for kind in KeywordEffect::copied_counters(keywords) {
        add(
            Kind::Keyword,
            format!("no {} counter", kind.name()),
            copy(from, to, keywords.minus(kind.keywords())),
        );
    }
}

/// The neighbours of a keyword action that gives permanents a status: other permanents.
pub(super) fn status(
    objects: Objects,
    become_it: fn(Objects) -> KeywordEffect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let effect = |objects| Effect::Keyword(leak(become_it(objects)));
    for (name, objects) in objects_in(objects, &effect) {
        add(Kind::EffectObjects, name, effect(objects));
    }
}

pub(super) fn clash(
    effect: &'static KeywordEffect,
    opponent: Players,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::Keyword,
        "may clash".to_owned(),
        may(Players::You, leak(Effect::Keyword(effect))),
    );
    for (name, opponent) in chooser(opponent) {
        let changed = KeywordEffect::Clash { opponent };
        add(Kind::EffectPlayers, name, Effect::Keyword(leak(changed)));
    }
}

/// The neighbours of each way to exile cards face down: linked to nothing for one linked to its
/// source, and seen by other players for one that some may look at.
pub(super) fn exiles_face_down(effect: FaceDownEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    if let FaceDownEffect::ExileFaceDown(which) = effect {
        exile_face_down(
            which,
            |it| KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(it)),
            Effect::Exile,
            add,
        );
    } else if let FaceDownEffect::ExileFaceDownLinked(which) = effect {
        add(
            Kind::Keyword,
            "not linked".to_owned(),
            Effect::Keyword(leak(KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDown(which),
            ))),
        );
        let down = |it| KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownLinked(it));
        exile_face_down(which, down, Effect::ExileLinked, add);
    } else if let FaceDownEffect::ExileFaceDownSeenBy { cards, viewer } = effect {
        let down =
            |cards| KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownSeenBy { cards, viewer });
        exile_face_down(cards, down, Effect::Exile, add);
        let seen_by =
            |viewer| KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownSeenBy { cards, viewer });
        other_players(viewer, seen_by, add);
    } else if let FaceDownEffect::ExileFaceDownLinkedSeenBy { cards, viewer } = effect {
        for (name, changed) in [
            (
                "not linked",
                KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownSeenBy { cards, viewer }),
            ),
            (
                "seen by no one",
                KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownLinked(cards)),
            ),
        ] {
            add(
                Kind::Keyword,
                name.to_owned(),
                Effect::Keyword(leak(changed)),
            );
        }
        let down = |cards| {
            KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownLinkedSeenBy { cards, viewer })
        };
        exile_face_down(cards, down, Effect::ExileLinked, add);
        let seen_by = |viewer| {
            KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownLinkedSeenBy { cards, viewer })
        };
        other_players(viewer, seen_by, add);
    }
}

/// The neighbours of an exile face down are the same exile face up, and of other cards.
pub(super) fn exile_face_down(
    which: Objects,
    down: impl Fn(Objects) -> KeywordEffect,
    up: fn(Objects) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(Kind::Keyword, "exile face up".to_owned(), up(which));
    let down = |o| Effect::Keyword(leak(down(o)));
    for (name, objects) in objects_in(which, &down) {
        add(Kind::EffectObjects, name, down(objects));
    }
}

/// No offer at all, another player's offer of X, or the amount on each side of a fixed one.
pub(super) fn evidence(effect: &KeywordEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no evidence".to_owned(), Effect::NOTHING);
    match *effect {
        KeywordEffect::CollectEvidenceX(player) => {
            other_players(player, KeywordEffect::CollectEvidenceX, add);
        }
        KeywordEffect::ExileAndCollectEvidence { card, n } => {
            for n in [n.wrapping_sub(1), n.saturating_add(1)] {
                let changed = KeywordEffect::ExileAndCollectEvidence { card, n };
                add(
                    Kind::Amount,
                    format!("evidence {n}"),
                    Effect::Keyword(leak(changed)),
                );
            }
        }
        _ => unreachable!("only the offers to collect evidence come here"),
    }
}

pub(super) fn suspend(objects: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no suspend".to_owned(), Effect::NOTHING);
    status(objects, KeywordEffect::GainSuspend, add);
}

pub(super) fn protection(player: Players, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no protection".to_owned(), Effect::NOTHING);
    other_players(
        player,
        |it| KeywordEffect::NextSpell(NextSpellEffect::NextSpellCantBeCountered(it)),
        add,
    );
}

/// The next spell costs what any other does, another player's next spell costs less, and the next
/// spell costs one more or one less than the card says.
pub(super) fn next_spell_cost(
    player: Players,
    less: u8,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::Keyword,
        "next spell costs as any other".to_owned(),
        Effect::NOTHING,
    );
    let costs =
        |player| KeywordEffect::NextSpell(NextSpellEffect::NextSpellCostsLess(player, less));
    other_players(player, costs, add);
    for other in [less - 1, less + 1] {
        let changed = KeywordEffect::NextSpell(NextSpellEffect::NextSpellCostsLess(player, other));
        if changed.check().is_ok() {
            add(
                Kind::Keyword,
                format!("next spell costs {{{other}}} less"),
                Effect::Keyword(leak(changed)),
            );
        }
    }
}

/// The next spell given nothing, other players' next spells, and the other keywords that pay
/// with objects.
pub(super) fn next_spell(
    player: Players,
    keyword: Keywords,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::Keyword,
        "next spell is as any other".to_owned(),
        Effect::NOTHING,
    );
    let given = |player| KeywordEffect::NextSpell(NextSpellEffect::NextSpellHas(player, keyword));
    other_players(player, given, add);
    for (name, other) in [
        ("delve", Keywords::DELVE),
        ("convoke", Keywords::CONVOKE),
        ("improvise", Keywords::IMPROVISE),
    ] {
        if other != keyword {
            let changed = Effect::Keyword(leak(KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellHas(player, other),
            )));
            add(Kind::Keyword, format!("next spell has {name}"), changed);
        }
    }
}
