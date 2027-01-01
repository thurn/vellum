//! Neighbours of the instructions that keywords define ([`KeywordEffect`]).

mod combat;
mod designation;
mod face_down;
mod given;
mod helpers;
mod next_spell;
mod players;

use vellum_card::{Effect, KeywordEffect, NextTime, Objects, Players, Zone};

use super::super::super::operands::{amounts, objects_in, player_count, players};
use super::super::super::{Kind, leak};
use given::{clash, copied, evidence, status, suspend};
use helpers::{behold, champion, endure, investigate, next_resolve};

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
        // Keeping one more or one fewer counter is the neighbour of "all but one".
        KeywordEffect::RemoveAllBut { kind, keep } => {
            for keep in [keep.wrapping_sub(1), keep.saturating_add(1)] {
                if keep <= 5 {
                    let effect = Effect::Keyword(leak(KeywordEffect::RemoveAllBut { kind, keep }));
                    add(Kind::Amount, format!("keep {keep}"), effect);
                }
            }
        }
        KeywordEffect::Learn(player) => other_players(player, KeywordEffect::Learn, add),
        KeywordEffect::MillUntil {
            player,
            filter,
            most,
        } => {
            let until = |player| KeywordEffect::MillUntil {
                player,
                filter,
                most,
            };
            other_players(player, until, add);
            for (name, most) in amounts(most) {
                let changed = KeywordEffect::MillUntil {
                    player,
                    filter,
                    most,
                };
                add(Kind::Amount, name, Effect::Keyword(leak(changed)));
            }
        }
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
        KeywordEffect::Pair { .. }
        // Both of its fields are the card's own: what came back, and who chose for it.
        | KeywordEffect::RememberPlayer { .. }
        | KeywordEffect::Exploit
        | KeywordEffect::DoublingFlips { .. }
        | KeywordEffect::LookAgainForLife { .. }
        // Neither does anything outside a Planechase game, so no change to it can be seen.
        | KeywordEffect::MayPlaneswalk(_)
        | KeywordEffect::ChaosEnsues
        // Its instructions have neighbours of their own.
        | KeywordEffect::NextTime(NextTime::LoseGame { .. })
        // It already does nothing.
        | KeywordEffect::RollPlanarDie
        // Its number is printed on the card, and the card has no other choice to change.
        | KeywordEffect::ShuffleIntoTop { .. }
            | KeywordEffect::BuryThoseRestOnTop { .. } => {}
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
        KeywordEffect::PutFromOutsideUnrevealed { filter } => {
            // The optional form, and no card at all.
            add(
                Kind::Keyword,
                "may".to_owned(),
                Effect::Keyword(leak(KeywordEffect::WishUnrevealed {
                    filter,
                    to: Zone::Hand,
                })),
            );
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
        KeywordEffect::ExcessToController { to, amount } => {
            super::damage::excess_reported(to, amount, add);
        }
        KeywordEffect::ModifyAtRandom(by) => super::modify::at_random(by, add),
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
        KeywordEffect::MayPayToEnd(_) => {
            add(Kind::Keyword, "never ended".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::ReflectPrevented => {
            add(
                Kind::Keyword,
                "deals nothing back".to_owned(),
                Effect::NOTHING,
            );
        }
        KeywordEffect::Harness => add(Kind::Keyword, "no harness".to_owned(), Effect::NOTHING),
        KeywordEffect::NoteManaSpent
        | KeywordEffect::NoteManaAmountSpent => {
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
        KeywordEffect::PhaseIn(_) => add(
            Kind::Keyword,
            "stays phased out".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::PhaseOutUntilVisitRoll { .. } => add(
            Kind::Keyword,
            "nothing phases out".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::PhaseSwap { .. } => add(
            Kind::Keyword,
            "nothing phases".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::CombatOnly(objects) => {
            add(
                Kind::SequenceStep,
                "any creature can attack in the added combat".to_owned(),
                Effect::NOTHING,
            );
            let of = |objects| Effect::Keyword(leak(KeywordEffect::CombatOnly(objects)));
            for (name, objects) in objects_in(objects, &of) {
                add(Kind::EffectObjects, name, of(objects));
            }
        }
        KeywordEffect::Convert(objects) => status(objects, KeywordEffect::Convert, add),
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
        KeywordEffect::MoveCounters {
            from,
            to,
            kind,
            count,
        } => {
            let moving = |from, to, count| {
                Effect::Keyword(leak(KeywordEffect::MoveCounters {
                    from,
                    to,
                    kind,
                    count,
                }))
            };
            super::counters::moved(from, to, &|from, to| moving(from, to, count), add);
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, moving(from, to, count));
            }
        }
        KeywordEffect::CopyKeywordCounters { from, to, keywords } => {
            copied(from, to, keywords, add);
        }
        KeywordEffect::CantBeCountered(_) => {
            add(Kind::Keyword, "no protection".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::Players(effect) => players::neighbours(effect, add),
        KeywordEffect::PairedWith(_) => {
            add(Kind::Keyword, "no partner".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::RememberSacrificedOnSpell => {
            add(Kind::Keyword, "none remembered".to_owned(), Effect::NOTHING);
        }
        KeywordEffect::NoteNumberOnSpell(_) => {
            add(Kind::Keyword, "no number noted".to_owned(), Effect::NOTHING);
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
        KeywordEffect::CollectEvidenceX(_)
        | KeywordEffect::ExileAndCollectEvidence { .. } => {
            evidence(effect, add);
        }
        KeywordEffect::NextTime(NextTime::AdaptAsBare(objects)) => {
            let adapts = |objects| KeywordEffect::NextTime(NextTime::AdaptAsBare(objects));
            status(objects, adapts, add);
        }
        KeywordEffect::NextTime(NextTime::SurviveDestruction(objects)) => survival(objects, add),
        KeywordEffect::NextTime(NextTime::ReturnAsYouUntap(objects)) => {
            let returns = |objects| KeywordEffect::NextTime(NextTime::ReturnAsYouUntap(objects));
            status(objects, returns, add);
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
        KeywordEffect::NextTime(NextTime::SkipPhaseThisTurn(player, phase)) => {
            let skips =
                |player| KeywordEffect::NextTime(NextTime::SkipPhaseThisTurn(player, phase));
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
        KeywordEffect::NextTime(NextTime::SkipUntaps { objects, .. }) => {
            add(
                Kind::Keyword,
                "one untap step".to_owned(),
                Effect::SkipNextUntap(objects),
            );
        }
        KeywordEffect::ExileOnResolve(spells) => {
            let with = vellum_card::StackEffect::ExileOnResolveWith(
                spells,
                vellum_card::CounterKind::Time,
            );
            for (name, changed) in [
                ("exiled before it resolves", Effect::Exile(spells)),
                ("not linked", Effect::OnStack(with)),
            ] {
                add(Kind::Keyword, name.to_owned(), changed);
            }
        }
        KeywordEffect::NextResolveToHand {
            player,
            spells,
            from,
        } => next_resolve(player, spells, from, add),
        KeywordEffect::ReturnConverted(cards) => {
            add(
                Kind::Keyword,
                "return front face up".to_owned(),
                Effect::ReturnToBattlefield(cards),
            );
            let converted = |o| Effect::Keyword(leak(KeywordEffect::ReturnConverted(o)));
            for (name, cards) in objects_in(cards, &converted) {
                add(Kind::EffectObjects, name, converted(cards));
            }
        }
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
        KeywordEffect::Populate { player } => {
            other_players(player, |player| KeywordEffect::Populate { player }, add);
        }
        KeywordEffect::PopulateArriving { player, arrival } => other_players(
            player,
            |player| KeywordEffect::PopulateArriving { player, arrival },
            add,
        ),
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
        KeywordEffect::FaceDown(effect) => face_down::neighbours(effect, add),
        KeywordEffect::Combat(effect) => combat::neighbours(effect, add),
        KeywordEffect::NextSpell(effect) => next_spell::neighbours(effect, add),
        KeywordEffect::Designation(effect) => designation::neighbours(effect, add),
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

/// Other permanents that survive being destroyed, and regeneration in place of survival.
fn survival(objects: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    let survives = |objects| KeywordEffect::NextTime(NextTime::SurviveDestruction(objects));
    status(objects, survives, add);
    // Regeneration taps it too, and can be forbidden.
    add(
        Kind::Keyword,
        "regenerated".to_owned(),
        Effect::Regenerate(objects),
    );
}
