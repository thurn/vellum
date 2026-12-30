//! Neighbours of the choices an instruction makes ([`ChoiceEffect`]): what may be chosen in
//! secret, for which players a permanent is chosen and which permanents, which tokens may be
//! created, and which half of putting or removing a counter is done.

mod more;

use more::in_each_graveyard;
pub(super) use more::{asks_again, choose};

use vellum_card::{
    Amount, ChoiceEffect, CounterChoice, Effect, Filter, JointChoice, Players, Prompt, Purpose,
    Zone, ZoneSet,
};

use super::super::super::leak_slice;
use super::super::super::operands::{chooser, objects};
use super::super::super::targets::{Scope, filters_matching};
use super::super::accepted;
use super::{Kind, objects_in};

#[allow(clippy::too_many_lines, reason = "one arm per choice")]
pub(super) fn neighbours(choice: ChoiceEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match choice {
        ChoiceEffect::Joint(JointChoice::TapOneForEach {
            players,
            among,
            then,
        }) => {
            let build = |players, among| {
                Effect::Choice(ChoiceEffect::Joint(JointChoice::TapOneForEach {
                    players,
                    among,
                    then,
                }))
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
        // Who rolls. What follows the rolls is mutated as the effects it is.
        ChoiceEffect::RollGroup(vellum_card::GroupRoll {
            players,
            count,
            sides,
            bonus,
            highest_only,
            then,
        }) => {
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent rolls", Players::EachOpponent)
            } else {
                ("each player rolls", Players::EachPlayer)
            };
            let changed = Effect::Choice(ChoiceEffect::RollGroup(vellum_card::GroupRoll {
                players: others,
                count,
                sides,
                bonus,
                highest_only,
                then,
            }));
            if accepted(changed) {
                add(Kind::EffectPlayers, name.to_owned(), changed);
            }
        }
        // What each row does is mutated as the effects it is.
        ChoiceEffect::ResultTable(results) => {
            for (name, rows) in super::flow::moved_rows(results) {
                add(Kind::EffectCondition, name, Effect::result_table(rows));
            }
        }
        // It has no field to change.
        ChoiceEffect::NoteUnnotedCreatureType
        | ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
        | ChoiceEffect::ChooseLandOrNonlandRevealUntil
        | ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder
        | ChoiceEffect::EachPlayerSecretlyChoosesNumber
        | ChoiceEffect::EachPlayerRevealsSecretNumber
        | ChoiceEffect::OpponentsBidForExiled { .. }
        | ChoiceEffect::RevealUntilCapped(_)
        | ChoiceEffect::RevealUntilMatches { .. }
        | ChoiceEffect::GreatestExiledTakesExtraTurn
        | ChoiceEffect::ChooseColors
        | ChoiceEffect::RememberOpponentSecretly
        | ChoiceEffect::ChoosePermanentColorForMana(_)
        // A removal of other counters, or flips of other permanents, is another card.
        | ChoiceEffect::Counters(
            CounterChoice::RemoveAnyCountersAmong { .. }
            | CounterChoice::RemoveUpToAmong { .. }
            | CounterChoice::RemoveAnyKindsAmong { .. }
            | CounterChoice::MoveCountersAmong { .. }
            | CounterChoice::DistributeMovedCounters { .. }
            | CounterChoice::DuplicateCounterKind { .. }
            | CounterChoice::AddOrRemoveCounterKind { .. }
            | CounterChoice::PutChosenCounterKind { .. }
            | CounterChoice::TimeTravel(_),
        )
        | ChoiceEffect::FlipCoinEachPlayer { .. }
        | ChoiceEffect::FlipUntilLoss
        | ChoiceEffect::FlipCoinForEach { .. }
        | ChoiceEffect::FlipPair { .. }
        // What reads each result is mutated as the effect it is.
        | ChoiceEffect::AssignPair { .. }
        // What the votes do is mutated as the effect it is.
        | ChoiceEffect::Vote { .. }
        | ChoiceEffect::VoteForCards { .. }
        // What follows the reveal is mutated as the effects it is.
        | ChoiceEffect::SecretPlayerVote { .. }
        | ChoiceEffect::SecretBinary { .. }
        | ChoiceEffect::SecretVote { .. }
        // So is what each answer does.
        | ChoiceEffect::CollectOptions { .. }
        // So is what the mana paid does.
        | ChoiceEffect::JoinMana { .. }
        // Its rewards are mutated as the effects they are.
        | ChoiceEffect::FlipUntilLossOrStop { .. }
        | ChoiceEffect::ChooseOneOfEach { .. }
        | ChoiceEffect::NameCardOpponentGuessesInHand { .. }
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
        | ChoiceEffect::TemptWithTokens { .. }
        | ChoiceEffect::AlternateExileFromHand { .. }
        | ChoiceEffect::DistinctByOpponents(_)
        | ChoiceEffect::EachChoosesOwn { .. }
        | ChoiceEffect::EachMayChoosePermanent(_)
        | ChoiceEffect::DiscardOrSacrifice { .. }
        | ChoiceEffect::SacrificeFromHitThenReveal
        | ChoiceEffect::KeepSharingWithChosen
        | ChoiceEffect::CastCounteredInExile
        | ChoiceEffect::CopyLandsOfChosenType { .. }
        // What it offers is mutated as the effects they are.
        | ChoiceEffect::Joint(_) => {}
        ChoiceEffect::PhaseOutUnchosen { keep, except } => {
            for near in [keep.saturating_sub(1), keep.saturating_add(1)] {
                if near != keep {
                    let changed =
                        Effect::Choice(ChoiceEffect::PhaseOutUnchosen { keep: near, except });
                    add(Kind::Amount, format!("keep {near}"), changed);
                }
            }
        }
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
        ChoiceEffect::SecretNumbers { players, max } => {
            for near in [max.saturating_sub(1), max.saturating_add(1)] {
                let changed = Effect::secret_numbers(players, near);
                if near != max && accepted(changed) {
                    add(Kind::Amount, format!("1 through {near}"), changed);
                }
            }
        }
        // One of the choosers alone, by which nothing is secret.
        ChoiceEffect::SecretSelections { among, .. } => {
            let one = Effect::Choose {
                player: Players::You,
                among,
                prompt: Prompt::new(Purpose::Choose).most(1),
                optional: false,
                hidden: false,
            };
            add(Kind::EffectPlayers, "chosen by you alone".to_owned(), one);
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
        ChoiceEffect::AttachToEach {
            recipients,
            from,
            filter,
        } => {
            // "Your hand and/or graveyard": each zone left out.
            for zone in [Zone::Hand, Zone::Graveyard] {
                if from.contains(zone) && from != ZoneSet::of(zone) {
                    let changed = Effect::Choice(ChoiceEffect::AttachToEach {
                        recipients,
                        from: ZoneSet::of(zone),
                        filter,
                    });
                    add(Kind::EffectObjects, format!("from {zone:?} alone"), changed);
                }
            }
        }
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
        ChoiceEffect::Counters(CounterChoice::PutEachKindAmong { among, onto }) => {
            for (name, among) in objects(among) {
                let changed = counters(CounterChoice::PutEachKindAmong { among, onto });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        ChoiceEffect::Counters(CounterChoice::AddCountersOfChoice {
            objects: on,
            options,
        }) => {
            for (name, on) in objects(on) {
                let changed = counters(CounterChoice::AddCountersOfChoice {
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
        ChoiceEffect::Counters(CounterChoice::AdjustEachCounterKind { on }) => {
            for (name, on) in objects(on) {
                let changed = counters(CounterChoice::AdjustEachCounterKind { on });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        ChoiceEffect::Counters(CounterChoice::AddEachCounterKind { to }) => {
            if let vellum_card::Recipients::Permanents(on) = to {
                for (name, on) in objects(on) {
                    let changed = counters(CounterChoice::AddEachCounterKind {
                        to: vellum_card::Recipients::Permanents(on),
                    });
                    if accepted(changed) {
                        add(Kind::EffectObjects, name, changed);
                    }
                }
            }
        }
        ChoiceEffect::Counters(CounterChoice::MoveAnyNumber { from, to, kind }) => {
            for (name, from) in objects(from) {
                let changed = counters(CounterChoice::MoveAnyNumber { from, to, kind });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
            for (name, to) in objects(to) {
                let changed = counters(CounterChoice::MoveAnyNumber { from, to, kind });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        // Each half of the choice made without asking.
        ChoiceEffect::Counters(CounterChoice::PutOrRemoveCounter { on, kind }) => {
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
        other @ (ChoiceEffect::OpponentAtRandom { .. }
        | ChoiceEffect::OtherOpponentAtRandom
        | ChoiceEffect::PlayerAtRandom
        | ChoiceEffect::AddOneCounterEach(_)
        | ChoiceEffect::ChooseWithMostLife(_)
        | ChoiceEffect::DealDamageToCreatureOrPlayer { .. }
        | ChoiceEffect::ControlAtRandom(_)
        | ChoiceEffect::DistributeControlToOpponents(_)
        | ChoiceEffect::AddManaCostOf(_)
        | ChoiceEffect::ReturnOneOf { .. }
        | ChoiceEffect::CreateCopyOfOne { .. }
        | ChoiceEffect::VoteForOne { .. }
        | ChoiceEffect::SecretCreatureVote
        | ChoiceEffect::ExilePiles { .. }
        | ChoiceEffect::MayCopyCardThatLeft { .. }
        | ChoiceEffect::ExileThroughValue { .. }
        | ChoiceEffect::CastWithinOrHand { .. }
        | ChoiceEffect::ReturnEitherFace(_)
        | ChoiceEffect::SeparatePermanents { .. }
        | ChoiceEffect::Counters(CounterChoice::PutCounterSacrificeRest { .. })
        | ChoiceEffect::SeparatePermanentsRandom { .. }
        | ChoiceEffect::SeparateObjects { .. }
        | ChoiceEffect::LeftRight(_)
        | ChoiceEffect::ChooseUnchosenCardCopy(_)
        | ChoiceEffect::GuessAbove { .. }
        | ChoiceEffect::GuessUnused { .. }
        | ChoiceEffect::FlipCoinsRange(_)
        | ChoiceEffect::ModifyOneOf { .. }
        | ChoiceEffect::CreateOneOf { .. }) => more::later_neighbours(other, add),
    }
}

/// The instruction that makes this choice about counters.
fn counters(choice: CounterChoice) -> Effect {
    Effect::Choice(ChoiceEffect::Counters(choice))
}
