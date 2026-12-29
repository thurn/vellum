//! Neighbours of the instructions that keywords define ([`KeywordEffect`]).

mod players;

use vellum_card::prelude::{may, onto_battlefield_under, put_onto_battlefield};
use vellum_card::{
    Amount, CardDef, Effect, Filter, KeywordEffect, Keywords, NextTime, Objects, Players, Zone,
};

use super::super::super::operands::{
    amounts, chooser, objects_in, player_count, players, single_in,
};
use super::super::super::targets::{Scope, filters_in};
use super::super::super::{Kind, leak};

#[allow(clippy::too_many_lines, reason = "one arm per keyword instruction")]
pub(super) fn keyword(effect: &'static KeywordEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match *effect {
        KeywordEffect::Bolster { player, count } => player_count(
            player,
            count,
            |player, count| Effect::Keyword(leak(KeywordEffect::Bolster { player, count })),
            add,
        ),
        KeywordEffect::Blight { player, count } => player_count(
            player,
            count,
            |player, count| Effect::Keyword(leak(KeywordEffect::Blight { player, count })),
            add,
        ),
        KeywordEffect::EmpowerJace(count) => {
            for (name, count) in amounts(count) {
                let changed = KeywordEffect::EmpowerJace(count);
                add(Kind::Amount, name, Effect::Keyword(leak(changed)));
            }
        }
        KeywordEffect::Connive { objects, count } => {
            for (name, count) in amounts(count) {
                let changed = KeywordEffect::Connive { objects, count };
                add(Kind::Amount, name, Effect::Keyword(leak(changed)));
            }
            let connive =
                |objects| Effect::Keyword(leak(KeywordEffect::Connive { objects, count }));
            for (name, objects) in objects_in(objects, &connive) {
                add(Kind::EffectObjects, name, connive(objects));
            }
        }
        KeywordEffect::Endure {
            objects,
            count,
            token,
        } => endure(objects, count, token, add),
        KeywordEffect::Recruit { player, token } => {
            other_players(
                player,
                |player| KeywordEffect::Recruit { player, token },
                add,
            );
        }
        KeywordEffect::Learn(player) => other_players(player, KeywordEffect::Learn, add),
        // Fabricate's neighbours are the N on each side of it.
        KeywordEffect::Fabricate { count, token } => {
            for count in [count.wrapping_sub(1), count.saturating_add(1)] {
                if count <= 5 {
                    let effect = Effect::Keyword(leak(KeywordEffect::Fabricate { count, token }));
                    add(Kind::Amount, format!("fabricate {count}"), effect);
                }
            }
        }
        // Make the clash optional, and also test another opponent expression.
        KeywordEffect::Clash { opponent } => clash(effect, opponent, add),
        // Exploit has no field to change. Soulbond fixes which two objects become paired.
        KeywordEffect::Pair { .. } | KeywordEffect::Exploit => {}
        KeywordEffect::Behold { filter } => behold(*filter, add),
        KeywordEffect::Champion { filter } => champion(*filter, add),
        KeywordEffect::WishUnrevealed { filter, to } => {
            // The card revealed into the hand instead, one that goes to the other place, and no
            // card at all.
            add(
                Kind::Destination,
                "into the hand".to_owned(),
                Effect::Wish { filter },
            );
            if to == Zone::Hand {
                add(
                    Kind::Destination,
                    "on top of the library".to_owned(),
                    Effect::Keyword(leak(KeywordEffect::WishUnrevealed {
                        filter,
                        to: Zone::Library,
                    })),
                );
            }
            add(Kind::Keyword, "no wish".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::ChooseRandomNumber { min, max } => {
            // Always the least of the numbers, and always the greatest.
            for only in [min, max] {
                let changed = KeywordEffect::ChooseRandomNumber {
                    min: only,
                    max: only,
                };
                add(
                    Kind::Amount,
                    format!("always {only}"),
                    Effect::Keyword(leak(changed)),
                );
            }
        }
        KeywordEffect::ChangeLoyalty(delta) => {
            for next in [delta.saturating_add(1), delta.saturating_sub(1)] {
                if next != delta {
                    add(
                        Kind::Amount,
                        format!("loyalty {next:+}"),
                        Effect::Keyword(leak(KeywordEffect::ChangeLoyalty(next))),
                    );
                }
            }
            add(
                Kind::Keyword,
                "no loyalty change".to_owned(),
                Effect::NOTHING,
            );
        }
        KeywordEffect::ExtraTurn(extra) => super::turn::extra_turn_with_rule(extra, add),
        KeywordEffect::Ante(ante) => super::ante::ante(*ante, add),
        KeywordEffect::IgnoreThis => {
            add(Kind::Keyword, "ignores nothing".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::ReflectPrevented => {
            add(
                Kind::Keyword,
                "deals nothing back".to_owned(),
                Effect::NOTHING,
            );
        }
        KeywordEffect::Harness => add(Kind::Keyword, "no harness".to_owned(), Effect::NOTHING),
        KeywordEffect::NoteManaSpent => {
            add(Kind::Keyword, "notes no mana".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::CopyEachAndOfferCast(_) => {
            add(Kind::Keyword, "casts no copies".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::Myriad => add(Kind::Keyword, "no myriad".to_owned(), Effect::NOTHING),
        KeywordEffect::FightPairedTokens { .. } => {
            add(
                Kind::Keyword,
                "no paired tokens".to_owned(),
                Effect::NOTHING,
            );
        }
        KeywordEffect::Mobilize { .. } => {
            add(Kind::Keyword, "no mobilize".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::Cipher => add(Kind::Keyword, "no cipher".to_owned(), Effect::NOTHING),
        KeywordEffect::ExileAndGrantCombatCast { .. } => add(
            Kind::Keyword,
            "no exiled combat cast".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::Paradigm => add(Kind::Keyword, "no paradigm".to_owned(), Effect::NOTHING),
        KeywordEffect::AuraSwap => add(Kind::Keyword, "no swap".to_owned(), Effect::NOTHING),
        KeywordEffect::DelayForCountersPut(_) => {
            add(
                Kind::Keyword,
                "the counters stay".to_owned(),
                Effect::NOTHING,
            );
        }
        KeywordEffect::Haunt => add(Kind::Keyword, "no haunt".to_owned(), Effect::NOTHING),
        KeywordEffect::Suspect(objects) => status(objects, KeywordEffect::Suspect, add),
        KeywordEffect::Unsuspect(objects) => status(objects, KeywordEffect::Unsuspect, add),
        KeywordEffect::GainSuspend(objects) => suspend(objects, add),
        KeywordEffect::GainInExile(_) => add(
            Kind::Keyword,
            "no ability in exile".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::GrantSpellAbility(_) => add(
            Kind::Keyword,
            "no spell ability".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::LinkExiled { .. } => {
            add(Kind::Keyword, "no link".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::DigBothAndFight { .. } => {
            add(
                Kind::Keyword,
                "no dig and fight".to_owned(),
                Effect::NOTHING,
            );
        }
        KeywordEffect::MoveAllCounters { from, to } => {
            super::counters::moved(
                from,
                to,
                &|from, to| Effect::Keyword(leak(KeywordEffect::MoveAllCounters { from, to })),
                add,
            );
        }
        KeywordEffect::MoveAllCountersOfKind { from, to, kind } => {
            super::counters::moved(
                from,
                to,
                &|from, to| {
                    Effect::Keyword(leak(KeywordEffect::MoveAllCountersOfKind {
                        from,
                        to,
                        kind,
                    }))
                },
                add,
            );
        }
        KeywordEffect::CopyKeywordCounters { from, to, keywords } => {
            copied(from, to, keywords, add);
        }
        KeywordEffect::NextSpellCantBeCountered(player) => protection(player, add),
        KeywordEffect::CantBeCountered(_) => {
            add(Kind::Keyword, "no protection".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::NextSpellHas(player, keyword) => next_spell(player, keyword, add),
        KeywordEffect::NextSpellCostsLess(player, less) => next_spell_cost(player, less, add),
        KeywordEffect::NextSpellFree(player, free) => super::next_spell::free(player, free, add),
        KeywordEffect::NextSpellMayFlash(next) => super::next_spell::flash(next, add),
        KeywordEffect::NextSpellHasStorm(player, mark) => {
            super::next_spell::storm(player, mark, add);
        }
        KeywordEffect::NextSpellReduction(amount) => {
            super::next_spell::reduction(amount, add);
        }
        KeywordEffect::NextSpellLifeCost => {
            add(
                Kind::Keyword,
                "next spell is as any other".to_owned(),
                Effect::NOTHING,
            );
        }
        KeywordEffect::NextSpellCascade(spells) => {
            super::next_spell::cascade(spells, add);
        }
        KeywordEffect::Players(effect) => players::neighbours(effect, add),
        KeywordEffect::PairedWith(_) => {
            add(Kind::Keyword, "no partner".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::RememberSacrificedOnSpell => {
            add(Kind::Keyword, "none remembered".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::ChooseSector => {
            add(Kind::Keyword, "no sector".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::Echo => add(Kind::Keyword, "no echo".to_owned(), Effect::NOTHING),
        KeywordEffect::CumulativeUpkeepAction(_) => add(
            Kind::Keyword,
            "no cumulative upkeep".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::Recover => add(Kind::Keyword, "no recover".to_owned(), Effect::NOTHING),
        KeywordEffect::DiscardSharingNames { player, filter } => {
            let changed = |player| KeywordEffect::DiscardSharingNames { player, filter };
            other_players(player, changed, add);
        }
        KeywordEffect::ManaOfMilledSymbols(player) => {
            other_players(player, KeywordEffect::ManaOfMilledSymbols, add);
        }
        KeywordEffect::CollectEvidenceX(_) | KeywordEffect::ExileAndCollectEvidence { .. } => {
            evidence(effect, add);
        }
        KeywordEffect::ExileFaceDown(_)
        | KeywordEffect::ExileFaceDownLinked(_)
        | KeywordEffect::ExileFaceDownSeenBy { .. }
        | KeywordEffect::ExileFaceDownLinkedSeenBy { .. } => exiles_face_down(effect, add),
        KeywordEffect::CloakShuffled(objects) => {
            // Cloaked with no shuffle, so that every player still knows which is which.
            let cloak = vellum_card::Manifest {
                player: Players::You,
                cards: objects,
                way: vellum_card::FaceDownWay::Cloak,
            };
            add(
                Kind::Keyword,
                "cloak in place".to_owned(),
                Effect::Manifest(cloak),
            );
            exile_face_down(objects, KeywordEffect::CloakShuffled, Effect::Exile, add);
        }
        KeywordEffect::ManifestShuffled(objects) => {
            // Manifested with no shuffle, so that every player still knows which is which.
            let manifest = vellum_card::Manifest {
                player: Players::You,
                cards: objects,
                way: vellum_card::FaceDownWay::Manifest,
            };
            add(
                Kind::Keyword,
                "manifest in place".to_owned(),
                Effect::Manifest(manifest),
            );
            exile_face_down(objects, KeywordEffect::ManifestShuffled, Effect::Exile, add);
        }
        KeywordEffect::CloakShuffledTapped(objects) => {
            add(
                Kind::Keyword,
                "enter untapped".to_owned(),
                Effect::Keyword(leak(KeywordEffect::CloakShuffled(objects))),
            );
            exile_face_down(
                objects,
                KeywordEffect::CloakShuffledTapped,
                Effect::Exile,
                add,
            );
        }
        KeywordEffect::Detain(objects) => status(objects, KeywordEffect::Detain, add),
        KeywordEffect::NextTime(NextTime::AdaptAsBare(objects)) => {
            let adapts = |objects| KeywordEffect::NextTime(NextTime::AdaptAsBare(objects));
            status(objects, adapts, add);
        }
        KeywordEffect::NextTime(NextTime::SkipUntapStep(player)) => {
            let skips = |player| KeywordEffect::NextTime(NextTime::SkipUntapStep(player));
            other_players(player, skips, add);
        }
        KeywordEffect::NextTime(NextTime::SkipDrawStep(player)) => {
            let skips = |player| KeywordEffect::NextTime(NextTime::SkipDrawStep(player));
            other_players(player, skips, add);
        }
        KeywordEffect::NextTime(NextTime::SkipPhase(player, phase)) => {
            let skips = |player| KeywordEffect::NextTime(NextTime::SkipPhase(player, phase));
            other_players(player, skips, add);
        }
        KeywordEffect::NextTime(NextTime::SkipTurn(player)) => {
            let skips = |player| KeywordEffect::NextTime(NextTime::SkipTurn(player));
            other_players(player, skips, add);
        }
        KeywordEffect::NextTime(
            next @ (NextTime::KeepTapped(player, types) | NextTime::KeepAllTapped(player, types)),
        ) => {
            let every = matches!(next, NextTime::KeepAllTapped(..));
            let keep = |player, types, every| {
                KeywordEffect::NextTime(if every {
                    NextTime::KeepAllTapped(player, types)
                } else {
                    NextTime::KeepTapped(player, types)
                })
            };
            let keeps = |player| keep(player, types, every);
            other_players(player, keeps, add);
            // Each card type left out on its own.
            for (kind, name) in vellum_card::Types::NAMED {
                let fewer = types.minus(*kind);
                if types.intersects(*kind) && !fewer.is_empty() {
                    let changed = keep(player, fewer, every);
                    let name = format!("untaps {}", name.to_lowercase());
                    add(Kind::Keyword, name, Effect::Keyword(leak(changed)));
                }
            }
        }
        KeywordEffect::NextTime(NextTime::TapAndSkipUntapOf { objects, player }) => {
            let taps =
                |player| KeywordEffect::NextTime(NextTime::TapAndSkipUntapOf { objects, player });
            other_players(player, taps, add);
            add(
                Kind::Keyword,
                "untaps as usual".to_owned(),
                Effect::Tap(objects),
            );
        }
        KeywordEffect::NextTime(NextTime::SkipUntapOf { objects, player }) => {
            let skips = |player| KeywordEffect::NextTime(NextTime::SkipUntapOf { objects, player });
            other_players(player, skips, add);
        }
        KeywordEffect::NextResolveToHand {
            player,
            spells,
            from,
        } => next_resolve(player, spells, from, add),
        KeywordEffect::ReturnFaceDown(objects) => {
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                Effect::ReturnToBattlefield(objects),
            );
            let down = |o| Effect::Keyword(leak(KeywordEffect::ReturnFaceDown(o)));
            for (name, objects) in objects_in(objects, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        KeywordEffect::ReturnFaceDownUnder(objects, under) => {
            let down = |objects, under| {
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownUnder(objects, under)))
            };
            add(
                Kind::PutController,
                "under owners".to_owned(),
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDown(objects))),
            );
            for (name, changed) in single_in(under, |under| down(objects, under)) {
                add(Kind::PutController, name, changed);
            }
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                put_onto_battlefield(leak(onto_battlefield_under(objects, under))),
            );
            for (name, objects) in objects_in(objects, &|o| down(o, under)) {
                add(Kind::EffectObjects, name, down(objects, under));
            }
        }
        KeywordEffect::ReturnFaceDownLand { cards, subtype } => {
            add(
                Kind::Keyword,
                "return face down as 2/2".to_owned(),
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDown(cards))),
            );
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                Effect::ReturnToBattlefield(cards),
            );
            let down = |o| {
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownLand {
                    cards: o,
                    subtype,
                }))
            };
            for (name, objects) in objects_in(cards, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        KeywordEffect::BecomeRenowned(objects) => {
            status(objects, KeywordEffect::BecomeRenowned, add);
        }
        KeywordEffect::BecomeSaddled(objects) => status(objects, KeywordEffect::BecomeSaddled, add),
        KeywordEffect::RepeatDamageWatch(objects, index) => {
            let watch =
                |objects| Effect::Keyword(leak(KeywordEffect::RepeatDamageWatch(objects, index)));
            for (name, objects) in objects_in(objects, &watch) {
                add(Kind::EffectObjects, name, watch(objects));
            }
        }
        KeywordEffect::DestroyThenDamageByPower { objects, player } => {
            let regeneration = vellum_card::Regeneration::Allowed;
            let destroy = Effect::Destroy {
                objects,
                regeneration,
            };
            add(Kind::Amount, "no damage".to_owned(), destroy);
            let of = |objects| {
                Effect::Keyword(leak(KeywordEffect::DestroyThenDamageByPower {
                    objects,
                    player,
                }))
            };
            for (name, objects) in objects_in(objects, &of) {
                add(Kind::EffectObjects, name, of(objects));
            }
            let to = |player| KeywordEffect::DestroyThenDamageByPower { objects, player };
            other_players(player, to, add);
        }
        KeywordEffect::RemoveFromCombat(objects) => {
            status(objects, KeywordEffect::RemoveFromCombat, add);
        }
        KeywordEffect::RemoveFromCombatUnblocking(objects) => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::RemoveFromCombat(objects))),
            );
            status(objects, KeywordEffect::RemoveFromCombatUnblocking, add);
        }
        KeywordEffect::EndCombatPhase => add(
            Kind::SequenceStep,
            "omit ending the combat phase".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::ReselectAttackTarget {
            attackers,
            optional,
        } => {
            add(
                Kind::SequenceStep,
                "omit reselecting what it attacks".to_owned(),
                Effect::NOTHING,
            );
            let of = |attackers| {
                Effect::Keyword(leak(KeywordEffect::ReselectAttackTarget {
                    attackers,
                    optional,
                }))
            };
            for (name, attackers) in objects_in(attackers, &of) {
                add(Kind::EffectObjects, name, of(attackers));
            }
        }
        KeywordEffect::MoveBlocker { blocker } => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::RemoveFromCombat(blocker))),
            );
        }
        KeywordEffect::Populate { player } => {
            other_players(player, |player| KeywordEffect::Populate { player }, add);
        }
        KeywordEffect::Incubate {
            player,
            count,
            token,
        } => player_count(
            player,
            count,
            |player, count| {
                Effect::Keyword(leak(KeywordEffect::Incubate {
                    player,
                    count,
                    token,
                }))
            },
            add,
        ),
        KeywordEffect::Investigate {
            player,
            count,
            token,
        } => investigate(player, count, token, add),
        KeywordEffect::InvestigateTimes {
            player,
            times,
            token,
        } => player_count(
            player,
            *times,
            |player, times| {
                Effect::Keyword(leak(KeywordEffect::InvestigateTimes {
                    player,
                    times: leak(times),
                    token,
                }))
            },
            add,
        ),
        KeywordEffect::CreateAttached { player, token, to } => {
            for (name, player) in players(player) {
                let changed = KeywordEffect::CreateAttached { player, token, to };
                add(Kind::EffectPlayers, name, Effect::Keyword(leak(changed)));
            }
            let attached =
                |to| Effect::Keyword(leak(KeywordEffect::CreateAttached { player, token, to }));
            for (name, to) in objects_in(to, &attached) {
                let changed = KeywordEffect::CreateAttached { player, token, to };
                add(
                    Kind::EffectObjects,
                    format!("to: {name}"),
                    Effect::Keyword(leak(changed)),
                );
            }
        }
    }
}

/// The neighbours of an instruction about `player` alone are the same one about other players.
fn other_players(
    player: Players,
    instruction: impl Fn(Players) -> KeywordEffect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, player) in players(player) {
        let changed = Effect::Keyword(leak(instruction(player)));
        add(Kind::EffectPlayers, name, changed);
    }
}

/// Investigate's neighbours are other players and one time fewer or more.
fn investigate(
    player: Players,
    count: u8,
    token: &'static CardDef,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let investigate = |player, count| KeywordEffect::Investigate {
        player,
        count,
        token,
    };
    other_players(player, |player| investigate(player, count), add);
    for count in [count.wrapping_sub(1), count.saturating_add(1)] {
        if count <= 5 {
            let effect = Effect::Keyword(leak(investigate(player, count)));
            add(Kind::Amount, format!("investigate {count} times"), effect);
        }
    }
}

/// The neighbours of the replacement of where a player's next spell goes: other players, other
/// spells, and spells cast from another zone.
fn next_resolve(
    player: Players,
    spells: Filter,
    from: Zone,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let to_hand = |player, spells, from| {
        Effect::Keyword(leak(KeywordEffect::NextResolveToHand {
            player,
            spells,
            from,
        }))
    };
    for (name, player) in players(player) {
        add(Kind::EffectPlayers, name, to_hand(player, spells, from));
    }
    for (name, spells) in filters_in(spells, Scope::for_zone(Zone::Stack)) {
        add(Kind::EffectObjects, name, to_hand(player, spells, from));
    }
    let (name, elsewhere) = if from == Zone::Hand {
        ("cast from a graveyard", Zone::Graveyard)
    } else {
        ("cast from a hand", Zone::Hand)
    };
    add(
        Kind::EffectObjects,
        name.to_owned(),
        to_hand(player, spells, elsewhere),
    );
}

/// Beholding's neighbours are none at all and one of another quality.
fn behold(quality: Filter, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no behold".to_owned(), Effect::NOTHING);
    for (name, filter) in filters_in(quality, Scope::for_zone(Zone::Hand)) {
        let filter = leak(filter);
        let changed = Effect::Keyword(leak(KeywordEffect::Behold { filter }));
        add(Kind::EffectObjects, name, changed);
    }
}

/// Champion's neighbours are no choice at all and another quality.
fn champion(quality: Filter, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no champion".to_owned(), Effect::NOTHING);
    for (name, filter) in filters_in(quality, Scope::for_zone(Zone::Battlefield)) {
        let filter = leak(filter);
        let changed = Effect::Keyword(leak(KeywordEffect::Champion { filter }));
        add(Kind::EffectObjects, name, changed);
    }
}

/// Endure's neighbours are the N on each side of it and other permanents.
fn endure(
    objects: Objects,
    count: Amount,
    token: &'static CardDef,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let endure = |objects, count| {
        Effect::Keyword(leak(KeywordEffect::Endure {
            objects,
            count,
            token,
        }))
    };
    for (name, count) in amounts(count) {
        add(Kind::Amount, name, endure(objects, count));
    }
    for (name, objects) in objects_in(objects, &|objects| endure(objects, count)) {
        add(Kind::EffectObjects, name, endure(objects, count));
    }
}

/// A copy of keyword counters that goes the other way, or that leaves out one of the keywords.
fn copied(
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
fn status(
    objects: Objects,
    become_it: fn(Objects) -> KeywordEffect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let effect = |objects| Effect::Keyword(leak(become_it(objects)));
    for (name, objects) in objects_in(objects, &effect) {
        add(Kind::EffectObjects, name, effect(objects));
    }
}

fn clash(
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
fn exiles_face_down(effect: &'static KeywordEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    if let KeywordEffect::ExileFaceDown(which) = *effect {
        exile_face_down(which, KeywordEffect::ExileFaceDown, Effect::Exile, add);
    } else if let KeywordEffect::ExileFaceDownLinked(which) = *effect {
        add(
            Kind::Keyword,
            "not linked".to_owned(),
            Effect::Keyword(leak(KeywordEffect::ExileFaceDown(which))),
        );
        let down = KeywordEffect::ExileFaceDownLinked;
        exile_face_down(which, down, Effect::ExileLinked, add);
    } else if let KeywordEffect::ExileFaceDownSeenBy { cards, viewer } = *effect {
        let down = |cards| KeywordEffect::ExileFaceDownSeenBy { cards, viewer };
        exile_face_down(cards, down, Effect::Exile, add);
        let seen_by = |viewer| KeywordEffect::ExileFaceDownSeenBy { cards, viewer };
        other_players(viewer, seen_by, add);
    } else if let KeywordEffect::ExileFaceDownLinkedSeenBy { cards, viewer } = *effect {
        for (name, changed) in [
            (
                "not linked",
                KeywordEffect::ExileFaceDownSeenBy { cards, viewer },
            ),
            ("seen by no one", KeywordEffect::ExileFaceDownLinked(cards)),
        ] {
            add(
                Kind::Keyword,
                name.to_owned(),
                Effect::Keyword(leak(changed)),
            );
        }
        let down = |cards| KeywordEffect::ExileFaceDownLinkedSeenBy { cards, viewer };
        exile_face_down(cards, down, Effect::ExileLinked, add);
        let seen_by = |viewer| KeywordEffect::ExileFaceDownLinkedSeenBy { cards, viewer };
        other_players(viewer, seen_by, add);
    }
}

/// The neighbours of an exile face down are the same exile face up, and of other cards.
fn exile_face_down(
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
fn evidence(effect: &KeywordEffect, add: &mut impl FnMut(Kind, String, Effect)) {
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

fn suspend(objects: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no suspend".to_owned(), Effect::NOTHING);
    status(objects, KeywordEffect::GainSuspend, add);
}

fn protection(player: Players, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no protection".to_owned(), Effect::NOTHING);
    other_players(player, KeywordEffect::NextSpellCantBeCountered, add);
}

/// The next spell costs what any other does, another player's next spell costs less, and the next
/// spell costs one more or one less than the card says.
fn next_spell_cost(player: Players, less: u8, add: &mut impl FnMut(Kind, String, Effect)) {
    add(
        Kind::Keyword,
        "next spell costs as any other".to_owned(),
        Effect::NOTHING,
    );
    let costs = |player| KeywordEffect::NextSpellCostsLess(player, less);
    other_players(player, costs, add);
    for other in [less - 1, less + 1] {
        let changed = KeywordEffect::NextSpellCostsLess(player, other);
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
fn next_spell(player: Players, keyword: Keywords, add: &mut impl FnMut(Kind, String, Effect)) {
    add(
        Kind::Keyword,
        "next spell is as any other".to_owned(),
        Effect::NOTHING,
    );
    let given = |player| KeywordEffect::NextSpellHas(player, keyword);
    other_players(player, given, add);
    for (name, other) in [
        ("delve", Keywords::DELVE),
        ("convoke", Keywords::CONVOKE),
        ("improvise", Keywords::IMPROVISE),
    ] {
        if other != keyword {
            let changed = Effect::Keyword(leak(KeywordEffect::NextSpellHas(player, other)));
            add(Kind::Keyword, format!("next spell has {name}"), changed);
        }
    }
}
