//! The choices of [`vellum_card::ChoiceEffect`]: a creature type chosen in secret, which the
//! source remembers and a cost reveals later, up to one permanent for each player, which token
//! to create, whether to put a counter or remove one, a guess at the kind of the top card, which
//! card to copy by name, and how many coins to flip.
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::{
    Amount, Arrival, CardDef, ChoiceEffect, ChosenKind, CostAction, CounterKind, Duration, Filter,
    LibraryOrder, ManaCost, ModeIx, ModePicks, Modification, Objects, Players, Prompt, Purpose,
    Subtype, Types,
};
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;
use vellum_kernel::reference::Permanent;

mod alternate;
mod balance;
mod bid;
mod colors;
mod copy_left;
mod counter_rest;
mod destroyed;
mod divided;
mod draft_exiled;
mod each_of;
mod exile_offers;
mod graveyard;
mod hand_reveal;
mod keeps;
mod kinds;
mod multi_player;
mod named_hand;
mod own;
mod piles;
mod random_opponent;
mod redistribute;
mod reveal_matches;
mod secret_numbers;
mod tiebreak;
mod vote;

use crate::actions::reveal::reveal;
use crate::actions::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{StackEntry, Zone, ZoneKey};
use crate::table::GameTable;
use crate::zones::{
    counters::{self, Putter},
    tokens,
};

pub(in crate::interpret) use own::exile_times;

