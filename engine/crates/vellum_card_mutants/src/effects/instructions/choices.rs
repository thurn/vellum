//! Neighbours of the choices an instruction makes ([`ChoiceEffect`]): what may be chosen in
//! secret, for which players a permanent is chosen and which permanents, which tokens may be
//! created, and which half of putting or removing a counter is done.

mod cards;
mod counters;
mod joint;
mod more;
mod permanents;

use more::in_each_graveyard;

pub(super) use more::{asks_again, choose};

use vellum_card::{ChoiceEffect, Effect, Filter, Players, Prompt, Purpose};

use super::super::super::leak_slice;
use super::super::super::operands::{objects, recipients};
use super::super::super::targets::{Scope, filters_matching};
use super::super::accepted;
use super::{Kind, objects_in};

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
        ChoiceEffect::ChooseAcrossPlayers {
            players,
            tap,
            each,
            among,
        } => {
            for (name, each) in [("one fewer each", each - 1), ("one more each", each + 1)] {
                let changed = Effect::Choice(ChoiceEffect::ChooseAcrossPlayers {
                    players,
                    tap,
                    each,
                    among,
                });
                if accepted(changed) {
                    add(Kind::SearchFilter, name.to_owned(), changed);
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
        ChoiceEffect::RollToVisit(players) => {
            for (name, others) in recipients(players) {
                add(Kind::EffectPlayers, name, Effect::roll_to_visit(others));
            }
        }
        // The same actions with no prize claimed.
        ChoiceEffect::ClaimPrize(prize) => {
            add(Kind::EffectCondition, "claiming no prize".to_owned(), *prize);
        }
        ChoiceEffect::StoreRollResults {
            object,
            sides,
            count,
        } => {
            // Another kind of die shows the same where a scenario fixes the rolls, so only the
            // rendered text tells the kind.
            let changed = Effect::store_roll_results(object, count + 1, sides);
            add(Kind::Amount, "one die more".to_owned(), changed);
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
        | ChoiceEffect::RerollStoredResults(_)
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
        | ChoiceEffect::EachPlayerChoosesOneOfEach { .. }
        | ChoiceEffect::SeparateEachChosenByOpponent { .. }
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
        | ChoiceEffect::ChooseLetter(_)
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
        ChoiceEffect::DealHalfOfSpellsDamage { spells } => half_of_damage(spells, add),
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
        ChoiceEffect::ClaimFromNext { left, among } => {
            let changed = Effect::Choice(ChoiceEffect::ClaimFromNext { left: !left, among });
            add(Kind::EffectPlayers, "the other direction".to_owned(), changed);
        }
        // The first of the types alone.
        ChoiceEffect::EachChoosesByType { types, of } => {
            if let Some(fewer) = types.split_last().map(|(_, rest)| rest) {
                let changed =
                    Effect::Choice(ChoiceEffect::EachChoosesByType { types: fewer, of });
                add(Kind::EffectObjects, "one type fewer".to_owned(), changed);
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
        other @ (ChoiceEffect::KeepInGraveyardExileRest { .. }
        | ChoiceEffect::ExileOneOfOwn { .. }
        | ChoiceEffect::PutTappedFromEither { .. }
        | ChoiceEffect::Linked(..)
        | ChoiceEffect::RevealForDestroyed { .. }
        | ChoiceEffect::DraftExiled { .. }
        | ChoiceEffect::MayRevealAnyNumberFromHand { .. }
        | ChoiceEffect::RevealHandAndTopChooseBottom { .. }
        | ChoiceEffect::EachTakesFromRight { .. }
        | ChoiceEffect::ChooseCardInEachGraveyard { .. }
        | ChoiceEffect::ChooseOwnedFrom { .. }
        | ChoiceEffect::ReturnOneOf { .. }
        | ChoiceEffect::PlaceSticker { .. }
        | ChoiceEffect::CreateCopyOfOne { .. }
        | ChoiceEffect::ExilePiles { .. }
        | ChoiceEffect::MayCopyCardThatLeft { .. }
        | ChoiceEffect::ExileThroughValue { .. }
        | ChoiceEffect::CastWithinOrHand { .. }
        | ChoiceEffect::ReturnEitherFace(..)) => cards::neighbours(other, add),
        other @ (ChoiceEffect::PhaseOutUnchosen { .. }
        | ChoiceEffect::ChooseByTypeSacrificeRest { .. }
        | ChoiceEffect::ChooseParty(..)
        | ChoiceEffect::PayItsReducedManaCostOrSacrifice { .. }
        | ChoiceEffect::DistinctByOpponentsAmong { .. }
        | ChoiceEffect::EachChoosesUnchosenOfOthers(..)
        | ChoiceEffect::PayItsManaCostOrSacrifice { .. }
        | ChoiceEffect::SacrificeInChosenOrder { .. }
        | ChoiceEffect::SacrificeByFilters { .. }
        | ChoiceEffect::EachPlayerChoosesCreatureType { .. }
        | ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { .. }
        | ChoiceEffect::ChooseOneForEachPlayer { .. }
        | ChoiceEffect::AttachToEach { .. }
        | ChoiceEffect::SeparatePermanents { .. }) => permanents::neighbours(other, add),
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

/// Other spells whose damage may be halved, and no damage at all.
fn half_of_damage(spells: &'static Filter, add: &mut impl FnMut(Kind, String, Effect)) {
    for (name, spells) in filters_matching(*spells, Scope::Stack, &|_| true) {
        let spells = crate::leak(spells);
        let changed = Effect::Choice(ChoiceEffect::DealHalfOfSpellsDamage { spells });
        add(Kind::SearchFilter, name, changed);
    }
    add(Kind::Keyword, "no damage".to_owned(), Effect::NOTHING);
}
