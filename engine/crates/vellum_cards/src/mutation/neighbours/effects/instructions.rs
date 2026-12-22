//! The neighbouring values of a single effect instruction, with its children left alone.

use vellum_card::{Effect, Objects, Players, Regeneration};

use super::super::continuous::rules;
use super::super::operands::{
    alternative, amounts, chooser, counters, objects, objects_in, objects_of, player_count,
    players, preparation, recipients, zones,
};
use super::super::{Kind, LINKED, Neighbours, leak, leak_slice};

mod battlefield;
mod casting;
mod counters;
mod damage;
mod exiled_instead;
mod faces;
mod flow;
mod keyword;
mod mana;
pub(in super::super) use mana::ability_products as mana_products;
mod modify;
mod phases;
mod sacrifice;
mod search;
mod tokens;
mod turn;

/// The neighbours of the node `effect` itself, its children unchanged.
#[expect(
    clippy::too_many_lines,
    reason = "one arm per entry of the vocabulary that has fields to change"
)]
pub(super) fn local(effect: &'static Effect) -> Vec<(Kind, String, Effect)> {
    let mut out: Vec<(Kind, String, Effect)> = Vec::new();
    let mut add = |kind, name: String, changed: Effect| out.push((kind, name, changed));
    super::operands::instruction_players(*effect, &mut add);
    match *effect {
        Effect::Keyword(effect) => keyword::keyword(effect, &mut add),
        Effect::Subgame => add(Kind::SequenceStep, "skip".to_owned(), Effect::NOTHING),
        Effect::Sequence(effects) => {
            for i in 0..effects.len() {
                let mut steps = effects.to_vec();
                steps.remove(i);
                add(
                    Kind::SequenceStep,
                    format!("drop step {i}"),
                    Effect::Sequence(leak_slice(steps)),
                );
            }
        }
        Effect::If {
            condition,
            then,
            otherwise,
        } => {
            let build = |condition| Effect::If { condition, then, otherwise };
            for (name, changed) in super::operands::conditions_matching(condition, &|c| super::accepted(build(c))) {
                add(Kind::EffectCondition, name, build(changed));
            }
        }
        Effect::Reflexive {
            condition,
            ability,
            carrying,
        } => flow::reflexive(condition, ability, carrying, &mut add),
        Effect::May { player, effect } => flow::may(player, effect, &mut add),
        Effect::Unless { effect, .. } => {
            add(Kind::Unless, "without the unless".to_owned(), *effect);
        }
        Effect::Repeat { player, body, stop } => flow::repeat(player, body, stop, &mut add),
        Effect::RollDie(vellum_card::Roll {
            player,
            sides,
            results,
        }) => flow::roll_die(player, sides, results, &mut add),
        Effect::ForEachPlayer { players, effect } => flow::for_each_player(players, effect, &mut add),
        Effect::ForEachObject { objects, effect } => flow::for_each_object(objects, effect, &mut add),
        Effect::Choose {
            player,
            among,
            prompt,
            optional,
            hidden,
        } => {
            // A hidden pick is optional (`Malformed::Chosen`), so it is not made required.
            if !hidden {
                let name = if optional { "required" } else { "optional" };
                add(
                    Kind::ChoiceOptional,
                    name.to_owned(),
                    Effect::Choose {
                        player,
                        among,
                        prompt,
                        optional: !optional,
                        hidden,
                    },
                );
            }
            if optional {
                let name = if hidden { "revealed" } else { "hidden" };
                add(
                    Kind::ChoiceVisibility,
                    name.to_owned(),
                    Effect::Choose {
                        player,
                        among,
                        prompt,
                        optional,
                        hidden: !hidden,
                    },
                );
            }
            let choose = |among| Effect::Choose {
                player,
                among,
                prompt,
                optional,
                hidden,
            };
            for (name, among) in objects_in(among, &choose) {
                add(
                    Kind::EffectObjects,
                    name,
                    Effect::Choose {
                        player,
                        among,
                        prompt,
                        optional,
                        hidden,
                    },
                );
            }
        }
        Effect::ChooseCards {
            player,
            among,
            count,
            prompt,
        } => {
            let build = |player, count| Effect::ChooseCards {
                player,
                among,
                count,
                prompt,
            };
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, build(player, count));
            }
            let choose = |among| Effect::ChooseCards {
                player,
                among,
                count,
                prompt,
            };
            for (name, among) in objects_in(among, &choose) {
                let changed = Effect::ChooseCards {
                    player,
                    among,
                    count,
                    prompt,
                };
                add(Kind::EffectObjects, name, changed);
            }
        }
        Effect::SacrificeChosen { .. } | Effect::KeepByPowerSacrificeRest { .. } | Effect::KeepByTypeSacrificeRest { .. } => {
            sacrifice::neighbours(*effect, &mut add);
        }
        Effect::ChooseAtRandom(among) => {
            objects_of(among, Effect::ChooseAtRandom, &mut add);
        }
        Effect::LookAt { player, cards } => {
            for (name, player) in chooser(player) {
                add(Kind::EffectPlayers, name, Effect::LookAt { player, cards });
            }
            objects_of(cards, |cards| Effect::LookAt { player, cards }, &mut add);
        }
        Effect::CounterInto { spells, zone } => {
            objects_of(spells, |spells| Effect::CounterInto { spells, zone }, &mut add);
            for (name, zone) in zones(zone) {
                add(
                    Kind::Destination,
                    name,
                    Effect::CounterInto { spells, zone },
                );
            }
        }
        Effect::Destroy {
            objects: which,
            regeneration,
        } => {
            let other = match regeneration {
                Regeneration::Allowed => Regeneration::Forbidden,
                Regeneration::Forbidden => Regeneration::Allowed,
            };
            add(
                Kind::Regeneration,
                format!("Regeneration::{other:?}"),
                Effect::Destroy {
                    objects: which,
                    regeneration: other,
                },
            );
            let destroy = |objects| Effect::Destroy {
                objects,
                regeneration,
            };
            objects_of(which, destroy, &mut add);
        }
        Effect::Counter(o) => objects_of(o, Effect::Counter, &mut add),
        Effect::Regenerate(o) => objects_of(o, Effect::Regenerate, &mut add),
        Effect::Tap(o) => objects_of(o, Effect::Tap, &mut add),
        Effect::Untap(o) => objects_of(o, Effect::Untap, &mut add),
        Effect::SkipNextUntap(o) => objects_of(o, Effect::SkipNextUntap, &mut add),
        Effect::Unattach(o) => objects_of(o, Effect::Unattach, &mut add),
        Effect::ExiledInstead { objects, of } => exiled_instead::exiled_instead(objects, of, &mut add),
        Effect::PhaseOut(o) => objects_of(o, Effect::PhaseOut, &mut add),
        Effect::Goad(o) => objects_of(o, Effect::Goad, &mut add),
        Effect::SetPrepared { objects, prepared } => preparation(objects, prepared, &mut add),
        Effect::Exile(o) => sacrifice::removal(o, Effect::Exile, &mut add),
        Effect::DiscardCards(o) => objects_of(o, Effect::DiscardCards, &mut add),
        Effect::ExileUntilThisLeaves(o) => objects_of(o, Effect::ExileUntilThisLeaves, &mut add),
        Effect::Sacrifice(o) => sacrifice::removal(o, Effect::Sacrifice, &mut add),
        Effect::ReturnToHand(o) => objects_of(o, Effect::ReturnToHand, &mut add),
        Effect::PutIntoGraveyard(o) => objects_of(o, Effect::PutIntoGraveyard, &mut add),
        Effect::ReturnToBattlefield(o) => objects_of(o, Effect::ReturnToBattlefield, &mut add),
        Effect::ReturnTransformed { cards, under } => {
            objects_of(cards, |cards| Effect::ReturnTransformed { cards, under }, &mut add);
            if let Some(controller) = under {
                faces::return_under(cards, controller, &mut add);
            }
        }
        Effect::PutOntoBattlefield(onto) => battlefield::put_onto(onto, &mut add),
        Effect::GainFlashback(o) => objects_of(o, Effect::GainFlashback, &mut add),
        Effect::PutIntoLibrary {
            objects: which,
            position,
        } => {
            let put = |objects| Effect::PutIntoLibrary { objects, position };
            objects_of(which, put, &mut add);
        }
        Effect::PutBack { player, count } => {
            player_count(
                player,
                count,
                |player, count| Effect::PutBack { player, count },
                &mut add,
            );
        }
        Effect::PutAnyOnBottom { player } => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::PutAnyOnBottom { player });
            }
        }
        Effect::Shuffle { player } => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::Shuffle { player });
            }
        }
        Effect::ShuffleInto { player, cards } => {
            for (name, player) in recipients(player) {
                let shuffled = Effect::ShuffleInto { player, cards };
                add(Kind::EffectPlayers, name, shuffled);
            }
            objects_of(cards, |cards| Effect::ShuffleInto { player, cards }, &mut add);
        }
        Effect::Dig {
            player,
            look,
            take,
            top,
            top_optional,
            rest,
        } => {
            let with_take = |take| Effect::Dig { player, look, take, top, top_optional, rest };
            match take {
                vellum_card::Taken::PutIf { base, condition, instead } => {
                    let build = |c| with_take(vellum_card::Taken::PutIf { base, condition: leak(c), instead });
                    for (name, changed) in super::operands::conditions_matching(*condition, &|c| super::accepted(build(c))) {
                        add(Kind::EffectCondition, name, build(changed));
                    }
                }
                vellum_card::Taken::Choose(choose) => {
                    let build = |filter| with_take(vellum_card::Taken::Choose(leak(vellum_card::Choose { filter, ..*choose })));
                    for (name, changed) in super::super::targets::filters_matching(choose.filter, super::super::targets::Scope::Card, &|f| super::accepted(build(f))) {
                        add(Kind::SearchFilter, name, build(changed));
                    }
                }
                vellum_card::Taken::MayTakeRevealed(filter) => {
                    let build = |filter| with_take(vellum_card::Taken::MayTakeRevealed(filter));
                    for (name, changed) in super::super::targets::filters_matching(filter, super::super::targets::Scope::Card, &|f| super::accepted(build(f))) {
                        add(Kind::SearchFilter, name, build(changed));
                    }
                }
                _ => {}
            }
            player_count(
                player,
                look,
                |player, look| Effect::Dig {
                    player,
                    look,
                    take,
                    top,
                    top_optional,
                    rest,
                },
                &mut add,
            );
        }
        Effect::Fateseal {
            player,
            library,
            count,
        } => {
            player_count(
                library,
                count,
                |library, count| Effect::Fateseal {
                    player,
                    library,
                    count,
                },
                &mut add,
            );
        }
        Effect::Wish { .. }
        | Effect::Search { .. }
        | Effect::SearchZones { .. }
        | Effect::ExileUntil { .. }
        | Effect::RevealUntil { .. } => {
            search::neighbours(*effect, &mut add);
        }
        Effect::Draw { player, count } => {
            player_count(
                player,
                count,
                |player, count| Effect::Draw { player, count },
                &mut add,
            );
        }
        Effect::DiscardUpTo { player, count } => {
            player_count(
                player,
                count,
                |player, count| Effect::DiscardUpTo { player, count },
                &mut add,
            );
        }
        Effect::DiscardAtRandom { player, count } => {
            player_count(
                player,
                count,
                |player, count| Effect::DiscardAtRandom { player, count },
                &mut add,
            );
        }
        Effect::Discard { player, count } => {
            player_count(
                player,
                count,
                |player, count| Effect::Discard { player, count },
                &mut add,
            );
        }
        Effect::Mill { player, count } => player_count(
            player,
            count,
            |player, count| Effect::Mill { player, count },
            &mut add,
        ),
        Effect::Scry { player, count } => player_count(
            player,
            count,
            |player, count| Effect::Scry { player, count },
            &mut add,
        ),
        Effect::Surveil { player, count } => player_count(
            player,
            count,
            |player, count| Effect::Surveil { player, count },
            &mut add,
        ),
        Effect::Amass {
            player,
            army,
            count,
        } => player_count(
            player,
            count,
            |player, count| Effect::Amass {
                player,
                army,
                count,
            },
            &mut add,
        ),
        Effect::Airbend(o) => {
            sacrifice::removal(o, Effect::Airbend, &mut add);
            add(Kind::FreeCast, "exiled, never cast".to_owned(), Effect::Exile(o));
        }
        Effect::Earthbend { target, count } => {
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, Effect::Earthbend { target, count });
            }
            objects_of(target, |target| Effect::Earthbend { target, count }, &mut add);
        }
        Effect::Manifest(m) => {
            // Manifest and cloak differ by ward {2} on the face-down permanent.
            let other = vellum_card::Manifest { way: m.way.other(), ..m };
            add(Kind::Keyword, format!("{:?}", other.way), Effect::Manifest(other));
            // Each owner manifests their own top card if included. Adding
            // other manifesters cannot change who manifests your top card.
            let alternatives = match m.cards {
                Objects::LibraryTop { players: owner, .. } if *owner == m.player => chooser(m.player),
                _ => players(m.player),
            };
            if let Objects::LibraryTop { .. } = m.cards {
                let from = |cards| Effect::Manifest(vellum_card::Manifest { cards, ..m });
                objects_of(m.cards, from, &mut add);
            }
            for (name, player) in alternatives {
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::Manifest(vellum_card::Manifest { player, ..m }),
                );
            }
        }
        Effect::ManifestDread(player) => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::ManifestDread(player));
            }
        }
        Effect::DealDamage { to, amount } => damage::dealing(to, amount, &mut add),
        Effect::PreventDamage {
            to,
            prevention,
            from,
            side,
            combat_only,
        } => damage::preventing(to, prevention, from, side, combat_only, &mut add),
        Effect::GainLife { player, amount } => {
            player_count(
                player,
                amount,
                |player, amount| Effect::GainLife { player, amount },
                &mut add,
            );
        }
        Effect::LoseLife { player, amount } => {
            player_count(
                player,
                amount,
                |player, amount| Effect::LoseLife { player, amount },
                &mut add,
            );
        }
        Effect::CreateTokens { .. }
        | Effect::CreateSizedTokens(_) => tokens::neighbours(*effect, &mut add),
        Effect::CreateCopies {
            player,
            of,
            count,
            except,
            arrival,
        } => {
            let copies = |of, count| Effect::CreateCopies {
                player,
                of,
                count,
                except,
                arrival,
            };
            for (name, count) in super::operands::amounts_matching(count, &|n| super::accepted(copies(of, n))) {
                add(Kind::Amount, name, copies(of, count));
            }
            objects_of(of, |of| copies(of, count), &mut add);
        }
        Effect::CopySpell {
            spells,
            count,
            except,
            new_targets,
            controller,
        } => {
            let copy = |count, except, new_targets| Effect::CopySpell {
                spells,
                count,
                except,
                new_targets,
                controller,
            };
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, copy(count, except, new_targets));
            }
            let other = |spells| Effect::CopySpell {
                spells,
                count,
                except,
                new_targets,
                controller,
            };
            objects_of(spells, other, &mut add);
            add(
                Kind::CopyTargets,
                format!("new_targets {}", !new_targets),
                copy(count, except, !new_targets),
            );
            if except.is_some() {
                add(
                    Kind::CopyException,
                    "except None".to_owned(),
                    copy(count, None, new_targets),
                );
            }
        }
        Effect::AddPlayerCounters { .. }
        | Effect::MayPayAnyCounters { .. }
        | Effect::MayPay { .. } => {
            counters::player_counters(*effect, &mut add);
        }
        Effect::AddCounters {
            objects: which,
            kind,
            count: vellum_card::Amount::Divided { spec, total },
        } => counters::divided_counters(which, kind, spec, total, &mut add),
        Effect::AddCounters {
            objects: which,
            kind,
            count,
        } => {
            let build = |objects, kind, count| Effect::AddCounters {
                objects,
                kind,
                count,
            };
            objects_of(which, |which| build(which, kind, count), &mut add);
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, build(which, kind, count));
            }
            for (name, kind) in counters(kind) {
                add(Kind::PlacedCounter, name, build(which, kind, count));
            }
        }
        Effect::RemoveCounters {
            objects: which,
            kind,
            count,
            up_to,
        } => {
            let remove = |objects| Effect::RemoveCounters {
                objects,
                kind,
                count,
                up_to,
            };
            objects_of(which, remove, &mut add);
            for (name, count) in amounts(count) {
                add(
                    Kind::Amount,
                    name,
                    Effect::RemoveCounters {
                        objects: which,
                        kind,
                        count,
                        up_to,
                    },
                );
            }
        }
        // The counters of another object, put on another object.
        Effect::PutCountersOf { from, to } => {
            for (name, from) in objects_in(from, &|from| Effect::PutCountersOf { from, to }) {
                add(
                    Kind::EffectObjects,
                    format!("counters of {name}"),
                    Effect::PutCountersOf { from, to },
                );
            }
            for (name, to) in objects_in(to, &|to| Effect::PutCountersOf { from, to }) {
                add(
                    Kind::EffectObjects,
                    format!("counters on {name}"),
                    Effect::PutCountersOf { from, to },
                );
            }
        }
        // The counter moves the other way, or from or onto other objects.
        Effect::MoveCounter { kind, from, to } => {
            add(
                Kind::EffectObjects,
                "from and to swapped".to_owned(),
                Effect::MoveCounter {
                    kind,
                    from: to,
                    to: from,
                },
            );
            for (name, from) in objects_in(from, &|from| Effect::MoveCounter { kind, from, to }) {
                add(Kind::EffectObjects, format!("from {name}"), Effect::MoveCounter { kind, from, to });
            }
            for (name, to) in objects_in(to, &|to| Effect::MoveCounter { kind, from, to }) {
                add(Kind::EffectObjects, format!("to {name}"), Effect::MoveCounter { kind, from, to });
            }
            for (name, kind) in counters(kind) {
                add(Kind::PlacedCounter, name, Effect::MoveCounter { kind, from, to });
            }
        }
        Effect::AddManaOfKind { .. }
        | Effect::AddManaUntilEndOfCombat { .. }
        | Effect::AddManaOfOneColor { .. }
        | Effect::AddManaInAnyCombination { .. } => mana::neighbours(effect, &mut add),
        Effect::Modify { .. } => modify::modify(effect, &mut add),
        Effect::ChangeText { .. } => modify::change_text(effect, &mut add),
        Effect::ExchangeControl(first, second) => {
            let exchange = |first| Effect::ExchangeControl(first, second);
            objects_of(first, exchange, &mut add);
            for (name, second) in objects_in(second, &|second| Effect::ExchangeControl(first, second)) {
                add(
                    Kind::EffectObjects,
                    format!("second: {name}"),
                    Effect::ExchangeControl(first, second),
                );
            }
        }
        Effect::DealDamageFrom {from,to,amount} => damage::from_objects(from,to,amount,&mut add),
        Effect::Fight(first, second) => {
            objects_of(first, |first| Effect::Fight(first, second), &mut add);
            for (name, second) in objects_in(second, &|second| Effect::Fight(first, second)) {
                let second_name = format!("second: {name}");
                add(Kind::EffectObjects, second_name, Effect::Fight(first, second));
            }
        }
        Effect::BecomeCopy {
            objects: which,
            of,
            except,
            duration,
        } => {
            let copy = |objects, of| Effect::BecomeCopy {
                objects,
                of,
                except,
                duration,
            };
            objects_of(which, |which| copy(which, of), &mut add);
            for (name, of) in objects_in(of, &|of| copy(which, of)) {
                add(Kind::EffectObjects, format!("of: {name}"), copy(which, of));
            }
        }
        Effect::Attach { objects: which, to } => {
            objects_of(which, |objects| Effect::Attach { objects, to }, &mut add);
            for (name, to) in objects_in(to, &|to| Effect::Attach { objects: which, to }) {
                add(
                    Kind::EffectObjects,
                    format!("to: {name}"),
                    Effect::Attach { objects: which, to },
                );
            }
        }
        Effect::PermitCast { .. } => casting::permit_cast(effect, &mut add),
        Effect::MayCast { .. } => casting::may_cast(effect, &mut add),
        Effect::UntapUpTo {
            player,
            count,
            permanents,
        } => {
            for (name, count) in amounts(count) {
                add(
                    Kind::Amount,
                    name,
                    Effect::UntapUpTo {
                        player,
                        count,
                        permanents,
                    },
                );
            }
            let untap = |permanents| Effect::UntapUpTo {
                player,
                count,
                permanents,
            };
            objects_of(permanents, untap, &mut add);
        }
        Effect::Delay { ability, carrying, object } => {
            flow::delay(ability, carrying, object, &mut add);
        }
        Effect::WinGame(player) => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::WinGame(player));
            }
        }
        Effect::LoseGame(player) => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::LoseGame(player));
            }
        }
        Effect::TakeDesignation {
            player,
            designation,
        } => {
            for (name, player) in recipients(player) {
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::TakeDesignation {
                        player,
                        designation,
                    },
                );
            }
        }
        Effect::Venture { player } | Effect::VentureIntoUndercity { player } => {
            turn::venture(player, *effect, &mut add);
        }
        Effect::RingTempts(player) => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::RingTempts(player));
            }
        }
        Effect::ControlPlayer(player) => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::ControlPlayer(player));
            }
        }
        Effect::AdditionalStep(_) | Effect::RestartGame { .. } | Effect::EndTurn => {
            add(Kind::SequenceStep, turn::omission(effect), Effect::NOTHING);
        }
        Effect::AdditionalPhases { after, phases } => phases::neighbours(after, phases, &mut add),
        Effect::ExtraTurn(player, ability) => turn::extra_turn(player, ability, &mut add),
        Effect::ItBecomes(time) => turn::other_time(time, &mut add),
        Effect::ChangeSpeed { player, by } => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::ChangeSpeed { player, by });
            }
        }
        Effect::ChangeRule { rule, duration } => {
            for (kind, name, rule) in rules(rule) {
                add(
                    kind,
                    name,
                    Effect::ChangeRule {
                        rule: leak(rule),
                        duration,
                    },
                );
            }
        }
        Effect::Transform(o) => {
            faces::turned(effect, &mut add);
            objects_of(o, Effect::Transform, &mut add);
        }
        Effect::Flip(o) => {
            faces::turned(effect, &mut add);
            objects_of(o, Effect::Flip, &mut add);
        }
        Effect::Meld(_) => faces::turned(effect, &mut add),
        Effect::ExileLinked(o) => objects_of(o, Effect::ExileLinked, &mut add),
        Effect::Reveal(o) => objects_of(o, Effect::Reveal, &mut add),
        Effect::Explore(o) => objects_of(o, Effect::Explore, &mut add),
        Effect::Mutate(o) => objects_of(o, Effect::Mutate, &mut add),
        Effect::RemoveAllCounters(o) => objects_of(o, Effect::RemoveAllCounters, &mut add),
        Effect::DoubleCounters { objects, kind } => {
            counters::one_kind_doubled(objects, kind, &mut add);
            objects_of(objects, |objects| Effect::DoubleCounters { objects, kind }, &mut add);
        }
        Effect::Monstrosity(amount) => {
            for (name, amount) in amounts(amount) {
                add(Kind::Amount, name, Effect::Monstrosity(amount));
            }
        }
        Effect::Adapt(n) => {
            for n in super::super::costs::unsigned(n).filter(|&v| v >= 1) {
                add(Kind::Amount, format!("adapt {n}"), Effect::Adapt(n));
            }
        }
        Effect::OnStack(instruction) => casting::on_stack(instruction, &mut add),
        Effect::AddMana { player, mana } => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::AddMana { player, mana });
            }
        }
        Effect::AddProduct { player } => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::AddProduct { player });
            }
        }
        Effect::FlipCoin(player) => {
            // `Event::CoinFlip`'s player is not observed by any trigger, so switching one
            // player for another single player plays identically; switching between one player
            // and both players changes how many coins are flipped.
            let other = if player == Players::EachPlayer {
                Players::You
            } else {
                Players::EachPlayer
            };
            for (name, player) in alternative(player, other) {
                add(Kind::EffectPlayers, name, Effect::FlipCoin(player));
            }
        }
        Effect::CumulativeUpkeep | Effect::Proliferate => {
            add(Kind::Keyword, "no effect".to_owned(), Effect::NOTHING);
        }
        Effect::ChooseValue { .. }
        | Effect::MarkAbilityUsed
        | Effect::ChangeMana { .. }
        | Effect::GetEmblem { .. }
        // Its ability's neighbours are that ability's own.
        | Effect::GrantTrigger { .. } => {}
    }
    out
}