/// Carries out an [`Effect::Choice`](vellum_card::Effect::Choice). Out of line: a game without a
/// card that chooses so never comes here.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_lines, reason = "one arm for each choice")]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    choice: ChoiceEffect,
) -> Result<Outcome<L>, Stop> {
    match choice {
        ChoiceEffect::ChooseSecretly { kind, among } => secretly(run, kind, among),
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
        ChoiceEffect::CreateOneOf { tokens } => create_one_of(run, tokens),
        ChoiceEffect::ModifyOneOf {
            objects,
            duration,
            options,
        } => modify_one_of(run, objects, duration, options),
        ChoiceEffect::ReturnEitherFace(cards) => return_either_face(run, cards),
        ChoiceEffect::ReturnOneOf { player, among } => own::return_one(run, player, among),
        ChoiceEffect::ChooseOwnedFrom {
            from,
            owners,
            filter,
        } => own::choose_for_each_owner(run, from, owners, filter),
        ChoiceEffect::NoteUnnotedCreatureType => note_type(run),
        ChoiceEffect::PutEachKindAmong { among, onto } => {
            counters::each_kind::instruction(run, among, onto)
        }
        ChoiceEffect::AddCountersOfChoice { objects, options } => {
            counters::any::add_counted_of_choice_instruction(run, objects, options)
        }
        ChoiceEffect::PutOrRemoveCounter { on, kind } => put_or_remove(run, on, kind),
        ChoiceEffect::AdjustEachCounterKind { on } => adjust_each_kind(run, on),
        ChoiceEffect::AddEachCounterKind { to } => {
            Ok(crate::zones::proliferate::add_each_kind(run, to)?)
        }
        ChoiceEffect::MoveAnyNumber { from, to, kind } => match kind {
            Some(kind) => counters::moved::any_number(run, from, to, kind),
            None => counters::moved::some(run, from, to, counters::moved::Least::None),
        },
        ChoiceEffect::SeparatePermanents {
            separator,
            whose,
            among,
            chooser,
        } => separate_permanents(run, (separator, chooser), whose, among),
        ChoiceEffect::SeparatePermanentsRandom { piles, among } => {
            piles::sacrifice_random_pile(run, usize::from(piles), among)
        }
        ChoiceEffect::AddManaCostOf(of) => crate::mana::add_mana_cost_of(run, of),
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
        ChoiceEffect::ChooseLandOrNonlandOpponentGuesses => land_guess(run),
        ChoiceEffect::GuessChosenManaValue { player, over } => guess_mv(run, player, over),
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
        ChoiceEffect::ChooseUnchosenCardCopy(names) => copy_unchosen_card(run, names),
        ChoiceEffect::FlipCoinsRange(flips) => crate::actions::coins::flip_chosen(run, flips),
        ChoiceEffect::ChooseColors => colors::instruction(run),
        ChoiceEffect::RemoveAnyCountersAmong { among, kind } => {
            counters::any::remove_among_instruction(run, among, kind)
        }
        ChoiceEffect::RemoveUpToAmong { among, kind, max } => {
            counters::any::remove_up_to_among_instruction(run, among, kind, max)
        }
        ChoiceEffect::RemoveAnyKindsAmong { among } => {
            counters::any::remove_any_kinds_among_instruction(run, among)
        }
        ChoiceEffect::MoveCountersAmong { from, to, kind } => {
            counters::moved::move_among(run, from, to, kind)
        }
        ChoiceEffect::DuplicateCounterKind { to } => {
            counters::any::duplicate_kind_instruction(run, to)
        }
        ChoiceEffect::AddOrRemoveCounterKind { to } => {
            counters::any::add_or_remove_kind_instruction(run, to)
        }
        ChoiceEffect::OpponentAtRandom {
            not_attacked_last_combat: spared,
        } => Ok(random_opponent::choose(run, spared)?),
        ChoiceEffect::FlipUntilLoss => Ok(crate::actions::coins::flip_until_loss(run)?),
        ChoiceEffect::FlipCoinEachPlayer { players } => {
            Ok(crate::actions::coins::flip_each_player(run, players)?)
        }
        ChoiceEffect::DistributeMovedCounters { from, to, kind } => {
            crate::zones::counters::moved::distribute(run, from, to, kind)
        }
        ChoiceEffect::FlipCoinForEach { among } => {
            Ok(crate::actions::coins::flip_for_each(run, among)?)
        }
        ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        } => crate::actions::coins::flip_pair(run, both_heads, both_tails),
        ChoiceEffect::KeepInGraveyardExileRest { players, keep } => {
            graveyard::keep_and_exile_rest(run, players, keep)
        }
        ChoiceEffect::ExileOneOfOwn { player, zones } => own::exile_one(run, player, zones),
        ChoiceEffect::RevealForDestroyed { matching } => destroyed::reveal_for_each(run, matching),
        ChoiceEffect::DealDividedDamage {
            from,
            among,
            chooser,
            amount,
        } => divided::deal(run, (from, among), chooser, amount),
        ChoiceEffect::SacrificeByFilters { players, filters } => {
            sacrifice::by_filters(run, players, filters)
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
            multi_player::distinct_by_opponents(run, filter)
        }
        ChoiceEffect::EachChoosesOwn { players, among } => {
            multi_player::each_chooses_own(run, players, among)
        }
        ChoiceEffect::DiscardOrSacrifice { players, with_you } => {
            multi_player::discard_or_sacrifice(run, players, with_you)
        }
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
        ChoiceEffect::PutCounterSacrificeRest {
            players,
            among,
            kind,
        } => counter_rest::instruction(run, players, among, kind),
        ChoiceEffect::BalanceToFewest => balance::balance_to_fewest(run),
        ChoiceEffect::KeepAmountSacrificeRest {
            players,
            among,
            count,
        } => keeps::permanents(run, players, among, count),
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
        ChoiceEffect::FlipUntilAllHeads { with, damage } => Ok(
            crate::actions::coins::flip_until_all_heads(run, with, damage)?,
        ),
        ChoiceEffect::DraftExiled { tapped } => draft_exiled::instruction(run, tapped),
        ChoiceEffect::ChooseOneOfEach { among, prompt } => {
            each_of::choose_one_of_each(run, among, prompt)
        }
        ChoiceEffect::NameCardOpponentGuessesInHand { guesser } => {
            named_hand::name_and_guess(run, guesser)
        }
        ChoiceEffect::FlipUntilLossOrStop { rewards } => Ok(
            crate::actions::coins::flip_until_loss_or_stop(run, rewards)?,
        ),
        ChoiceEffect::PutChosenCounterKind {
            objects,
            kinds,
            count,
        } => each_of::put_chosen_counter_kind(run, *objects, kinds, *count),
        ChoiceEffect::BidLife => bid::life(run),
        ChoiceEffect::Vote { options, then } => vote::instruction(run, options, then),
        ChoiceEffect::VoteForOne { among } => vote::for_one(run, among),
        ChoiceEffect::RedistributeLifeTotals => redistribute::life_totals(run),
        ChoiceEffect::AlternateExileFromHand { player } => alternate::exile_from_hand(run, player),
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
    let offered = |n| (t.subtypes().subtype(n)).is_some_and(|subtype| among.contains(&subtype));
    let prompt = Prompt::new(kind.purpose());
    let about = Bitboard::single(source.slot);
    let value = choices::catalog_among(game, resolution, you, kind, prompt, about, offered)?;
    game.state.choose_secretly(source.slot, value, you)?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// "Note a creature type that hasn't been noted for this Saga." The controller chooses as the
/// instruction is reached (see CR 608.2d) and the source remembers the type
/// ([`vellum_kernel::State::note_creature_type`]). A type can be noted after the source has left:
/// the ability does as much as it can (see CR 609.3), and what it goes on to do needs only the
/// type.
fn note_type<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    // The object the ability came from, though it may have left since (see CR 113.7a).
    let (source, info) = (run.scene().subject.of.source, run.scene().subject.info);
    let kind = ChosenKind::CreatureType;
    let numbers = ChosenValue::<L>::candidates(run.game().table, kind);
    let unnoted: Vec<u8> = numbers
        .filter(|&n| !source.is_some_and(|source| run.state().has_noted_type(source, info, n)))
        .collect();
    let about = source
        .filter(|&source| run.state().permanent(source).is_some())
        .map_or(Bitboard::EMPTY, |source| Bitboard::single(source.slot));
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(kind.purpose());
    let offered = |n| unnoted.contains(&n);
    let value = choices::catalog_among(game, resolution, you, kind, prompt, about, offered)?;
    game.sink.note(Event::ValueChosen { player: you, value });
    if let Some(source) = source {
        (game.state).note_creature_type(game.table, source, value.number())?;
    }
    run.remember_chosen(value);
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// "For each player, [act on] up to one nonbasic land that player controls": the ability's
/// controller makes every choice (see [CR 608.2d]): "the player announces these while applying
/// the effect." One question for each player who controls such a permanent, in turn order from
/// the active player. The outcome is every permanent chosen, for the next instruction to act on
/// at once. With `must`, "for each player, choose a creature that player controls", none may be
/// left out.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn for_each_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    prompt: Prompt,
    must: bool,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let permanents = run.state().permanents().slots();
    let candidates = run.scene().passing(permanents, among);
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let theirs = candidates.filter(|slot| run.state().controller(slot) == player);
        if theirs.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(among, |resolution| {
            if must {
                choices::pick(game, resolution, you, theirs, prompt).map(Some)
            } else {
                choices::pick_or_end(game, resolution, you, theirs, prompt)
            }
        })?;
        if let Some(slot) = picked {
            chosen.insert(slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "Separate all permanents target player controls into two piles", and the choice of one, for each
/// of `whose` in turn order. The first of `roles` separates and the second chooses: the player whose
/// permanents they are where it names the same players as `whose`.
///
/// The separator picks the permanents of the first pile, and the rest are the second (see
/// CR 700.3a). Either pile may be empty (see CR 700.3d), and the choice is asked even then. With no
/// permanent nothing is asked. A permanent that is attached to another may be in the other pile.
/// The outcome is every permanent of the piles chosen, for the next instruction to act on at once.
fn separate_permanents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    roles: (Players, Players),
    whose: Players,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let count = |slots: Bitboard<L::Slot>| u16::try_from(slots.count()).unwrap_or(u16::MAX);
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(whose) {
        let all = piles::left(run, player, among, Bitboard::EMPTY);
        let role = |run: &Run<'_, '_, L>, who| {
            if who == whose {
                Some(player)
            } else {
                run.chooser(who)
            }
        };
        let (Some(separator), Some(chooser)) = (role(run, roles.0), role(run, roles.1)) else {
            continue;
        };
        if all.is_empty() {
            continue;
        }
        let first = piles::next_pile(run, separator, player, among, Bitboard::EMPTY)?;
        let second = piles::left(run, player, among, first);
        let prompt = Prompt::pile_of_permanents(player, count(first | second));
        let (game, resolution) = run.resolving();
        let takes_first = resolution.described_by(among, |resolution| {
            choices::choose_pile(game, resolution, chooser, first, prompt)
        })?;
        chosen |= if takes_first { first } else { second };
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "For each player, choose a creature or planeswalker card in that player's graveyard." The
/// ability's controller makes every choice as the instruction is reached (see [CR 608.2d]), in
/// turn order from the active player. A player with no such card is passed over. The outcome is
/// every card chosen, for the next instruction to move at once.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn in_each_graveyard<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let graveyard = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        let theirs = run
            .scene()
            .passing(run.state().only_cards(graveyard), among);
        if theirs.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(among, |resolution| {
            choices::pick(game, resolution, you, theirs, prompt)
        })?;
        chosen.insert(picked);
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "[Chooser] chooses one of `among`. You may pay `cost`. If you do, repeat this process except
/// that they can't choose a card already chosen" (see [CR 608.2d]). Stops when no unchosen card
/// remains or when the ability's controller declines (or cannot pay) `cost`. The outcome is the
/// last card chosen, or nothing if `among` is empty.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn choose_until_unpaid<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chooser: Players,
    among: Objects,
    cost: ManaCost,
) -> Result<Outcome<L>, Stop> {
    let Some(chooser) = run.chooser(chooser) else {
        return Ok(Outcome::NOTHING);
    };
    let you = run.you();
    let mut excluded = Bitboard::EMPTY;
    let mut last = Bitboard::EMPTY;
    let pick_prompt = Prompt::new(Purpose::Choose).most(1);
    let pay_prompt = Prompt::new(Purpose::MayPay);
    loop {
        let remaining = run.scene().objects(among) & !excluded;
        if remaining.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let picked = choices::pick(game, resolution, chooser, remaining, pick_prompt)?;
        excluded.insert(picked);
        last = Bitboard::single(picked);
        // When every card has been chosen, there is no further question and the last card stays
        // the last chosen one.
        let more = run.scene().objects(among) & !excluded;
        if more.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let paid = crate::casting::payment::may_pay(game, resolution, you, cost, pay_prompt, last)?;
        if !paid {
            break;
        }
    }
    Ok(Outcome::acted_on(run.state(), last))
}

/// "Create your choice of a Blood token, a Clue token, or a Food token." The ability's controller
/// chooses as the instruction is reached (see [CR 608.2d]): "the player announces these while
/// applying the effect." Each option is the token's number in the game table. The token is then
/// created as any other is, so a replacement of what is created applies to it.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn create_one_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    offered: &'static [&'static CardDef],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let (game, resolution) = run.resolving();
    let t = game.table;
    let numbers = (offered.iter()).map(|&token| {
        t.token_choice_number(token)
            .expect("the table numbers each token its cards offer")
    });
    let prompt = Prompt::new(Purpose::CreateTokenKind);
    let chosen = choices::number_among(game, resolution, you, numbers, prompt)?;
    let (_, token) = (t.token_choice::<L::Card>(chosen)).expect("a number that was offered");
    tokens::create_instruction(run, Players::You, token, Amount::Fixed(1), Arrival::NONE)
}

/// "Target permanent becomes your choice of a blue Frog creature or a blue Octopus creature."
/// The ability's controller chooses as the instruction is reached (see [CR 608.2d]), and each
/// option is its place among those written. The chosen modifications then begin as any
/// resolving continuous effect does. With nothing left to modify, nothing is asked.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn modify_one_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    duration: Duration,
    options: &'static [&'static [Modification]],
) -> Result<Outcome<L>, Stop> {
    if run.permanents(objects).is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let (game, resolution) = run.resolving();
    let places = (0..).take(options.len());
    let place = choices::number_among(game, resolution, you, places, Prompt::new(Purpose::OneOf))?;
    let chosen = options[usize::from(place)];
    continuous::instruction(run, objects, chosen, duration)
}

