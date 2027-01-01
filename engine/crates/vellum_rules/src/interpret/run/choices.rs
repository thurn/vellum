//! The choices of [`vellum_card::ChoiceEffect`]: a creature type chosen in secret, which the
//! source remembers and a cost reveals later, up to one permanent for each player, which token
//! to create, whether to put a counter or remove one, a guess at the kind of the top card, which
//! card to copy by name, and how many coins to flip.
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::TurnEffect;
use vellum_card::{
    Amount, ChoiceEffect, ChosenKind, CounterChoice, LeftRight, LibraryOrder, Players, Prompt,
    Subtype,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;

mod alternate;
mod balance;
mod bid;
mod collected;
mod colors;
mod combat_and_winnow;
mod copy_lands;
mod copy_left;
mod counter_rest;
mod counters_on_chosen;
mod destroyed;
mod distinct_players;
mod divided;
mod draft_exiled;
mod each_of;
mod each_player;
mod exile_offers;
mod exile_pair;
mod from_next;
mod graveyard;
mod guess;
mod hand_reveal;
mod in_order;
mod join_mana;
mod joint;
mod keep_color;
mod keeps;
mod kinds;
mod left_right;
mod linked;
mod look_offer;
mod misc;
mod most_life;
mod multi_player;
mod named_hand;
mod no_stronger;
mod own;
mod piles;
mod random_opponent;
mod redistribute;
mod returns;
mod reveal_matches;
mod secret;
mod secret_numbers;
mod stickers;
mod tap_for_each;
mod tiebreak;
mod unless;
pub(crate) mod vote;
mod with_opponent;

use each_player::{choose_until_unpaid, for_each_player, in_each_graveyard, separate_permanents};

use crate::actions::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::ids::Seat;
use crate::interpret::catalog::{of_bytes, player_decision_among, player_value};
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::profile::Stops;
use crate::state::StackEntry;
use crate::table::GameTable;
use crate::zones::counters;

pub(in crate::interpret) use own::exile_times;

/// Carries out an [`Effect::Choice`](vellum_card::Effect::Choice). Out of line: a game without a
/// card that chooses so never comes here.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    choice: ChoiceEffect,
) -> Result<Outcome<L>, Stop> {
    match choice {
        ChoiceEffect::ChooseSecretly { kind, among } => secretly(run, kind, among),
        ChoiceEffect::ChooseAcrossPlayers {
            players,
            tap,
            each,
            among,
        } => multi_player::choose_across(run, players, *tap, each, *among),
        ChoiceEffect::RememberOpponentSecretly => secret_opponent(run),
        ChoiceEffect::ChooseForEachPlayer {
            players,
            among,
            prompt,
        } => for_each_player(run, players, among, prompt, false),
        ChoiceEffect::ChooseOneForEachPlayer {
            players,
            among,
            prompt,
        } => for_each_player(run, players, among, prompt, true),
        ChoiceEffect::ChooseCardInEachGraveyard {
            players,
            among,
            prompt,
        } => in_each_graveyard(run, players, among, prompt),
        ChoiceEffect::ChooseUntilUnpaid {
            chooser,
            among,
            cost,
        } => choose_until_unpaid(run, chooser, among, cost),
        ChoiceEffect::CreateOneOf { tokens } => misc::create_one_of(run, tokens),
        ChoiceEffect::ModifyOneOf {
            objects,
            duration,
            options,
        } => misc::modify_one_of(run, objects, duration, options),
        ChoiceEffect::ReturnEitherFace(cards) => misc::return_either_face(run, cards),
        ChoiceEffect::ReturnOneOf { player, among } => own::return_one(run, player, among),
        ChoiceEffect::ReturnByPermanentType { player } => returns::by_permanent_type(run, player),
        ChoiceEffect::ReturnWithinPower { among, most } => returns::within_power(run, among, most),
        ChoiceEffect::ChooseOwnedFrom {
            from,
            owners,
            filter,
        } => own::choose_for_each_owner(run, from, owners, filter),
        ChoiceEffect::NoteUnnotedCreatureType => note_type(run),
        ChoiceEffect::NoteUnnotedTypeOf(_) => note_type_of_triggering(run),
        ChoiceEffect::AttachToEach {
            recipients,
            from,
            filter,
        } => crate::zones::attach_to_each(run, recipients, from, filter),
        ChoiceEffect::Counters(CounterChoice::PutEachKindAmong { among, onto }) => {
            counters::each_kind::instruction(run, among, onto)
        }
        ChoiceEffect::Counters(CounterChoice::PutUpTo {
            objects,
            kind,
            most,
        }) => Ok(crate::zones::counters::up_to::amount_instruction(
            run, objects, kind, most,
        )?),
        ChoiceEffect::Counters(CounterChoice::RepeatPlacedCounters(on)) => {
            Ok(counters::repeat_placed_counters(run, on)?)
        }
        ChoiceEffect::ChooseForManaValue(among) => misc::choose_for_mana_value(run, among),
        ChoiceEffect::Counters(CounterChoice::AddCountersOfChoice { objects, options }) => {
            counters::any::add_counted_of_choice_instruction(run, objects, options)
        }
        ChoiceEffect::Counters(CounterChoice::PutOrRemoveCounter { on, kind }) => {
            misc::put_or_remove(run, on, kind)
        }
        ChoiceEffect::Counters(CounterChoice::AdjustEachCounterKind { on }) => {
            misc::adjust_each_kind(run, on)
        }
        ChoiceEffect::Counters(CounterChoice::AddEachCounterKind { to }) => {
            Ok(crate::zones::proliferate::add_each_kind(run, to)?)
        }
        ChoiceEffect::Counters(CounterChoice::MoveAnyNumber { from, to, kind }) => match kind {
            Some(kind) => counters::moved::any_number(run, from, to, kind),
            None => counters::moved::some(run, from, to, counters::moved::Least::None),
        },
        ChoiceEffect::SeparatePermanents {
            separator,
            whose,
            among,
            chooser,
            consequence,
        } => separate_permanents(run, (separator, chooser), whose, among, consequence),
        ChoiceEffect::SeparatePermanentsRandom { piles, among } => {
            piles::sacrifice_random_pile(run, usize::from(piles), among)
        }
        ChoiceEffect::LeftRight(LeftRight::Divide { among }) => left_right::divide(run, among),
        ChoiceEffect::LeftRight(LeftRight::LabelAttackers { attackers }) => {
            left_right::label_attackers(run, attackers)
        }
        ChoiceEffect::AddManaCostOf(of) => crate::mana::add_mana_cost_of(run, of),
        ChoiceEffect::RotateNonlands(left) => Ok(crate::continuous::rotate_nonlands(run, left)?),
        ChoiceEffect::EachTakesFromRight { filter } => {
            crate::continuous::each_takes_from_right(run, filter)
        }
        ChoiceEffect::ClaimFromNext { left, among } => from_next::claim(run, left, among),
        ChoiceEffect::EachChoosesByType { types, of } => from_next::by_type(run, types, of),
        ChoiceEffect::ControlAtRandom(of) => Ok(crate::continuous::control_at_random(run, of)?),
        ChoiceEffect::DistributeControlToOpponents(of) => {
            crate::continuous::control_to_opponents(run, of)
        }
        ChoiceEffect::SeparateObjects {
            objects,
            separator,
            chooser,
            chosen_zone,
            chosen_under_chooser,
            other_zone,
        } => piles::separate_objects(
            run,
            objects,
            (separator, chooser),
            (chosen_zone, chosen_under_chooser, other_zone),
        ),
        ChoiceEffect::ChooseLandOrNonlandOpponentGuesses => misc::land_guess(run),
        ChoiceEffect::GuessChosenManaValue { player, over } => {
            guess::mana_value_above(run, player, Amount::Fixed(over))
        }
        ChoiceEffect::GuessAbove { player, over } => guess::mana_value_above(run, player, *over),
        ChoiceEffect::GuessUnused { first, last } => guess::unused_number(run, first..=last),
        ChoiceEffect::ChooseLandOrNonlandRevealUntil => {
            kinds::land_or_nonland_until(run, LibraryOrder::Random)
        }
        ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder => {
            kinds::land_or_nonland_until(run, LibraryOrder::Any)
        }
        ChoiceEffect::RevealUntilCapped(capped) => kinds::until_capped(run, capped),
        ChoiceEffect::RevealUntilMatches {
            count,
            filter,
            take,
            shuffle_rest,
        } => reveal_matches::instruction(run, count, filter, take, shuffle_rest),
        ChoiceEffect::GreatestExiledTakesExtraTurn => tiebreak::greatest_exiled(run),
        ChoiceEffect::EachPlayerChoosesCreatureType { among } => {
            kinds::each_chooses_creature_type(run, among)
        }
        ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { among } => {
            kinds::each_chooses_creature_type_sparing(run, among)
        }
        ChoiceEffect::EachPlayerSecretlyChoosesNumber => secret_numbers::instruction(run),
        ChoiceEffect::EachPlayerRevealsSecretNumber => secret_numbers::reveal(run),
        ChoiceEffect::OpponentsBidForExiled { among } => {
            secret_numbers::opponents_bid_for_exiled(run, among)
        }
        ChoiceEffect::SecretNumbers { players, max } => secret::numbers(run, players, max),
        ChoiceEffect::SecretNumbersKept { players, least } => {
            secret_numbers::hidden_items(run, players, least)
        }
        ChoiceEffect::SecretSelections { choosers, among } => {
            secret::selections(run, choosers, among)
        }
        ChoiceEffect::SecretCreaturePair => secret::creature_pair(run),
        ChoiceEffect::ChooseUnchosenCardCopy(names) => misc::copy_unchosen_card(run, names),
        ChoiceEffect::FlipCoinsRange(flips) => crate::actions::coins::flip_chosen(run, flips),
        ChoiceEffect::ChooseColors => colors::instruction(run),
        ChoiceEffect::CopyLandsOfChosenType { model } => copy_lands::instruction(run, model),
        ChoiceEffect::ChoosePermanentColorForMana(p) => colors::permanent_color_for_mana(run, p),
        ChoiceEffect::Counters(CounterChoice::RemoveAnyCountersAmong { among, kind }) => {
            counters::among::remove_among_instruction(run, among, kind)
        }
        ChoiceEffect::Counters(CounterChoice::RemoveUpToAmong { among, kind, max }) => {
            counters::among::remove_up_to_among_instruction(run, among, kind, max)
        }
        ChoiceEffect::Counters(CounterChoice::RemoveAnyKindsAmong { among }) => {
            counters::among::remove_any_kinds_among_instruction(run, among)
        }
        ChoiceEffect::Counters(CounterChoice::MoveCountersAmong { from, to, kind }) => {
            counters::moved::move_among(run, from, to, kind)
        }
        ChoiceEffect::Counters(CounterChoice::MoveChosenCounters { from, to, one }) => {
            counters::chosen::move_chosen(run, from, to, one)
        }
        ChoiceEffect::Counters(CounterChoice::SpreadChosenKind {
            from,
            to,
            absent_only,
        }) => counters::chosen::spread(run, from, to, absent_only),
        ChoiceEffect::Counters(CounterChoice::SubstituteEachKind {
            among,
            onto,
            instead,
        }) => counters::chosen::substitute(run, among, onto, instead),
        ChoiceEffect::Counters(CounterChoice::DuplicateCounterKind { to }) => {
            counters::any::duplicate_kind_instruction(run, to)
        }
        ChoiceEffect::Counters(CounterChoice::AddOrRemoveCounterKind { to }) => {
            counters::any::add_or_remove_kind_instruction(run, to)
        }
        ChoiceEffect::Counters(CounterChoice::TimeTravel(players)) => {
            counters::time_travel::instruction(run, players)
        }
        ChoiceEffect::OpponentAtRandom {
            not_attacked_last_combat: spared,
        } => Ok(random_opponent::choose(run, spared)?),
        ChoiceEffect::OtherOpponentAtRandom => Ok(random_opponent::choose_other(run)?),
        ChoiceEffect::PlayerAtRandom => Ok(random_opponent::choose_player(run)?),
        ChoiceEffect::AddOneCounterEach(among) => counters::each::add_one(run, among),
        ChoiceEffect::ChooseWithMostLife(among) => most_life::choose(run, among),
        ChoiceEffect::ChooseSource(among) => {
            let source = crate::combat::damage::shields::choose_source(run, among)?;
            run.keep_damage_source(source);
            Ok(run.registers.outcome)
        }
        ChoiceEffect::DealDamageToCreatureOrPlayer { amount } => {
            crate::combat::damage::or_planeswalker::to_creature_or_player(run, amount)
        }
        ChoiceEffect::DealHalfOfSpellsDamage { spells } => {
            crate::combat::damage::halved::instruction(run, spells)
        }
        ChoiceEffect::FlipUntilLoss => Ok(crate::actions::coins::flip_until_loss(run)?),
        ChoiceEffect::FlipCoinEachPlayer { players } => {
            Ok(crate::actions::coins::flip_each_player(run, players)?)
        }
        ChoiceEffect::Counters(CounterChoice::DistributeMovedCounters { from, to, kind }) => {
            crate::zones::counters::moved::distribute(run, from, to, kind)
        }
        ChoiceEffect::FlipCoinForEach { among } => {
            Ok(crate::actions::coins::flip_for_each(run, among)?)
        }
        ChoiceEffect::FlipForOpponents { won, lost } => {
            crate::actions::coins::flip_for_opponents(run, won, lost)
        }
        ChoiceEffect::RollGroup(vellum_card::GroupRoll {
            players,
            count,
            sides,
            bonus,
            highest_only,
            then,
        }) => crate::actions::dice::group(run, players, (count, sides, highest_only), bonus, then),
        ChoiceEffect::ResultTable(results) => crate::actions::dice::table(run, results),
        ChoiceEffect::RollToVisit(players) => {
            crate::zones::attractions::visit_instruction(run, players)
        }
        ChoiceEffect::ClaimPrize(prize) => crate::zones::attractions::claim_prize(run, prize),
        ChoiceEffect::StoreRollResults {
            object,
            sides,
            count,
        } => crate::actions::dice::stored::store(run, object, (count, sides)),
        ChoiceEffect::RerollStoredResults(object) => {
            crate::actions::dice::stored::reroll(run, object)
        }
        ChoiceEffect::AssignPair { first, other } => {
            crate::actions::dice::assign_pair(run, first, other)
        }
        ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        } => crate::actions::coins::flip_pair(run, both_heads, both_tails),
        ChoiceEffect::KeepInGraveyardExileRest { players, keep } => {
            graveyard::keep_and_exile_rest(run, players, keep)
        }
        ChoiceEffect::ExileOneOfOwn { player, zones } => own::exile_one(run, player, zones),
        ChoiceEffect::PutTappedFromEither {
            player,
            filter,
            zones,
        } => graveyard::put_tapped_from_either(run, player, filter, zones),
        ChoiceEffect::RevealForDestroyed { matching } => destroyed::reveal_for_each(run, matching),
        ChoiceEffect::Linked(choice) => linked::instruction(run, choice),
        ChoiceEffect::DealDividedDamage {
            from,
            among,
            chooser,
            amount,
        } => divided::deal(run, (from, among), chooser, amount),
        ChoiceEffect::SacrificeByFilters { players, filters } => {
            sacrifice::by_filters(run, players, filters)
        }
        ChoiceEffect::PayItsManaCostOrSacrifice { players, among } => {
            crate::casting::pay_mana_cost_or_sacrifice(run, players, among)
        }
        ChoiceEffect::SacrificeInChosenOrder { players, filters } => {
            sacrifice::in_chosen_order(run, players, filters)
        }
        ChoiceEffect::ChooseByTypeSacrificeRest {
            players,
            choose_from,
            among,
            types,
        } => sacrifice::keep_from(run, players, (choose_from, among), (types, true), None),
        ChoiceEffect::MayRevealAnyNumberFromHand { filter } => {
            hand_reveal::may_reveal_from_hand(run, filter)
        }
        ChoiceEffect::MayCopyCardThatLeft {
            objects,
            matching,
            duration,
        } => copy_left::instruction(run, objects, matching, duration),
        ChoiceEffect::DistinctByOpponents(filter) => {
            multi_player::distinct_by_opponents(run, None, filter)
        }
        ChoiceEffect::DistinctByOpponentsAmong { among, filter } => {
            multi_player::distinct_by_opponents(run, Some(among), filter)
        }
        ChoiceEffect::EachChoosesUnchosenOfOthers(filter) => {
            multi_player::each_chooses_unchosen_of_others(run, filter)
        }
        ChoiceEffect::EachChoosesCreatureTypeThenCards => kinds::each_chooses_type_then_cards(run),
        ChoiceEffect::PayItsReducedManaCostOrSacrifice { of, less } => {
            crate::casting::pay_reduced_mana_cost_or_sacrifice(run, of, less)
        }
        ChoiceEffect::EachChoosesOwn { players, among } => {
            multi_player::each_chooses_own(run, &[players], among)
        }
        ChoiceEffect::EachMayChoosePermanent(filter) => {
            multi_player::each_may_choose_permanent(run, filter)
        }
        ChoiceEffect::ExilePair(first, second) => exile_pair::exile_pair(run, first, second),
        ChoiceEffect::PhaseOutUnchosen { keep, except } => {
            keeps::phase_out_unchosen(run, keep, except)
        }
        ChoiceEffect::DiscardOrSacrifice { players, with_you } => {
            multi_player::discard_or_sacrifice(run, players, with_you)
        }
        ChoiceEffect::UnlessSacrifices {
            player,
            count,
            filter,
            otherwise,
        } => unless::sacrifices(run, player, count, filter, otherwise),
        ChoiceEffect::ControllersMayHaveYouDraw { objects, otherwise } => {
            unless::controllers_may_have_you_draw(run, objects, otherwise)
        }
        ChoiceEffect::SacrificeFromHitThenReveal => {
            combat_and_winnow::sacrifice_from_hit_then_reveal(run)
        }
        ChoiceEffect::KeepSharingWithChosen => combat_and_winnow::keep_sharing_with_chosen(run),
        ChoiceEffect::RevealHandAndTopChooseBottom { player } => {
            hand_reveal::hand_and_top_choose_bottom(run, player)
        }
        ChoiceEffect::OneOfBy {
            player,
            effects,
            villainous,
        } => {
            crate::interpret::one_of::by(run, player, effects, villainous)?;
            Ok(run.registers.outcome)
        }
        ChoiceEffect::Counters(CounterChoice::PutCounterSacrificeRest {
            players,
            among,
            kind,
        }) => counter_rest::instruction(run, players, among, kind),
        ChoiceEffect::BalanceToFewest => balance::balance_to_fewest(run, false),
        ChoiceEffect::KeepAmountSacrificeRest {
            players,
            among,
            count,
        } => keeps::permanents(run, players, among, count),
        ChoiceEffect::ChooseParty(players) => keeps::party(run, players),
        ChoiceEffect::KeepInHandDiscardRest { player, count } => keeps::hand(run, player, count),
        ChoiceEffect::ExchangeChosenControl { between, among } => {
            continuous::control::exchange_chosen(run, between, among)
        }
        ChoiceEffect::CreateCopiesForControllers { of } => Ok(
            crate::zones::tokens::create_copies_for_controllers(run, of)?,
        ),
        ChoiceEffect::CreateCopyOfOne { among } => {
            crate::zones::tokens::create_copy_of_one(run, among)
        }
        ChoiceEffect::ExilePiles { down, up, then } => {
            let outcome = crate::zones::library::separate::instruction_exile_piles(run, down, up)?;
            if !outcome.objects.is_empty() {
                run.set_outcome(outcome);
                run.carry_out(then)?;
            }
            Ok(run.outcome())
        }
        ChoiceEffect::ExileThroughValue { players, threshold } => {
            exile_offers::exile_through_value(run, players, threshold)
        }
        ChoiceEffect::CastWithinOrHand { card, ceiling } => {
            exile_offers::cast_within_or_hand(run, card, *ceiling)
        }
        ChoiceEffect::CastCounteredInExile => exile_offers::cast_countered_in_exile(run),
        ChoiceEffect::FlipUntilAllHeads { with, damage } => Ok(
            crate::actions::coins::flip_until_all_heads(run, with, damage)?,
        ),
        ChoiceEffect::DraftExiled { tapped } => draft_exiled::instruction(run, tapped),
        ChoiceEffect::ChooseOneOfEach { among, prompt } => {
            each_of::choose_one_of_each(run, among, prompt)
        }
        ChoiceEffect::EachPlayerChoosesOneOfEach {
            players,
            zone,
            among,
            prompt,
        } => each_of::each_player_chooses_one_of_each(run, players, zone, among, prompt),
        ChoiceEffect::SeparateEachChosenByOpponent { among } => {
            each_player::separate_chosen_by_opponents(run, among)
        }
        ChoiceEffect::NameCardOpponentGuessesInHand { guesser } => {
            named_hand::name_and_guess(run, guesser)
        }
        ChoiceEffect::FlipUntilLossOrStop { rewards } => Ok(
            crate::actions::coins::flip_until_loss_or_stop(run, rewards)?,
        ),
        ChoiceEffect::Counters(CounterChoice::PutChosenCounterKind {
            objects,
            kinds,
            count,
        }) => each_of::put_chosen_counter_kind(run, *objects, kinds, *count),
        ChoiceEffect::BidLife => bid::life(run),
        ChoiceEffect::BidLifeBetween { bidders, opening } => bid::between(run, bidders, opening),
        ChoiceEffect::Vote { options, then } => vote::instruction(run, options, then, false),
        ChoiceEffect::ForEachVote { option, then } => vote::for_each(run, option, then),
        ChoiceEffect::SecretVote { options, then } => vote::instruction(run, options, then, true),
        ChoiceEffect::JoinMana { then } => join_mana::instruction(run, then),
        ChoiceEffect::ModifyInChosenOrder {
            player,
            objects,
            then,
        } => in_order::instruction(run, player, objects, then),
        ChoiceEffect::VoteForOne { among } => vote::for_one(run, among),
        ChoiceEffect::VoteForCards { among, then } => vote::for_cards(run, among, then),
        ChoiceEffect::SecretCreatureVote => secret::creature_vote(run),
        ChoiceEffect::SecretPlayerVote { opponent, you } => secret::player_vote(run, opponent, you),
        ChoiceEffect::SecretVoteForPlayers { then } => secret::vote_for_players(run, then),
        ChoiceEffect::SecretVoteForCreatures { among, then } => {
            secret::vote_for_creatures(run, among, then)
        }
        ChoiceEffect::SecretBinary {
            options,
            unanimous,
            mixed_first,
        } => secret::binary(run, options, unanimous, mixed_first),
        ChoiceEffect::RedistributeLifeTotals => redistribute::life_totals(run),
        ChoiceEffect::AlternateExileFromHand { player } => alternate::exile_from_hand(run, player),
        ChoiceEffect::LookThenOffer { first, second } => {
            look_offer::instruction(run, first, second)
        }
        ChoiceEffect::OfferTokensTogether { token, count } => {
            multi_player::offer_tokens_together(run, token, count)
        }
        ChoiceEffect::WithOpponent { eligible, then } => {
            with_opponent::instruction(run, eligible, then)
        }
        ChoiceEffect::TemptWithTokens { token, count } => {
            multi_player::tempt_with_tokens(run, token, count)
        }
        ChoiceEffect::Joint(choice) => joint::instruction(run, choice),
        ChoiceEffect::ChooseLetter(then) => stickers::choose_letter(run, then),
        ChoiceEffect::PlaceSticker {
            player,
            on,
            spec,
            then,
        } => stickers::instruction(run, player, on, spec, then),
        ChoiceEffect::CollectOptions {
            players,
            chooser,
            options,
            effects,
        } => collected::instruction(run, (players, chooser), options, effects),
    }
}

