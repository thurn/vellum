//! Neighbours of the choices an instruction makes ([`ChoiceEffect`]): what may be chosen in
//! secret, for which players a permanent is chosen and which permanents, which tokens may be
//! created, and which half of putting or removing a counter is done.

use vellum_card::{
    Amount, ChoiceEffect, CoinFlips, Effect, Filter, KeywordEffect, Modification, Objects, Players,
    Prompt, Purpose, ZoneSet,
};

use super::super::super::operands::{chooser, objects};
use super::super::super::targets::{Scope, filters_matching};
use super::super::super::{leak, leak_slice};
use super::super::accepted;
use super::{Kind, objects_in};

#[allow(clippy::too_many_lines, reason = "one arm per choice")]
pub(super) fn neighbours(choice: ChoiceEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match choice {
        // One type fewer to choose, each in turn.
        ChoiceEffect::ChooseSecretly { kind, among } => {
            for (i, left_out) in among.iter().enumerate() {
                let mut among = among.to_vec();
                among.remove(i);
                let among = leak_slice(among);
                let fewer = Effect::Choice(ChoiceEffect::ChooseSecretly { kind, among });
                if accepted(fewer) {
                    let name = format!("without {}", left_out.name());
                    add(Kind::SearchFilter, name, fewer);
                }
            }
        }
        ChoiceEffect::ChooseForEachPlayer {
            players,
            among,
            prompt,
        } => {
            let build = |players, among| {
                Effect::Choice(ChoiceEffect::ChooseForEachPlayer {
                    players,
                    among,
                    prompt,
                })
            };
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, among));
            let valid = |filter: Filter| accepted(build(players, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(players, changed));
            }
        }
        // It has no field to change.
        ChoiceEffect::NoteUnnotedCreatureType
        | ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
        | ChoiceEffect::ChooseLandOrNonlandRevealUntil
        | ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder
        | ChoiceEffect::EachPlayerSecretlyChoosesNumber
        | ChoiceEffect::EachPlayerRevealsSecretNumber
        | ChoiceEffect::RevealUntilCapped(_)
        | ChoiceEffect::RevealUntilMatches { .. }
        | ChoiceEffect::GreatestExiledTakesExtraTurn
        | ChoiceEffect::ChooseColors
        // A removal of other counters, or flips of other permanents, is another card.
        | ChoiceEffect::RemoveAnyCountersAmong { .. }
        | ChoiceEffect::RemoveUpToAmong { .. }
        | ChoiceEffect::RemoveAnyKindsAmong { .. }
        | ChoiceEffect::MoveCountersAmong { .. }
        | ChoiceEffect::DistributeMovedCounters { .. }
        | ChoiceEffect::FlipCoinEachPlayer { .. }
        | ChoiceEffect::DuplicateCounterKind { .. }
        | ChoiceEffect::AddOrRemoveCounterKind { .. }
        | ChoiceEffect::FlipUntilLoss
        | ChoiceEffect::FlipCoinForEach { .. }
        | ChoiceEffect::FlipPair { .. }
        // What the votes do is mutated as the effect it is.
        | ChoiceEffect::Vote { .. }
        // Its rewards are mutated as the effects they are.
        | ChoiceEffect::FlipUntilLossOrStop { .. }
        | ChoiceEffect::ChooseOneOfEach { .. }
        | ChoiceEffect::NameCardOpponentGuessesInHand { .. }
        | ChoiceEffect::PutChosenCounterKind { .. }
        | ChoiceEffect::BalanceToFewest
        // Each has only the players, filter and objects that its text names.
        | ChoiceEffect::KeepAmountSacrificeRest { .. }
        | ChoiceEffect::KeepInHandDiscardRest { .. }
        | ChoiceEffect::ExchangeChosenControl { .. }
        | ChoiceEffect::CreateCopiesForControllers { .. }
        // It has no field to change, or only the one player its text names.
        | ChoiceEffect::BidLife
        | ChoiceEffect::RedistributeLifeTotals
        | ChoiceEffect::LookThenOffer { .. }
        | ChoiceEffect::AlternateExileFromHand { .. }
        | ChoiceEffect::DistinctByOpponents(_)
        | ChoiceEffect::EachChoosesOwn { .. }
        | ChoiceEffect::DiscardOrSacrifice { .. }
        | ChoiceEffect::SacrificeFromHitThenReveal
        | ChoiceEffect::KeepSharingWithChosen => {}
        ChoiceEffect::GuessChosenManaValue { player, over } => {
            for near in [over.saturating_sub(1), over.saturating_add(1)] {
                if near != over {
                    let name = format!("over {near}");
                    let changed = Effect::Choice(ChoiceEffect::GuessChosenManaValue {
                        player,
                        over: near,
                    });
                    add(Kind::Amount, name, changed);
                }
            }
        }
        ChoiceEffect::KeepInGraveyardExileRest { players, keep } => {
            let build = |players, keep| {
                Effect::Choice(ChoiceEffect::KeepInGraveyardExileRest { players, keep })
            };
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, keep));
            for near in [keep.saturating_sub(1), keep.saturating_add(1)] {
                if near > 0 && near != keep {
                    let name = format!("keep {near}");
                    add(Kind::Amount, name, build(players, near));
                }
            }
        }
        // The same exile by other players, and with one zone fewer to choose from.
        ChoiceEffect::ExileOneOfOwn { player, zones } => {
            let build =
                |player, zones| Effect::Choice(ChoiceEffect::ExileOneOfOwn { player, zones });
            let (name, others) = if player == Players::You {
                ("each opponent", Players::EachOpponent)
            } else {
                ("you", Players::You)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, zones));
            for zone in zones.iter() {
                let fewer = build(player, zones.without(ZoneSet::of(zone)));
                if accepted(fewer) {
                    add(Kind::EffectObjects, format!("not from {zone:?}"), fewer);
                }
            }
        }
        ChoiceEffect::PutTappedFromEither {
            player,
            filter,
            zones,
        } => {
            let build = |player, filter, zones| {
                Effect::Choice(ChoiceEffect::PutTappedFromEither {
                    player,
                    filter,
                    zones,
                })
            };
            let (name, others) = if player == Players::You {
                ("each opponent", Players::EachOpponent)
            } else {
                ("you", Players::You)
            };
            add(
                Kind::EffectPlayers,
                name.to_owned(),
                build(others, filter, zones),
            );
            for zone in zones.iter() {
                let fewer = build(player, filter, zones.without(ZoneSet::of(zone)));
                if accepted(fewer) {
                    add(Kind::EffectObjects, format!("not from {zone:?}"), fewer);
                }
            }
        }
        ChoiceEffect::RevealForDestroyed { matching } => {
            let build = |matching| Effect::Choice(ChoiceEffect::RevealForDestroyed { matching });
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(matching, Scope::Card, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        // Divided as the ability's controller says instead.
        ChoiceEffect::DealDividedDamage {
            from,
            among,
            chooser,
            amount,
        } => {
            if chooser != Players::You {
                let changed = ChoiceEffect::DealDividedDamage {
                    from,
                    among,
                    chooser: Players::You,
                    amount,
                };
                add(Kind::EffectPlayers, "you".to_owned(), Effect::Choice(changed));
            }
        }
        // The ability's controller chooses instead, or nobody does.
        ChoiceEffect::OneOfBy {
            player,
            effects,
            villainous,
        } => {
            if player != Players::You {
                let changed = ChoiceEffect::OneOfBy {
                    player: Players::You,
                    effects,
                    villainous,
                };
                add(Kind::EffectPlayers, "you".to_owned(), Effect::Choice(changed));
            }
            add(Kind::Keyword, "no choice".to_owned(), effects[0]);
        }
        ChoiceEffect::FlipUntilAllHeads { with, damage } => {
            let damage = damage + 1;
            let changed = ChoiceEffect::FlipUntilAllHeads { with, damage };
            add(Kind::Amount, format!("{damage} damage"), Effect::Choice(changed));
        }
        ChoiceEffect::DraftExiled { tapped } => {
            let changed = ChoiceEffect::DraftExiled { tapped: !tapped };
            add(Kind::Amount, format!("tapped {}", !tapped), Effect::Choice(changed));
        }
        ChoiceEffect::MayRevealAnyNumberFromHand { filter } => {
            if filter != Filter::Any {
                let changed = ChoiceEffect::MayRevealAnyNumberFromHand {
                    filter: Filter::Any,
                };
                add(Kind::SearchFilter, "any card".to_owned(), Effect::Choice(changed));
            }
        }
        ChoiceEffect::RevealHandAndTopChooseBottom { player } => {
            if player != Players::EachOpponent {
                let changed = ChoiceEffect::RevealHandAndTopChooseBottom {
                    player: Players::EachOpponent,
                };
                add(
                    Kind::EffectPlayers,
                    "each opponent".to_owned(),
                    Effect::Choice(changed),
                );
            }
        }
        ChoiceEffect::ChooseByTypeSacrificeRest {
            players,
            choose_from,
            among,
            types,
        } => {
            for (name, players) in chooser(players) {
                let changed = ChoiceEffect::ChooseByTypeSacrificeRest {
                    players,
                    choose_from,
                    among,
                    types,
                };
                add(Kind::EffectPlayers, name, Effect::Choice(changed));
            }
        }
        ChoiceEffect::SacrificeInChosenOrder { players, filters } => {
            for (name, players) in chooser(players) {
                let changed = ChoiceEffect::SacrificeInChosenOrder { players, filters };
                add(Kind::EffectPlayers, name, Effect::Choice(changed));
            }
        }
        // By other players, and with each filter changed in turn.
        ChoiceEffect::SacrificeByFilters { players, filters } => {
            let build = |players, filters| {
                Effect::Choice(ChoiceEffect::SacrificeByFilters { players, filters })
            };
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, filters));
            for (i, &filter) in filters.iter().enumerate() {
                let with = |changed| {
                    let mut filters = filters.to_vec();
                    filters[i] = changed;
                    build(players, leak_slice(filters))
                };
                let valid = |changed: Filter| accepted(with(changed));
                for (name, changed) in filters_matching(filter, Scope::Battlefield, &valid) {
                    add(Kind::SearchFilter, name, with(changed));
                }
            }
        }
        ChoiceEffect::EachPlayerChoosesCreatureType { among } => {
            let build =
                |among| Effect::Choice(ChoiceEffect::EachPlayerChoosesCreatureType { among });
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { among } => {
            let build =
                |among| Effect::Choice(ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { among });
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::ChooseOneForEachPlayer {
            players,
            among,
            prompt,
        } => {
            let build = |players, among| {
                Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
                    players,
                    among,
                    prompt,
                })
            };
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, among));
            let valid = |filter: Filter| accepted(build(players, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(players, changed));
            }
        }
        ChoiceEffect::ChooseCardInEachGraveyard {
            players,
            among,
            prompt,
        } => in_each_graveyard(players, among, prompt, add),
        ChoiceEffect::ChooseOwnedFrom {
            from,
            owners,
            filter,
        } => {
            let build = |from, owners, filter| {
                Effect::Choice(ChoiceEffect::ChooseOwnedFrom {
                    from,
                    owners,
                    filter,
                })
            };
            let (name, others) = if owners == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            let changed = build(from, others, filter);
            if accepted(changed) {
                add(Kind::EffectPlayers, name.to_owned(), changed);
            }
            for (name, from) in objects(from) {
                let changed = build(from, owners, filter);
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
            let valid = |filter: Filter| accepted(build(from, owners, filter));
            for (name, changed) in filters_matching(filter, Scope::Card, &valid) {
                add(Kind::SearchFilter, name, build(from, owners, changed));
            }
        }
        ChoiceEffect::ChooseUntilUnpaid {
            chooser,
            among,
            cost,
        } => {
            for (name, among) in objects(among) {
                let changed = Effect::Choice(ChoiceEffect::ChooseUntilUnpaid {
                    chooser,
                    among,
                    cost,
                });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        // The kinds of counters among other permanents.
        ChoiceEffect::PutEachKindAmong { among, onto } => {
            for (name, among) in objects(among) {
                let changed = Effect::Choice(ChoiceEffect::PutEachKindAmong { among, onto });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        ChoiceEffect::AddCountersOfChoice {
            objects: on,
            options,
        } => {
            for (name, on) in objects(on) {
                let changed = Effect::Choice(ChoiceEffect::AddCountersOfChoice {
                    objects: on,
                    options,
                });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
            if let Some(&(kind, count)) = options.first() {
                let first = Effect::AddCounters {
                    objects: on,
                    kind,
                    count: vellum_card::Amount::Fixed(count),
                };
                if accepted(first) {
                    add(Kind::PlacedCounter, "only the first option".to_owned(), first);
                }
            }
        }
        // The kinds are read from one permanent, so only its choice can differ.
        ChoiceEffect::AdjustEachCounterKind { on } => {
            for (name, on) in objects(on) {
                let changed = Effect::Choice(ChoiceEffect::AdjustEachCounterKind { on });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        ChoiceEffect::AddEachCounterKind { to } => {
            if let vellum_card::Recipients::Permanents(on) = to {
                for (name, on) in objects(on) {
                    let changed = Effect::Choice(ChoiceEffect::AddEachCounterKind {
                        to: vellum_card::Recipients::Permanents(on),
                    });
                    if accepted(changed) {
                        add(Kind::EffectObjects, name, changed);
                    }
                }
            }
        }
        ChoiceEffect::MoveAnyNumber { from, to, kind } => {
            for (name, from) in objects(from) {
                let changed = Effect::Choice(ChoiceEffect::MoveAnyNumber { from, to, kind });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
            for (name, to) in objects(to) {
                let changed = Effect::Choice(ChoiceEffect::MoveAnyNumber { from, to, kind });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        // Each half of the choice made without asking.
        ChoiceEffect::PutOrRemoveCounter { on, kind } => {
            let count = Amount::Fixed(1);
            let put = Effect::AddCounters {
                objects: on,
                kind,
                count,
            };
            let remove = Effect::RemoveCounters {
                objects: on,
                kind: Some(kind),
                count,
                up_to: false,
            };
            for (name, half) in [("put only", put), ("removed only", remove)] {
                if accepted(half) {
                    add(Kind::SearchFilter, name.to_owned(), half);
                }
            }
        }
        // An opponent whatever this attacked, or only one it didn't attack.
        ChoiceEffect::OpponentAtRandom {
            not_attacked_last_combat: spared,
        } => {
            let other = Effect::Choice(ChoiceEffect::OpponentAtRandom {
                not_attacked_last_combat: !spared,
            });
            if accepted(other) {
                add(Kind::EffectPlayers, "any opponent".to_owned(), other);
            }
        }
        // The choice for other permanents.
        ChoiceEffect::ControlAtRandom(permanents) => {
            let random = |objects| Effect::Choice(ChoiceEffect::ControlAtRandom(objects));
            for (name, objects) in objects_in(permanents, &random) {
                add(Kind::EffectObjects, name, random(objects));
            }
        }
        ChoiceEffect::DistributeControlToOpponents(permanents) => {
            let given =
                |objects| Effect::Choice(ChoiceEffect::DistributeControlToOpponents(objects));
            for (name, objects) in objects_in(permanents, &given) {
                add(Kind::EffectObjects, name, given(objects));
            }
        }
        // The mana cost of another permanent.
        ChoiceEffect::AddManaCostOf(permanent) => {
            let of = |objects| Effect::Choice(ChoiceEffect::AddManaCostOf(objects));
            for (name, objects) in objects_in(permanent, &of) {
                add(Kind::EffectObjects, name, of(objects));
            }
        }
        ChoiceEffect::ReturnOneOf { player, among } => {
            let other = if player == Players::You {
                Players::EachOpponent
            } else {
                Players::You
            };
            let changed = Effect::Choice(ChoiceEffect::ReturnOneOf {
                player: other,
                among,
            });
            add(Kind::EffectPlayers, format!("{other:?}"), changed);
        }
        // A copy of each of them, with no choice.
        ChoiceEffect::CreateCopyOfOne { among } => {
            let each = vellum_card::effect::build::create_copy(Players::You, among);
            add(Kind::EffectObjects, "each of them".to_owned(), each);
        }
        // One that the controller alone chooses.
        ChoiceEffect::VoteForOne { among } => {
            let each = Effect::Choose {
                player: Players::You,
                among,
                prompt: Prompt::new(Purpose::Choose).most(1),
                optional: false,
                hidden: false,
            };
            add(Kind::EffectObjects, "chosen by you alone".to_owned(), each);
        }
        ChoiceEffect::ExilePiles { down, up, then } => {
            if down > 0 {
                let fewer = Effect::Choice(ChoiceEffect::ExilePiles {
                    down: down - 1,
                    up,
                    then,
                });
                add(Kind::Amount, format!("top {} face down", down - 1), fewer);
            }
            if up > 0 {
                let fewer = Effect::Choice(ChoiceEffect::ExilePiles {
                    down,
                    up: up - 1,
                    then,
                });
                add(Kind::Amount, format!("top {} face up", up - 1), fewer);
            }
        }
        ChoiceEffect::MayCopyCardThatLeft {
            objects,
            matching,
            duration,
        } => {
            let other = if duration == vellum_card::Duration::EndOfTurn {
                vellum_card::Duration::Indefinite
            } else {
                vellum_card::Duration::EndOfTurn
            };
            add(
                Kind::ModifyDuration,
                format!("{other:?}"),
                Effect::Choice(ChoiceEffect::MayCopyCardThatLeft {
                    objects,
                    matching,
                    duration: other,
                }),
            );
        }
        ChoiceEffect::ExileThroughValue { players, threshold } => {
            if threshold > 0 {
                let lower = Effect::Choice(ChoiceEffect::ExileThroughValue {
                    players,
                    threshold: threshold - 1,
                });
                add(Kind::Amount, format!("threshold {}", threshold - 1), lower);
            }
        }
        ChoiceEffect::CastWithinOrHand { card, ceiling } => {
            let _ = ceiling;
            let to_hand = Effect::ReturnToHand(card);
            add(
                Kind::EffectObjects,
                "always put into hand".to_owned(),
                to_hand,
            );
        }
        // Each way up without the choice, and the choice for other cards.
        ChoiceEffect::ReturnEitherFace(cards) => {
            let down = Effect::Keyword(leak(KeywordEffect::ReturnFaceDown(cards)));
            let halves = [
                ("face up only", Effect::ReturnToBattlefield(cards)),
                ("face down only", down),
            ];
            for (name, half) in halves {
                add(Kind::SearchFilter, name.to_owned(), half);
            }
            let either = |cards| Effect::Choice(ChoiceEffect::ReturnEitherFace(cards));
            for (name, cards) in objects_in(cards, &either) {
                add(Kind::EffectObjects, name, either(cards));
            }
        }
        ChoiceEffect::SeparatePermanents {
            separator,
            whose,
            among,
            chooser,
        } => {
            let build = |separator, among, chooser| {
                Effect::Choice(ChoiceEffect::SeparatePermanents {
                    separator,
                    whose,
                    among,
                    chooser,
                })
            };
            if separator != chooser {
                let swapped = build(chooser, among, separator);
                add(Kind::EffectPlayers, "roles swapped".to_owned(), swapped);
            }
            let valid = |filter: Filter| accepted(build(separator, filter, chooser));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(separator, changed, chooser));
            }
        }
        // By other players, and among other permanents.
        ChoiceEffect::PutCounterSacrificeRest {
            players,
            among,
            kind,
        } => {
            let build = |players, among| {
                Effect::Choice(ChoiceEffect::PutCounterSacrificeRest {
                    players,
                    among,
                    kind,
                })
            };
            for (name, players) in chooser(players) {
                add(Kind::EffectPlayers, name, build(players, among));
            }
            let valid = |filter: Filter| accepted(build(players, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(players, changed));
            }
        }
        // One pile more or fewer, and the separation of other permanents.
        ChoiceEffect::SeparatePermanentsRandom { piles, among } => {
            let build = |piles, among| {
                Effect::Choice(ChoiceEffect::SeparatePermanentsRandom { piles, among })
            };
            for (name, piles) in [("one pile more", piles + 1), ("one pile fewer", piles - 1)] {
                let changed = build(piles, among);
                if accepted(changed) {
                    add(Kind::Amount, name.to_owned(), changed);
                }
            }
            let valid = |filter: Filter| accepted(build(piles, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(piles, changed));
            }
        }
        ChoiceEffect::SeparateObjects {
            objects,
            separator,
            chooser,
            chosen_zone,
            chosen_under_chooser,
            other_zone,
        } => {
            let swapped = Effect::Choice(ChoiceEffect::SeparateObjects {
                objects,
                separator: chooser,
                chooser: separator,
                chosen_zone,
                chosen_under_chooser,
                other_zone,
            });
            if accepted(swapped) {
                add(Kind::EffectPlayers, "roles swapped".to_owned(), swapped);
            }
        }
        // One card name fewer to choose, each in turn.
        ChoiceEffect::ChooseUnchosenCardCopy(names) => {
            for (i, left_out) in names.iter().enumerate() {
                let mut names = names.to_vec();
                names.remove(i);
                let fewer = Effect::Choice(ChoiceEffect::ChooseUnchosenCardCopy(leak_slice(names)));
                if accepted(fewer) {
                    add(Kind::SearchFilter, format!("without {left_out}"), fewer);
                }
            }
        }
        // One coin fewer or more to choose at each end, and one flip fewer to win.
        ChoiceEffect::FlipCoinsRange(&flips) => {
            let at_least = CoinFlips {
                min: flips.min + 1,
                ..flips
            };
            let at_most = CoinFlips {
                max: flips.max - 1,
                ..flips
            };
            let won = flips.if_all_won.map(|(n, effect)| CoinFlips {
                if_all_won: Some((n - 1, effect)),
                ..flips
            });
            // Of a fixed number of coins, one more and one fewer.
            let coins = |n| {
                (flips.fixed().is_some()).then_some(CoinFlips {
                    min: n,
                    max: n,
                    ..flips
                })
            };
            let neighbours = [
                ("one coin more", coins(flips.max + 1)),
                ("one coin fewer", coins(flips.min - 1)),
                ("one more at least", Some(at_least)),
                ("one fewer at most", Some(at_most)),
                ("one flip fewer won", won),
            ];
            for (name, flips) in neighbours {
                let Some(flips) = flips else { continue };
                let effect = Effect::flip_coins(Box::leak(Box::new(flips)));
                if accepted(effect) {
                    add(Kind::Amount, name.to_owned(), effect);
                }
            }
        }
        // One token fewer to choose, each in turn.
        // Each option alone, with the others left out, is no longer a choice.
        ChoiceEffect::ModifyOneOf {
            objects,
            duration,
            options,
        } => {
            for i in 0..options.len() {
                let mut left = options.to_vec();
                left.remove(i);
                let fewer = Effect::Choice(ChoiceEffect::ModifyOneOf {
                    objects,
                    duration,
                    options: leak_slice(left),
                });
                if accepted(fewer) {
                    add(Kind::SearchFilter, format!("without option {i}"), fewer);
                }
            }
        }
        ChoiceEffect::CreateOneOf { tokens } => {
            for (i, left_out) in tokens.iter().enumerate() {
                let mut tokens = tokens.to_vec();
                tokens.remove(i);
                let tokens = leak_slice(tokens);
                let fewer = Effect::Choice(ChoiceEffect::CreateOneOf { tokens });
                if accepted(fewer) {
                    add(
                        Kind::SearchFilter,
                        format!("without {}", left_out.name),
                        fewer,
                    );
                }
            }
        }
    }
}

/// The other players a choice of a card in each graveyard could ask about.
fn in_each_graveyard(
    players: Players,
    among: Filter,
    prompt: Prompt,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let (name, others) = if players == Players::EachPlayer {
        ("each opponent", Players::EachOpponent)
    } else {
        ("each player", Players::EachPlayer)
    };
    let changed = Effect::Choice(ChoiceEffect::ChooseCardInEachGraveyard {
        players: others,
        among,
        prompt,
    });
    add(Kind::EffectPlayers, name.to_owned(), changed);
}

/// Whether the first of `steps` chooses a value that the next one would ask the same player for
/// without it: "Choose a basic land type. Each land you control becomes that type" does what "each
/// land you control becomes the basic land type of your choice" does
/// ([`Modification::Chosen`]), so dropping the choice changes nothing.
pub(super) fn asks_again(steps: &[Effect]) -> bool {
    let [
        Effect::ChooseValue {
            player: Players::You,
            kind: chosen,
            among: None,
        },
        Effect::Modify { modifications, .. },
        ..,
    ] = steps
    else {
        return false;
    };
    (modifications.iter())
        .any(|part| matches!(part, Modification::Chosen { kind, .. } if kind == chosen))
}

pub(super) fn choose(
    player: Players,
    among: Objects,
    prompt: Prompt,
    optional: bool,
    hidden: bool,
    add: &mut impl FnMut(Kind, String, Effect),
) {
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