/// "Return this card from your graveyard to the battlefield face up or face down." The ability's
/// controller chooses as the instruction is reached (see [CR 608.2d]), face up as option 0 and
/// face down as option 1, and the cards return that way. A card that has left the zone it was in
/// is another object (see CR 400.7), so with none left nothing is asked.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn return_either_face<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Stop> {
    if run.elsewhere_than(cards, Zone::Battlefield).is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let (game, resolution) = run.resolving();
    let place = choices::number_among(game, resolution, you, 0..2, Prompt::new(Purpose::OneOf))?;
    if place == 0 {
        Ok(crate::zones::return_instruction(run, cards)?)
    } else {
        crate::actions::return_face_down::instruction(run, cards)
    }
}

/// "Put a lore counter on target Saga you control or remove one from it." The ability's
/// controller chooses as the instruction is reached (see [CR 608.2d]): "the player announces
/// these while applying the effect." The same text says they "can’t choose an option that’s
/// illegal or impossible", so a permanent with no such counter just gets one, unasked. A yes
/// puts it and a no removes one. A permanent that has left the battlefield gets neither. The
/// outcome is the permanent.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn put_or_remove<L: Layout>(
    run: &mut Run<'_, '_, L>,
    on: Objects,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut named = run.permanents(on);
    let Some(permanent) = run.state().next_permanent(&mut named) else {
        return Ok(Outcome::NOTHING);
    };
    let about = Bitboard::single(permanent.slot());
    put_or_remove_one(run, you, permanent, kind)?;
    Ok(Outcome::acted_on(run.state(), about))
}