/// "Then secretly choose Human, Merfolk, or Goblin." The controller chooses as the instruction
/// is reached (see CR 608.2d) and the source remembers it for them alone. No event tells the
/// other players what was chosen. A source that has left has nothing to remember a choice, and
/// no ability could read one, so nothing is asked.
fn secretly<L: Layout>(
    run: &mut Run<'_, '_, L>,
    kind: ChosenKind,
    among: &'static [Subtype],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let source = (run.scene().source()).filter(|&source| run.state().permanent(source).is_some());
    let Some(source) = source else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let t = game.table;
    let listed = |n| (t.subtypes().subtype(n)).is_some_and(|subtype| among.contains(&subtype));
    let offered = of_bytes(listed);
    let prompt = Prompt::new(kind.purpose());
    let about = Bitboard::single(source.slot);
    let value = choices::catalog_among(game, resolution, you, kind, prompt, about, offered)?;
    game.state.choose_secretly(source.slot, value, you)?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// "Secretly choose an opponent": as [`secretly`], for a player rather than a creature type. With
/// one opponent the choice is made without asking.
fn secret_opponent<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let source = (run.scene().source()).filter(|&source| run.state().permanent(source).is_some());
    let Some(source) = source else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let offered = (ChosenKind::Opponent, game.state.players());
    let about = Bitboard::single(source.slot);
    let Some(d) = player_decision_among(game.state, you, offered, about)? else {
        return Ok(Outcome::NOTHING);
    };
    let forced = game.state.profile().stops == Stops::Forced;
    let choice = match game.sink.asking.recorded_secret(&d, forced, you) {
        Some(choice) => choice,
        None => resolution.answer(game, &d)?,
    };
    let value = player_value(d.candidates.option(choice));
    game.state.choose_secretly(source.slot, value, you)?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// "Note a creature type that hasn't been noted for this Saga." The controller chooses as the
/// instruction is reached (see CR 608.2d) and the source remembers the type
/// ([`vellum_kernel::State::note_creature_type`]). A type can be noted after the source has left:
/// the ability does as much as it can (see CR 609.3), and what it goes on to do needs only the
/// type.
fn note_type<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    note_type_among(run, &|_| true)
}

