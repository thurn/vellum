//! Neighbours of the instructions that keywords define ([`KeywordEffect`]).

mod given;
mod players;

use vellum_card::prelude::{onto_battlefield_under, put_onto_battlefield};
use vellum_card::{
    Amount, CardDef, Effect, Filter, KeywordEffect, NextTime, Objects, Players, PutOnto, Zone,
};

use super::super::super::operands::{amounts, objects_in, player_count, players, single_in};
use super::super::super::targets::{Scope, filters_in};
use super::super::super::{Kind, leak};
use given::{
    clash, copied, evidence, exile_face_down, exiles_face_down, next_spell, next_spell_cost,
    protection, status, suspend,
};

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
        | KeywordEffect::Exploit
        | KeywordEffect::LookAgainForLife { .. }
        // Neither does anything outside a Planechase game, so no change to it can be seen.
        | KeywordEffect::MayPlaneswalk(_)
        | KeywordEffect::ChaosEnsues
        // Its instructions have neighbours of their own.
        | KeywordEffect::NextTime(NextTime::LoseGame { .. })
        // It already does nothing.
        | KeywordEffect::RollPlanarDie => {}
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
        KeywordEffect::NoteManaSpent | KeywordEffect::NoteManaAmountSpent => {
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
        KeywordEffect::PhaseIn(_) => add(
            Kind::Keyword,
            "stays phased out".to_owned(),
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
        KeywordEffect::Unsuspect(objects) => status(objects, KeywordEffect::Unsuspect, add),
        KeywordEffect::Ungoad(objects) => status(objects, KeywordEffect::Ungoad, add),
        KeywordEffect::GoadNamedHere => {
            add(Kind::Keyword, "goads nothing".to_owned(), Effect::NOTHING);
        }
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
        KeywordEffect::NextSpellLifeCost | KeywordEffect::NextCascadeFor(_) => {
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
        KeywordEffect::TurnFaceDownAs(objects, way) => {
            add(
                Kind::Keyword,
                "turn face down as a plain 2/2".to_owned(),
                Effect::TurnFaceDown(objects),
            );
            let down = |o| Effect::Keyword(leak(KeywordEffect::TurnFaceDownAs(o, way)));
            for (name, objects) in objects_in(objects, &down) {
                add(Kind::EffectObjects, name, down(objects));
            }
        }
        KeywordEffect::Detain(objects) => status(objects, KeywordEffect::Detain, add),
        KeywordEffect::NextTime(NextTime::AdaptAsBare(objects)) => {
            let adapts = |objects| KeywordEffect::NextTime(NextTime::AdaptAsBare(objects));
            status(objects, adapts, add);
        }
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
        KeywordEffect::ReturnFaceDownTappedAs(objects, under, way) => {
            let down = |objects, under| {
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownTappedAs(
                    objects, under, way,
                )))
            };
            add(
                Kind::Keyword,
                "return untapped as a plain 2/2".to_owned(),
                Effect::Keyword(leak(KeywordEffect::ReturnFaceDownUnder(objects, under))),
            );
            for (name, changed) in single_in(under, |under| down(objects, under)) {
                add(Kind::PutController, name, changed);
            }
            add(
                Kind::Keyword,
                "return face up".to_owned(),
                put_onto_battlefield(leak(PutOnto {
                    tapped: true,
                    ..onto_battlefield_under(objects, under)
                })),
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
        KeywordEffect::SwapWhatTheyBlock(objects) => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::RemoveFromCombat(objects))),
            );
            add(
                Kind::SequenceStep,
                "omit the exchange of blocks".to_owned(),
                Effect::NOTHING,
            );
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
        KeywordEffect::MoveAttackers { attackers, player } => {
            add(
                Kind::SequenceStep,
                "omit moving the attackers".to_owned(),
                Effect::NOTHING,
            );
            let of =
                |attackers| Effect::Keyword(leak(KeywordEffect::MoveAttackers { attackers, player }));
            for (name, attackers) in objects_in(attackers, &of) {
                add(Kind::EffectObjects, name, of(attackers));
            }
        }
        KeywordEffect::AttackAfterControl { creatures, .. } => {
            add(
                Kind::SequenceStep,
                "omit tapping it and having it attack".to_owned(),
                Effect::NOTHING,
            );
            add(
                Kind::EffectObjects,
                "tap it only".to_owned(),
                Effect::Tap(creatures),
            );
        }
        KeywordEffect::MoveBlocker { blocker } => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::RemoveFromCombat(blocker))),
            );
        }
        KeywordEffect::MayMoveBlocker { blocker } => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::RemoveFromCombat(blocker))),
            );
            add(
                Kind::EffectObjects,
                "no new block".to_owned(),
                Effect::Keyword(leak(KeywordEffect::RemoveFromCombatUnblocking(blocker))),
            );
        }
        KeywordEffect::BecomeAttacking { .. } => add(
            Kind::SequenceStep,
            "omit joining the attack".to_owned(),
            Effect::NOTHING,
        ),
        KeywordEffect::ExchangeBlockers(_) => add(
            Kind::SequenceStep,
            "omit the exchange of blockers".to_owned(),
            Effect::NOTHING,
        ),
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