/// "For each kind of counter on target permanent, put another counter of that kind on it or
/// remove one from it." The kinds are those it has as this applies, each asked about apart
/// (see [CR 608.2d]; see [CR 122.1]).
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
fn adjust_each_kind<L: Layout>(run: &mut Run<'_, '_, L>, on: Objects) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut named = run.permanents(on);
    let Some(permanent) = run.state().next_permanent(&mut named) else {
        return Ok(Outcome::NOTHING);
    };
    let kinds: Vec<CounterKind> = (CounterKind::ALL.iter().copied())
        .filter(|&kind| !run.state().counters_of(permanent.slot(), kind).is_zero())
        .collect();
    if kinds.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    for kind in kinds {
        put_or_remove_one(run, you, permanent, kind)?;
    }
    Ok(Outcome::acted_on(
        run.state(),
        Bitboard::single(permanent.slot()),
    ))
}

/// Asks `you` whether to put a counter of `kind` on `permanent` or remove one, and does it.
fn put_or_remove_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    you: Seat,
    permanent: Permanent<L>,
    kind: CounterKind,
) -> Result<(), Stop> {
    let about = Bitboard::single(permanent.slot());
    let has = !run.state().counters_of(permanent.slot(), kind).is_zero();
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::PutOrRemoveCounter).most(kind as u16);
    if !has || choices::yes_no(game, resolution, you, prompt, about)? {
        counters::add(game, permanent, kind, L::Count::ONE, Putter::effect(you))?;
    } else {
        counters::remove(game, permanent, kind, L::Count::ONE)?;
    }
    Ok(())
}