/// "Note one of its creature types that hasn't been noted for this artifact", of the spell the
/// ability triggered on ([`ChoiceEffect::NoteUnnotedTypeOf`]): its types on the stack, or its
/// copiable ones as it left (see CR 608.2h). With no such type, or once the source has left and
/// nothing can read its notes, nothing is asked (see CR 609.3).
#[cold]
#[inline(never)]
fn note_type_of_triggering<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let table = run.game().table;
    let (scene, s) = (run.scene(), run.state());
    let info = scene.subject.info;
    let here = (scene.subject.of.source).filter(|&source| s.permanent(source).is_some());
    let Some(source) = here else {
        return Ok(Outcome::default());
    };
    let types = match info.object.filter(|&object| s.is_current(object)) {
        Some(object) => s.subtypes_now(table, object.slot),
        None => (scene.departed_triggered_on_copiable()).map_or(
            vellum_kernel::subtypes::GameSubtypes::default(),
            |copiable| copiable.subtypes(table),
        ),
    };
    let any = ChosenValue::<L>::candidates(table, ChosenKind::CreatureType)
        .filter_map(|n| u8::try_from(n).ok())
        .any(|n| types.has_creature_type(n) && !s.has_noted_type(source, info, n));
    if !any {
        return Ok(Outcome::default());
    }
    note_type_among(run, &|n| types.has_creature_type(n))
}

