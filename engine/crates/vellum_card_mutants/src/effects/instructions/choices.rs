//! Neighbours of the choices an instruction makes ([`ChoiceEffect`]): what may be chosen in
//! secret, for which players a permanent is chosen and which permanents, which tokens may be
//! created, and which half of putting or removing a counter is done.

mod counters;
mod joint;
mod more;

use more::in_each_graveyard;
pub(super) use more::{asks_again, choose};

use vellum_card::{
    ChoiceEffect, Effect, Filter, KeywordEffect, LinkedChoice, Players, Prompt, Purpose, Zone,
    ZoneSet,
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
        // For the votes for another option. The first two are there in every vote.
        ChoiceEffect::ForEachVote { option, then } => add(
            Kind::Amount,
            "for each vote for another option".to_owned(),
            Effect::for_each_vote(u8::from(option == 0), then),
        ),
        ChoiceEffect::NoteUnnotedTypeOf(_) => add(
            Kind::EffectObjects,
            "any creature type, not one of the object's".to_owned(),
            Effect::Choice(ChoiceEffect::NoteUnnotedCreatureType),
        ),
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
        | ChoiceEffect::FlipCoinEachPlayer { .. }
        | ChoiceEffect::FlipUntilLoss
        | ChoiceEffect::FlipCoinForEach { .. }
        | ChoiceEffect::FlipPair { .. }
        | ChoiceEffect::FlipForOpponents { .. }
        // What reads each result is mutated as the effect it is.
        | ChoiceEffect::AssignPair { .. }
        // What the votes do is mutated as the effect it is.
        | ChoiceEffect::Vote { .. }
        | ChoiceEffect::VoteForCards { .. }
        | ChoiceEffect::SecretVoteForPlayers { .. }
        | ChoiceEffect::SecretVoteForCreatures { .. }
        // What follows the reveal is mutated as the effects it is.
        | ChoiceEffect::SecretPlayerVote { .. }
        | ChoiceEffect::SecretBinary { .. }
        | ChoiceEffect::SecretVote { .. }
        // So is what each answer does.
        | ChoiceEffect::CollectOptions { .. }
        // So is what the mana paid does.
        | ChoiceEffect::JoinMana { .. }
        // Which creatures it orders is fixed; what it does to each is mutated as the effect it is.
        | ChoiceEffect::ModifyInChosenOrder { .. }
        // Its rewards are mutated as the effects they are.
        | ChoiceEffect::FlipUntilLossOrStop { .. }
        | ChoiceEffect::ChooseOneOfEach { .. }
        // The players and the amount they hold are mutated as operands are.
        | ChoiceEffect::ReturnByPermanentType { .. }
        | ChoiceEffect::ReturnWithinPower { .. }
        | ChoiceEffect::NameCardOpponentGuessesInHand { .. }
        | ChoiceEffect::BalanceToFewest
        // Each has only the players, filter and objects that its text names.
        | ChoiceEffect::KeepAmountSacrificeRest { .. }
        | ChoiceEffect::KeepInHandDiscardRest { .. }
        | ChoiceEffect::ExchangeChosenControl { .. }
        | ChoiceEffect::CreateCopiesForControllers { .. }
        // It has no field to change, or only the one player its text names.
        | ChoiceEffect::BidLife
        | ChoiceEffect::BidLifeBetween { .. }
        | ChoiceEffect::RedistributeLifeTotals
        | ChoiceEffect::LookThenOffer { .. }
        | ChoiceEffect::TemptWithTokens { .. }
        | ChoiceEffect::OfferTokensTogether { .. }
        | ChoiceEffect::WithOpponent { .. }
        | ChoiceEffect::AlternateExileFromHand { .. }
        | ChoiceEffect::DistinctByOpponents(_)
        | ChoiceEffect::EachChoosesCreatureTypeThenCards
        | ChoiceEffect::EachChoosesOwn { .. }
        | ChoiceEffect::EachMayChoosePermanent(_)
        | ChoiceEffect::ExilePair(..)
        | ChoiceEffect::DiscardOrSacrifice { .. }
        | ChoiceEffect::SacrificeFromHitThenReveal
        | ChoiceEffect::KeepSharingWithChosen
        | ChoiceEffect::UnlessSacrifices { .. }
        | ChoiceEffect::ControllersMayHaveYouDraw { .. }
        | ChoiceEffect::CastCounteredInExile
        | ChoiceEffect::CopyLandsOfChosenType { .. } => {}
        ChoiceEffect::Counters(choice) => counters::neighbours(choice, add),
        ChoiceEffect::Joint(choice) => joint::neighbours(choice, add),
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
        ChoiceEffect::SecretNumbersKept { players, least } => {
            for near in [least.saturating_sub(1), least.saturating_add(1)] {
                let changed = Effect::Choice(ChoiceEffect::SecretNumbersKept {
                    players,
                    least: near,
                });
                if near != least && accepted(changed) {
                    add(Kind::Amount, format!("at least {near}"), changed);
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
        ChoiceEffect::Linked(LinkedChoice::ShuffleThenRevealOne { shuffled, matching }) => {
            let build = |matching| {
                Effect::Choice(ChoiceEffect::Linked(LinkedChoice::ShuffleThenRevealOne {
                    shuffled,
                    matching,
                }))
            };
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(matching, Scope::Card, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::Linked(LinkedChoice::ExileByCardType { player, zone }) => {
            if player != Players::You {
                let changed = ChoiceEffect::Linked(LinkedChoice::ExileByCardType {
                    player: Players::You,
                    zone,
                });
                add(
                    Kind::EffectPlayers,
                    "your graveyard".to_owned(),
                    Effect::Choice(changed),
                );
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
        ChoiceEffect::ChooseParty(players) => {
            for (name, players) in chooser(players) {
                let changed = ChoiceEffect::ChooseParty(players);
                add(Kind::EffectPlayers, name, Effect::Choice(changed));
            }
        }
        ChoiceEffect::PayItsReducedManaCostOrSacrifice { of, less } => {
            if let Some(less) = less.checked_sub(1) {
                let changed = ChoiceEffect::PayItsReducedManaCostOrSacrifice { of, less };
                add(Kind::Amount, format!("reduced by {less}"), Effect::Choice(changed));
            }
        }
        ChoiceEffect::DistinctByOpponentsAmong { among, filter } => {
            if *filter != Filter::Any {
                let changed = ChoiceEffect::DistinctByOpponentsAmong {
                    among,
                    filter: &Filter::Any,
                };
                add(Kind::SearchFilter, "any card".to_owned(), Effect::Choice(changed));
            }
        }
        ChoiceEffect::EachChoosesUnchosenOfOthers(filter) => {
            let build = |filter| Effect::Choice(ChoiceEffect::EachChoosesUnchosenOfOthers(filter));
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(filter, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::PayItsManaCostOrSacrifice { players, among } => {
            for (name, players) in chooser(players) {
                let changed = ChoiceEffect::PayItsManaCostOrSacrifice { players, among };
                add(Kind::EffectPlayers, name, Effect::Choice(changed));
            }
            if let Filter::GreatestOfController(_, types) = among {
                let among = Filter::Types(types);
                let changed = ChoiceEffect::PayItsManaCostOrSacrifice { players, among };
                add(Kind::EffectObjects, "any of them".to_owned(), Effect::Choice(changed));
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
        ChoiceEffect::EachTakesFromRight { filter } => {
            let build = |filter| Effect::Choice(ChoiceEffect::EachTakesFromRight { filter });
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(filter, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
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
        ChoiceEffect::OtherOpponentAtRandom => {
            add(
                Kind::EffectPlayers,
                "any opponent".to_owned(),
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: false,
                }),
            );
        }
        // Only an opponent in place of any player.
        ChoiceEffect::PlayerAtRandom => {
            add(
                Kind::EffectPlayers,
                "only an opponent".to_owned(),
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: false,
                }),
            );
        }
        ChoiceEffect::AddOneCounterEach(among) => {
            let build = |filter| Effect::Choice(ChoiceEffect::AddOneCounterEach(filter));
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        // Any of them, whatever their life totals.
        ChoiceEffect::ChooseWithMostLife(among) => {
            static ANY_OPPONENT: Filter = Filter::Whose(&Players::EachOpponent);
            static ANY_PLAYER: Filter = Filter::Whose(&Players::EachPlayer);
            let any = if among == Players::EachPlayer {
                &ANY_PLAYER
            } else {
                &ANY_OPPONENT
            };
            add(
                Kind::EffectPlayers,
                "any of them".to_owned(),
                vellum_card::effect::build::choose_player_among(Players::You, any),
            );
        }
        ChoiceEffect::ChooseSource(_) => add(
            Kind::SearchFilter,
            "any source".to_owned(),
            Effect::Choice(ChoiceEffect::ChooseSource(&Filter::Any)),
        ),
        ChoiceEffect::DealDamageToCreatureOrPlayer { amount } => {
            for (label, next) in super::amounts(amount) {
                add(
                    Kind::Amount,
                    label,
                    Effect::Choice(ChoiceEffect::DealDamageToCreatureOrPlayer { amount: next }),
                );
            }
            add(Kind::Keyword, "no damage".to_owned(), Effect::NOTHING);
        }
        // The choice for other permanents.
        ChoiceEffect::ControlAtRandom(permanents) => {
            let random = |objects| Effect::Choice(ChoiceEffect::ControlAtRandom(objects));
            for (name, objects) in objects_in(permanents, &random) {
                add(Kind::EffectObjects, name, random(objects));
            }
        }
        // The mana value of another object.
        ChoiceEffect::ChooseForManaValue(among) => {
            let of = |objects| Effect::Choice(ChoiceEffect::ChooseForManaValue(objects));
            for (name, objects) in objects_in(among, &of) {
                add(Kind::EffectObjects, name, of(objects));
            }
        }
        ChoiceEffect::RotateNonlands(left) => {
            let changed = Effect::Choice(ChoiceEffect::RotateNonlands(!left));
            add(Kind::EffectPlayers, "the other direction".to_owned(), changed);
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
        // One creature that the controller alone chooses, whoever controls it.
        ChoiceEffect::SecretCreaturePair => {
            let one = Effect::Choose {
                player: Players::You,
                among: vellum_card::Objects::All {
                    zone: vellum_card::Zone::Battlefield,
                    filter: vellum_card::Filter::Types(vellum_card::Types::CREATURE),
                },
                prompt: Prompt::new(Purpose::Choose).most(1),
                optional: false,
                hidden: false,
            };
            add(Kind::EffectPlayers, "one chosen by you alone".to_owned(), one);
        }
        // Up to one creature that the controller alone chooses.
        ChoiceEffect::SecretCreatureVote => {
            let each = Effect::Choose {
                player: Players::You,
                among: vellum_card::Objects::All {
                    zone: vellum_card::Zone::Battlefield,
                    filter: vellum_card::Filter::Types(vellum_card::Types::CREATURE),
                },
                prompt: Prompt::new(Purpose::Choose).most(1),
                optional: true,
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
            consequence,
        } => {
            let build = |separator, among, chooser| {
                Effect::Choice(ChoiceEffect::SeparatePermanents {
                    separator,
                    whose,
                    among,
                    chooser,
                    consequence,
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
        other @ (ChoiceEffect::SeparateObjects { .. }
        | ChoiceEffect::SeparatePermanentsRandom { .. }
        | ChoiceEffect::LeftRight(_)
        | ChoiceEffect::ChooseUnchosenCardCopy(_)
        | ChoiceEffect::GuessAbove { .. }
        | ChoiceEffect::GuessUnused { .. }
        | ChoiceEffect::FlipCoinsRange(_)
        | ChoiceEffect::ModifyOneOf { .. }
        | ChoiceEffect::CreateOneOf { .. }) => more::later_neighbours(other, add),
    }
}