/// "Choose land or nonland. An opponent guesses whether the top card of your library is the
/// chosen kind. Reveal that card." The controller chooses the kind, then which opponent guesses
/// where there are several (see [CR 608.2d]): "the player announces these while applying the
/// effect." The opponent answers without seeing the card, which is then revealed whatever the
/// answer (see CR 701.20a). The guess is right when "yes" meets a card of the kind or "no" one
/// that is not; an empty library has no card, so no guess about it is right. The outcome did
/// something when the guess was right.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn land_guess<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    // About no object: a card in the question would cover the battlefield with its tray.
    let about = Bitboard::EMPTY;
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::ChooseLandOrNonland);
    let land = choices::yes_no(game, resolution, you, prompt, about)?;
    let Some(opponent) = choices::choose_opponent(run, you, Players::EachOpponent)? else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::GuessTopCardKind).most(u16::from(land));
    let yes = choices::yes_no(game, resolution, opponent, prompt, about)?;
    let Some(card) = run.state().library(you).last().copied() else {
        return Ok(Outcome::NOTHING);
    };
    reveal(run.game(), you, card);
    let lands = (run.scene()).passing(Bitboard::single(card), Filter::Types(Types::LAND));
    let of_kind = lands.is_empty() != land;
    if yes == of_kind {
        Ok(Outcome::of(Bitboard::EMPTY, 1)?)
    } else {
        Ok(Outcome::NOTHING)
    }
}