/// [`note_type`] among the creature types whose numbers `among` takes.
fn note_type_among<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: &dyn Fn(u8) -> bool,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    // The object the ability came from, though it may have left since (see CR 113.7a).
    let (source, info) = (run.scene().subject.of.source, run.scene().subject.info);
    let kind = ChosenKind::CreatureType;
    let numbers = ChosenValue::<L>::candidates(run.game().table, kind);
    let unnoted: Vec<u8> = numbers
        .filter_map(|n| u8::try_from(n).ok())
        .filter(|&n| {
            among(n) && !source.is_some_and(|source| run.state().has_noted_type(source, info, n))
        })
        .collect();
    let about = source
        .filter(|&source| run.state().permanent(source).is_some())
        .map_or(Bitboard::EMPTY, |source| Bitboard::single(source.slot));
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(kind.purpose());
    let offered = of_bytes(|n| unnoted.contains(&n));
    let value = choices::catalog_among(game, resolution, you, kind, prompt, about, offered)?;
    game.sink.note(Event::ValueChosen { player: you, value });
    if let Some(source) = source {
        (game.state).note_creature_type(game.table, source, value.byte())?;
    }
    run.remember_chosen(value);
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// The value the cost of the activated ability `entry` revealed
/// ([`vellum_card::Cost::reveals_secret`]), which its X keeps while it is on the stack and after.
#[cold]
#[inline(never)]
pub(super) fn revealed<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<ChosenValue<L>> {
    let ability = entry.ability_in(t)?;
    let kind = ability.cost().reveals_secret()?;
    let x = vellum_kernel::UnsignedNumber::to_u32_saturating(entry.x);
    ChosenValue::of_x(kind, x)
}

