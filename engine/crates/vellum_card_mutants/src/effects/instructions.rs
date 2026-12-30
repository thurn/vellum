//! The neighbouring values of a single effect instruction, with its children left alone.

use vellum_card::ManaGain;
use vellum_card::{Arrival, Attacking, CardGrant, Effect, Objects, Players, Regeneration};

use super::super::continuous::{bans_the_same_attackers, rules};
use super::super::operands::{
    alternative, amounts, chooser, counters, objects, objects_in, objects_of, player_count,
    players, preparation, recipients, zones,
};
use super::super::{Kind, LINKED, Neighbours, leak, leak_slice};

mod ante;
mod battlefield;
mod bring;
mod cards;
mod casting;
mod choices;
mod copy_spell;
mod counters;
mod damage;
mod dig;
mod exiled_instead;
mod faces;
mod flow;
mod keyword;
mod mana;
pub(in super::super) use mana::ability_products as mana_products;
mod modify;
mod next_spell;
mod pairs;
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
        Effect::Subgame | Effect::ReverseTurnOrder => {
            add(Kind::SequenceStep, "skip".to_owned(), Effect::NOTHING);
        }
        Effect::Sequence(effects) => {
            for i in 0..effects.len() {
                if choices::asks_again(&effects[i..]) {
                    continue;
                }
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
            object,
        } => flow::reflexive(condition, ability, carrying, object, &mut add),
        Effect::May { player, effect } => flow::may(player, effect, &mut add),
        Effect::Unless { effect, player, cost } => flow::unless(effect, player, cost, &mut add),
        Effect::UnlessAny { effect, .. } => {
            add(Kind::Unless, "without the unless".to_owned(), *effect);
        }
        each @ Effect::EachMayPay { .. } => flow::each_may_pay(each, &mut add),
        Effect::Repeat { player, body, stop } => flow::repeat(player, body, stop, &mut add),
        Effect::RollDie(roll) => flow::roll_die(roll, &mut add),
        each @ Effect::ForEachPlayer { .. } => flow::for_each_player(each, &mut add),
        Effect::ForEachObject { objects, effect } => flow::for_each_object(objects, effect, &mut add),
        Effect::Choose { player, among, prompt, optional, hidden } => {
            choices::choose(player, among, prompt, optional, hidden, &mut add);
        }
        Effect::ChooseCards { .. } => cards::chosen(*effect, &mut add),
        Effect::SacrificeChosen { .. } | Effect::Keep(_) => {
            sacrifice::neighbours(*effect, &mut add);
        }
        Effect::ChooseFor(o) => objects_of(o, Effect::ChooseFor, &mut add),
        Effect::ChooseAtRandom(o) => objects_of(o, Effect::ChooseAtRandom, &mut add),
        Effect::ChooseRandomUpTo { among, count } => objects_of(
            among,
            |among| Effect::ChooseRandomUpTo { among, count },
            &mut add,
        ),
        Effect::NoteLifeTotal(who) => {
            for (name, player) in chooser(who) {
                add(Kind::EffectPlayers, name, Effect::NoteLifeTotal(player));
            }
        }
        Effect::ExchangeLife { with } => modify::exchange_life(with, &mut add),
        Effect::ExchangeLifeAndPower { player, object } => {
            let build = |player, object| Effect::ExchangeLifeAndPower { player, object };
            modify::exchange_life_and_stat(player, object, build, &mut add);
        }
        Effect::ExchangeLifeAndToughness { player, object } => {
            let build = |player, object| Effect::ExchangeLifeAndToughness { player, object };
            modify::exchange_life_and_stat(player, object, build, &mut add);
        }
        Effect::ExchangeLifeBetween(players) => {
            for (name, players) in chooser(players) {
                add(Kind::EffectPlayers, name, Effect::ExchangeLifeBetween(players));
            }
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
        Effect::RegenerateThen { objects, then } => {
            objects_of(objects, |objects| Effect::RegenerateThen { objects, then }, &mut add);
            let plain = Effect::Regenerate(objects);
            add(Kind::Regeneration, "nothing follows".to_owned(), plain);
        }
        Effect::RemoveAllDamage(o) => objects_of(o, Effect::RemoveAllDamage, &mut add),
        Effect::Tap(o) => objects_of(o, Effect::Tap, &mut add),
        Effect::Untap(o) => objects_of(o, Effect::Untap, &mut add),
        Effect::SkipNextUntap(o) => objects_of(o, Effect::SkipNextUntap, &mut add),
        Effect::Unattach(o) => objects_of(o, Effect::Unattach, &mut add),
        Effect::ExchangeZones(exchange) => {
            for (name, player) in recipients(exchange.player) {
                let exchanged = vellum_card::ExchangeZones { player, ..exchange };
                add(Kind::EffectPlayers, name, Effect::ExchangeZones(exchanged));
            }
        }
        Effect::EquipPlaneswalker(o) => objects_of(o, Effect::EquipPlaneswalker, &mut add),
        Effect::ExiledInstead { objects, of } => exiled_instead::exiled_instead(objects, of, &mut add),
        Effect::ReplaceNextDraw { player, instead, lasting } => exiled_instead::replaced_draws(player, instead, lasting, &mut add),
        Effect::ReplaceUntil { replacement, duration } => exiled_instead::replaced_until(replacement, duration, &mut add),
        Effect::PhaseOut(o) => objects_of(o, Effect::PhaseOut, &mut add),
        Effect::PhaseOutUntilThisLeaves { objects, tapped } => {
            let until = |objects, tapped| Effect::PhaseOutUntilThisLeaves { objects, tapped };
            objects_of(objects, |o| until(o, tapped), &mut add);
            add(Kind::EffectObjects, "for one turn".to_owned(), Effect::PhaseOut(objects));
            add(Kind::EffectObjects, "tapped or not".to_owned(), until(objects, !tapped));
        }
        Effect::Goad(o) => objects_of(o, Effect::Goad, &mut add),
        Effect::SetPrepared { objects, prepared } => preparation(objects, prepared, &mut add),
        Effect::Exile(o) => sacrifice::removal(o, Effect::Exile, &mut add),
        Effect::DiscardCards(o) => objects_of(o, Effect::DiscardCards, &mut add),
        Effect::ExileUntilThisLeaves(o) => objects_of(o, Effect::ExileUntilThisLeaves, &mut add),
        Effect::Sacrifice(o) => sacrifice::removal(o, Effect::Sacrifice, &mut add),
        Effect::ReturnToHand(o) => objects_of(o, Effect::ReturnToHand, &mut add),
        Effect::PutIntoGraveyard(o) => objects_of(o, Effect::PutIntoGraveyard, &mut add),
        Effect::ReturnToBattlefield(o) => objects_of(o, Effect::ReturnToBattlefield, &mut add),
        Effect::ReturnTransformed { .. } => faces::return_transformed(effect, &mut add),
        Effect::ReturnTransformedAttached(how) => faces::return_attached(how, &mut add),
        Effect::PutOntoBattlefield(onto) => battlefield::put_onto(onto, &mut add),
        Effect::PutOntoAttached { put, host } => battlefield::put_attached(put, host, &mut add),
        Effect::GainGraveyardCast { objects, keyword } => {
            casting::graveyard_cast(objects, keyword, &mut add);
        }
        Effect::GrantCardAbility(granted) => {
            let grant = |cards| Effect::GrantCardAbility(CardGrant { cards, ..granted });
            objects_of(granted.cards, grant, &mut add);
        }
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
        Effect::DiscardAnyNumberAtRandom { player } => {
            for (name, player) in recipients(player) {
                let changed = Effect::DiscardAnyNumberAtRandom { player };
                add(Kind::EffectPlayers, name, changed);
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
        Effect::ShuffleTogether { players, cards } => {
            for (name, players) in recipients(players) {
                let shuffled = Effect::ShuffleTogether { players, cards };
                add(Kind::EffectPlayers, name, shuffled);
            }
            objects_of(
                cards,
                |cards| Effect::ShuffleTogether { players, cards },
                &mut add,
            );
        }
        Effect::Dig { .. } => dig::neighbours(effect, &mut add),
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
        | Effect::RevealUntil { .. }
        | Effect::Discover { .. } => {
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
        Effect::DrawUpTo { player, max } => {
            let fewer = Effect::DrawUpTo {
                player,
                max: max.saturating_sub(1),
            };
            add(Kind::Amount, "up to one fewer".to_owned(), fewer);
            let count = vellum_card::Amount::Fixed(max);
            add(
                Kind::Amount,
                "exactly that many".to_owned(),
                Effect::Draw { player, count },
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
        Effect::Assimilate(o) => battlefield::assimilate(o, &mut add),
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
            // Each owner manifests their own top card, so other manifesters can't change yours.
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
        Effect::DealDamageExcess { to, amount } => damage::excess(to, amount, &mut add),
        Effect::DealDamageUnpreventable { to, amount } => {
            damage::unpreventable(to, amount, &mut add);
        }
        Effect::RevealUntilCounted {
            player,
            filter,
            count,
            then,
        } => search::reveal_until_counted(player, filter, count, then, &mut add),
        Effect::PreventDamage {
            to,
            prevention,
            from,
            side,
            combat_only,
            then,
        } => damage::preventing(to, prevention, from, side, combat_only, then, &mut add),
        Effect::DealDamageToPlayerOrPlaneswalker { player, amount } => damage::or_walker(player, amount, &mut add),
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
        Effect::SetLife { player, to } => {
            player_count(
                player,
                to,
                |player, to| Effect::SetLife { player, to },
                &mut add,
            );
        }
        Effect::CreateTokens { .. }
        | Effect::CreateTokensTogether(..)
        | Effect::CreateTokensOfEach { .. }
        | Effect::CreateSizedTokens(_)
        | Effect::CreateTokensWithCounters(_)
        | Effect::CreateTokensBlocking(_)
        | Effect::CreateTokensAttachedToPlayer { .. } => tokens::neighbours(*effect, &mut add),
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
            tokens::unattached(*effect, &mut add);
            // "Attacking that opponent" may not be a planeswalker of theirs.
            if arrival.attacking == Some(Attacking::ThatPlayer) {
                add(
                    Kind::EffectPlayers,
                    "attacking that player or their planeswalker".to_owned(),
                    Effect::CreateCopies {
                        player,
                        of,
                        count,
                        except,
                        arrival: const { &Arrival::attacking(Players::ThatPlayer) },
                    },
                );
            }
        }
        Effect::CopySpell { .. } => copy_spell::local(*effect, &mut add),
        Effect::AddPlayerCounters { .. }
        | Effect::RemovePlayerCounters { .. }
        | Effect::MayPayAnyCounters { .. }
        | Effect::MayPay { .. } => {
            counters::player_counters(*effect, &mut add);
        }
        Effect::AddCounterOfChoice {
            objects: which,
            kinds,
        }
        | Effect::AddRandomMissingCounter {
            objects: which,
            kinds,
        } => {
            let build = |objects, kinds| {
                if matches!(effect, Effect::AddRandomMissingCounter { .. }) {
                    Effect::AddRandomMissingCounter { objects, kinds }
                } else {
                    Effect::AddCounterOfChoice { objects, kinds }
                }
            };
            objects_of(which, |which| build(which, kinds), &mut add);
            // Each offered kind in turn is another one.
            for (at, &kind) in kinds.iter().enumerate() {
                for (name, other) in counters(kind) {
                    let mut offered = kinds.to_vec();
                    offered[at] = other;
                    add(Kind::PlacedCounter, name, build(which, offered.leak()));
                }
            }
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
        Effect::AddCountersToBoth { .. } => counters::to_both(*effect, &mut add),
        Effect::PutCountersOf { from, to } => counters::counters_of(from, to, &mut add),
        Effect::MoveOneOfEachMissingCounter { from, to } => {
            counters::moved(from, to, &|from, to| Effect::MoveOneOfEachMissingCounter { from, to }, &mut add);
        }
        Effect::MoveSomeCounters { from, to } => {
            counters::moved(from, to, &|from, to| Effect::MoveSomeCounters { from, to }, &mut add);
        }
        Effect::PutOneOfEachTriggeredCounterKind(o) => {
            objects_of(o, Effect::PutOneOfEachTriggeredCounterKind, &mut add);
        }
        Effect::PutTriggeredCounters(o) => {
            objects_of(o, Effect::PutTriggeredCounters, &mut add);
        }
        Effect::AddCounterKinds { objects, kinds } => counters::kinds(objects, kinds, &mut add),
        Effect::AddCountersUpTo { .. } | Effect::EntersWithAdditional { .. } => {
            counters::up_to_and_entering(*effect, &mut add);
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
            for (name, kind) in kind.into_iter().flat_map(counters) {
                let kind = Some(kind);
                add(Kind::PlacedCounter, name, Effect::MoveCounter { kind, from, to });
            }
        }
        Effect::Mana(ManaGain::OfKind { .. } | ManaGain::Kept { .. } | ManaGain::KeptRestricted { .. } | ManaGain::OfOneColor { .. } | ManaGain::InAnyCombination { .. } | ManaGain::RestrictedCombination { .. } | ManaGain::KeptRestrictedCombination { .. } | ManaGain::TwoColors(_) | ManaGain::InAnyCombinationOf(_) | ManaGain::KeptInColors(_)) => mana::neighbours(effect, &mut add),
        Effect::Modify { .. } => modify::modify(effect, &mut add),
        Effect::ModifyByChoice(_) => modify::by_choice(effect, &mut add),
        Effect::ChangeText { .. } => modify::change_text(effect, &mut add),
        Effect::ExchangeRulesText(..) => modify::exchange_rules_text(effect, &mut add),
        Effect::SacrificeAndReturn { sacrifice, .. } => add(
            Kind::SequenceStep,
            "sacrifice without returning".to_owned(),
            Effect::Sacrifice(sacrifice),
        ),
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
        Effect::DealDamageFromExcess {from,to,amount} => add(Kind::Amount, "no excess".to_owned(), Effect::DealDamageFrom {from,to,amount}),
        Effect::DealDamageFrom {from,to,amount} => damage::from_objects(from,to,amount,&mut add),
        Effect::DealDamageToThemselves(objects) => objects_of(objects, Effect::DealDamageToThemselves, &mut add),
        Effect::DealDamageSplit { from, parts } => damage::split(from, parts, &mut add),
        Effect::DamageTargetAndCreatures { index: i, primary: p, others: o } => damage::target_and_creatures(i, p, o, &mut add),
        Effect::ReplaceDamage { matching, rewrite, duration } => damage::lasting(matching, rewrite, duration, &mut add),
        Effect::Fight(first, second) => pairs::fight(first, second, &mut add),
        Effect::MutualDamage {
            first,
            second,
            stat,
        } => pairs::mutual_damage(first, second, stat, &mut add),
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
        Effect::Attach { .. }
        | Effect::AttachToPlayer { .. }
        | Effect::PutOntoAttachedToPlayer { .. }
        | Effect::ReattachAura { .. } => {
            pairs::attach(*effect, &mut add);
        }
        Effect::PermitCast { .. } => casting::permit_cast(effect, &mut add),
        Effect::PermitCastFreeFor { .. } => casting::permit_free_for(effect, &mut add),
        Effect::MayCast { .. } => casting::may_cast(effect, &mut add),
        Effect::UntapUpTo { player, count, permanents } => pairs::untap_up_to(player, count, permanents, &mut add),
        Effect::Delay { ability, carrying, object, player } => {
            flow::delay(ability, carrying, object, player, &mut add);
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
        Effect::ControlPlayer(player, span) => turn::control_player(player, span, &mut add),
        Effect::DistributeCounters {
            objects,
            kind,
            count,
        } => counters::distributed(objects, kind, count, &mut add),
        Effect::DistributeCountersBy { .. } => counters::distributed_by(*effect, &mut add),
        Effect::MayCastUpTo { .. } => casting::may_cast_up_to(*effect, &mut add),
        Effect::AdditionalStep(_) | Effect::RestartGame { .. } | Effect::EndTurn => {
            add(Kind::SequenceStep, turn::omission(effect), Effect::NOTHING);
        }
        Effect::GrantTrigger {
            ability,
            player: Some(player),
        } => {
            for (name, player) in recipients(player) {
                let player = Some(player);
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::GrantTrigger { ability, player },
                );
            }
        }
        Effect::AdditionalStepPhases(step, n) => phases::step_phases(step, *n, &mut add),
        Effect::AdditionalPhases { .. } | Effect::PhasesAfterSecondMain(_) => {
            phases::neighbours(effect, &mut add);
        }
        Effect::ExtraTurn(player, ability) => turn::extra_turn(player, ability, &mut add),
        Effect::ItBecomes(time) => turn::other_time(time, &mut add),
        Effect::ChangeSpeed { player, by } => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::ChangeSpeed { player, by });
            }
        }
        Effect::ChangeRule { rule, duration } => {
            for (kind, name, changed) in rules(rule) {
                if duration == vellum_card::Duration::EndOfTurn
                    && bans_the_same_attackers(rule, changed.players)
                {
                    continue;
                }
                add(
                    kind,
                    name,
                    Effect::ChangeRule {
                        rule: leak(changed),
                        duration,
                    },
                );
            }
            // Its controller's next turn, in place of that of the player it is about.
            if matches!(duration, vellum_card::Duration::UntilTheirNextTurn(_)) {
                let duration = vellum_card::Duration::UntilYourNextTurn;
                add(
                    Kind::ModifyDuration,
                    format!("lasting {duration:?}"),
                    Effect::ChangeRule { rule, duration },
                );
            }
            // The turn it is created in, in place of each player's next one.
            if duration == vellum_card::Duration::DuringTheirNextTurn {
                let duration = vellum_card::Duration::EndOfTurn;
                add(
                    Kind::ModifyDuration,
                    format!("lasting {duration:?}"),
                    Effect::ChangeRule { rule, duration },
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
        Effect::Doors { .. } => faces::doors(effect, &mut add),
        // Without the choice, its first instruction alone.
        Effect::OneOf(effects) => add(Kind::Keyword, "no choice".to_owned(), effects[0]),
        Effect::TurnFaceUp(_) | Effect::TurnFaceDown(_) | Effect::Meld(_) | Effect::MeldAttacking(_) => faces::turned(effect, &mut add),
        Effect::ReturnWithLandsTapped(o) => {
            objects_of(o, Effect::ReturnWithLandsTapped, &mut add);
        }
        Effect::BecomeBlocked(_) | Effect::ReturnFlipped(_) | Effect::DealDamageByEach(..) => faces::named(effect, &mut add),
        Effect::ReattachEachToChosenOpponent(o) => objects_of(o, Effect::ReattachEachToChosenOpponent, &mut add),
        Effect::ExileLinked(o) => objects_of(o, Effect::ExileLinked, &mut add),
        Effect::Reveal(o) => objects_of(o, Effect::Reveal, &mut add),
        Effect::Explore(o) => objects_of(o, Effect::Explore, &mut add),
        Effect::Mutate(o) => objects_of(o, Effect::Mutate, &mut add),
        Effect::RemoveAllCounters(o) => objects_of(o, Effect::RemoveAllCounters, &mut add),
        Effect::RemoveAllCountersFrom(from) => damage::all_counters(from, &mut add),
        Effect::DoubleCounters { .. } | Effect::DoublePlayerCounters { .. } => {
            counters::double(*effect, &mut add);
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
        Effect::Mana(ManaGain::Choice { player, mana }) => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::Mana(ManaGain::Choice { player, mana }));
            }
        }
        Effect::Mana(ManaGain::Product { player }) => {
            for (name, player) in recipients(player) {
                add(Kind::EffectPlayers, name, Effect::Mana(ManaGain::Product { player }));
            }
        }
        Effect::FlipCoin(player) => {
            // Only a trigger on winning a flip observes which one player flipped, but both players
            // flipping changes how many coins there are.
            let other = if player == Players::EachPlayer {
                Players::You
            } else {
                Players::EachPlayer
            };
            for (name, player) in alternative(player, other) {
                add(Kind::EffectPlayers, name, Effect::FlipCoin(player));
            }
        }
        each @ Effect::LoseLifeUnlessEach { .. } => flow::lose_life_unless_each(each, &mut add),
        Effect::CumulativeUpkeep | Effect::Proliferate => {
            add(Kind::Keyword, "no effect".to_owned(), Effect::NOTHING);
        }
        Effect::Choice(choice) => choices::neighbours(choice, &mut add),
        Effect::ChooseValue { .. }
        // Who pays life is the one field, and it is the ability's controller.
        | Effect::MayPayAnyLife { .. }
        | Effect::MayPayUpTo { .. }
        | Effect::MayPayAnyTimes { .. }
        | Effect::MayPayBoundedX { .. }
        | Effect::MarkAbilityUsed
        | Effect::ChangeMana { .. }
        | Effect::GetEmblem { .. }
        // Its ability's neighbours are that ability's own.
        | Effect::GrantTrigger { player: None, .. }
        | Effect::Throw(_)
        | Effect::RollAgain
        | Effect::ForEachColor(_)
        | Effect::ForEachTarget { .. }
        | Effect::WithSavedCount(..)
        | Effect::FirstWilling(..)
        | Effect::FirstToPay { .. }
        | Effect::LinkPlayer(_)
        | Effect::ForLinkedPlayer(_)
        | Effect::OwnersPut(_)
        | Effect::LinkChosen | Effect::NoteLifeLost
        | Effect::GainLinkedLife => {}
        Effect::Bring(bring) => bring::neighbours(bring, &mut add),
    }
    out
}