/// "[Player] guesses whether the card's mana value is greater than `over`": `player` guesses
/// whether the card privately chosen by the preceding instruction has mana value greater than
/// `over` (see CR 608.2d, see CR 202.3d, see CR 202.3e, see CR 709.4b). The card stays
/// unrevealed. When the guess is wrong, the outcome carries that hidden card so a following
/// `Condition::Did` branch can offer to cast it without revealing a right guess or a declined
/// cast.
fn guess_mv<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    over: u8,
) -> Result<Outcome<L>, Stop> {
    let Some(card) = run.scene().objects(Objects::Those).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(guesser) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::GuessManaValue).count(u16::from(over));
    // Option 0 is "Greater than `over`" and option 1 is "`over` or less".
    let guess = choices::number_among(game, resolution, guesser, [0, 1], prompt)?;
    let guessed_over = guess == 0;
    let actually_over = game.state.mana_value(game.table, card) > u64::from(over);
    if guessed_over == actually_over {
        Ok(Outcome::NOTHING)
    } else {
        Ok(Outcome {
            hidden: true,
            ..Outcome::acted_on(game.state, Bitboard::single(card))
        })
    }
}

/// "Choose a card name that hasn't been chosen from among [names]. Create a copy of the card with
/// the chosen name. You may cast the copy." The controller chooses as the instruction is reached
/// (see [CR 608.2d]): "the player announces these while applying the effect." The source remembers
/// each name chosen, by its place in `names`, as it remembers a mode
/// ([`vellum_kernel::State::modes_chosen_before`]), whether or not the copy is cast. With none left
/// there is nothing to do (see CR 609.3).
///
/// The copy is outside the game (see [CR 707.13]): the player "creates the copy outside of the
/// game." It is cast from there while the ability is still resolving (see CR 608.2g), and one that is
/// not cast ceases to exist (see [CR 704.5e]): "If a copy of a card is in any zone other than the
/// stack or the battlefield, it ceases to exist." The outcome is the spell cast, if any.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 704.5e]: https://yawgatog.com/resources/magic-rules/#R7045e
/// [CR 707.13]: https://yawgatog.com/resources/magic-rules/#R70713
fn copy_unchosen_card<L: Layout>(
    run: &mut Run<'_, '_, L>,
    names: &'static [&'static str],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let of = run.scene().subject.of;
    let before = run.state().modes_chosen_before(&of, false);
    let (game, resolution) = run.resolving();
    let t = game.table;
    // The place of each name left in the list, and its card's number in the game table.
    let left: Vec<(u8, u8)> = (0..)
        .zip(names)
        .filter(|&(place, _)| before & (1 << place) == 0)
        .filter_map(|(place, name)| Some((place, t.copied_card_number(name)?)))
        .collect();
    if left.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let numbers = left.iter().map(|&(_, number)| number);
    let prompt = Prompt::new(Purpose::CardToCopy);
    let chosen = choices::number_among(game, resolution, you, numbers, prompt)?;
    let &(place, _) =
        (left.iter().find(|&&(_, number)| number == chosen)).expect("a number that was offered");
    let (card, _) = (t.token_choice::<L::Card>(chosen)).expect("a number that was offered");
    let picked = ModePicks::default().with(ModeIx::new(place));
    game.state.remember_modes_chosen(&of, picked, false)?;
    let value = ChosenValue::Name(Some(card));
    game.sink.note(Event::ValueChosen { player: you, value });
    let copy = game.state.make_named_card_copy(t, card, you)?;
    let offered = Bitboard::single(copy);
    if crate::casting::start::offer(game, resolution, offered, you, false)?.is_none() {
        game.state.cease_to_exist(copy)?;
        return Ok(Outcome::of(Bitboard::EMPTY, 1)?);
    }
    Ok(Outcome::acted_on(run.state(), offered))
}

/// The value the cost of the activated ability `entry` revealed
/// ([`CostAction::RevealChoice`]), which its X keeps while it is on the stack and after.
#[cold]
#[inline(never)]
pub(super) fn revealed<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<ChosenValue<L>> {
    let ability = entry.ability_in(t)?;
    if !ability.cost().does(CostAction::RevealChoice) {
        return None;
    }
    let x = vellum_kernel::UnsignedNumber::to_u32_saturating(entry.x);
    ChosenValue::of_x(ChosenKind::CreatureType, x)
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
        then: Effect::LoseGame(Players::ThatPlayer),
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