/// Stops on an entry the engine has no primitive for: no card can come to depend on one
/// before the engine can do it.
#[cold]
pub(crate) fn no_primitive(entry: &dyn std::fmt::Debug) -> ! {
    unimplemented!("the engine cannot do {entry:?} yet")
}

/// The condition in "each player who ... loses the game".
pub(super) fn loss_condition(effect: &vellum_card::Effect) -> Option<&vellum_card::Condition> {
    use vellum_card::Effect;
    let Effect::If {
        condition,
        then: Effect::Turn(TurnEffect::LoseGame(Players::ThatPlayer)),
        otherwise: None,
    } = effect
    else {
        return None;
    };
    Some(condition)
}

impl<L: Layout> Run<'_, '_, L> {
    /// See CR 104.3e: "An effect may state that a player loses the game." For
    /// "each player who ... loses", determine everyone affected before anyone
    /// leaves and returns control of permanents to other players (see CR 800.4a).
    pub(super) fn lose_together(
        &mut self,
        players: Players,
        condition: &vellum_card::Condition,
    ) -> crate::card::Flow {
        let outer = self.registers.that_player;
        let mut losers = crate::PlayerSet::NOBODY;
        for player in self.in_turn_order(players) {
            self.registers.that_player = Some(player);
            if self.scene().try_holds(condition)? {
                losers.insert(player);
            }
        }
        self.registers.that_player = outer;
        let (game, resolution) = self.resolving();
        crate::game::ending::lose(game, resolution, losers)?;
        self.registers.outcome =
            Outcome::of(Bitboard::EMPTY, u32::from(self.state().outcome().is_some()))?;
        Ok(())
    }
}

impl<L: Layout> Run<'_, '_, L> {
    /// What players have chosen from a shared graveyard in this resolution and not yet moved.
    pub(crate) fn shared_picks(&mut self) -> &mut Vec<(Seat, Bitboard<L::Slot>)> {
        &mut self.registers.shared_picks
    }
}
