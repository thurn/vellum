//! Costs (see [CR 118](https://yawgatog.com/resources/magic-rules/#R118)) paid while a spell or
//! ability resolves ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "The
//! action [do something] is a cost, paid when the spell or ability resolves."
//!
//! Implements: CR 107.1c, CR 118.12
//!
//! The cost of a spell or an ability is paid as it is cast or activated, by the engine's
//! casting steps. What is here is the cost an effect names ([`Effect::Unless`]), which a
//! player pays or declines in the middle of a resolution: mana ([`may_pay`]), life
//! ([`may_pay_life`]), the discard of a card ([`may_discard`]), or waterbending
//! ([`waterbend::may_pay`]).

use vellum_card::{
    Amount, Chosen, Cost, CostAction, CostPart, Effect, LibraryPosition, Measure, Objects, Place,
};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::actions::discard;
use crate::bitboard::Bitboard;
use crate::card::{Flow, ManaCost, Part, Players, Prompt, Purpose, Stop};
use crate::decision::{OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::interpret::{Run, choices, no_primitive};
use crate::layout::{Layout, Queue, index};
use crate::mana;
use crate::profile::Payment;
use crate::replacement::event::Event;
use crate::resolution::Resolution;
use crate::state::{Zone, ZoneKey};

use vellum_kernel::layout::PaymentCost;

use super::waterbend;

mod either;
mod optional;
pub(crate) use either::lose_life_unless_each;
pub use optional::forage_objects;
pub(crate) use optional::{may_pay_any_counters, may_pay_instruction};

/// Whether `player` has left the game, so that a cost they would pay is not paid (see
/// [CR 800.4f]): "If an object requires a player who has left the game to pay a cost or choose
/// whether to pay a cost, that cost is not paid." Always false in `Small`.
///
/// [CR 800.4f]: https://yawgatog.com/resources/magic-rules/#R8004f
#[inline]
fn has_left<L: Layout>(s: &crate::state::State<L>, player: Seat) -> bool {
    s.has_departures() && !s.players().contains(player)
}

/// `player` pays `cost` or does not, as an effect offers
/// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "[A player] may [do
/// something]. If [that player] [does, doesn't, or can't], [effect]." They are asked
/// `prompt`, a yes or no about the cost, and pay on a yes. A player who cannot pay is not
/// asked ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay
/// a cost without having the necessary resources to pay it fully." Returns whether they
/// paid.
///
/// See [CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g): "If an effect gives a
/// player the option to pay mana, they may activate mana abilities before taking that
/// action."
pub fn may_pay<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let none = Bitboard::EMPTY;
    if has_left(game.state, player)
        || !mana::payable(
            game.state,
            game.table,
            player,
            cost,
            none,
            mana::Paying::NOTHING,
        )?
        || !choices::yes_no(game, resolution, player, prompt.cost(cost), about)?
    {
        return Ok(false);
    }
    pay(game, resolution, player, cost)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    Ok(true)
}

/// `player` pays `amount` life or does not, as an effect offers (CR 118.12). They are asked
/// `prompt` with the amount, about the objects `about` (none, or the card the effect a no lets
/// happen would move), and pay on a yes. A player who cannot pay is not asked
/// ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a cost
/// without having the necessary resources to pay it fully." Paying life is losing it
/// (see [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)): "If a player pays life, the
/// payment is subtracted from their life total; in other words, the player loses that much
/// life." It is not damage. Returns whether they paid.
#[cold]
#[inline(never)]
pub(crate) fn may_pay_life<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    amount: L::Life,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let count = u16::try_from(amount.to_i64()).map_err(|_| crate::fixed::Full::here())?;
    if has_left(game.state, player)
        || !life::can_pay_total(game.state, game.table, player, amount)
        || !choices::yes_no(game, resolution, player, prompt.count(count), about)?
    {
        return Ok(false);
    }
    life::lose(game, player, amount)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    Ok(true)
}

/// Whether to pay life so that an [`Effect::Unless`] does not happen.
pub(crate) const UNLESS_LIFE: Prompt = Prompt::new(Purpose::UnlessPaysLife);

/// `player` pays the mana cost `cost`, which they can pay, under the profile's payment rules
/// (§10): by hand, one source tapped or one floating mana spent with each answer until
/// nothing is left to pay, or else by one of the whole payments the engine worked out.
///
/// The mana abilities they activate for it are their own doing, inside the resolution that
/// asks (see [CR 605.3a](https://yawgatog.com/resources/magic-rules/#R6053a): "A player may
/// activate an activated mana ability ... whenever a rule or effect asks for a mana payment,
/// even if it's in the middle of casting or resolving a spell or activating or resolving an
/// ability."), and name the spell or ability resolving as what they pay for.
pub fn pay<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
) -> Flow {
    pay_owing(game, resolution, player, cost, mana::Paying::NOTHING)
}

/// [`pay`] for `paying`, which says how much life the player still pays once the mana is.
fn pay_owing<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
    paying: mana::Paying<L>,
) -> Flow {
    let (none, mana) = (Bitboard::EMPTY, Prompt::new(Purpose::Mana));
    if super::outlets::offered(game.state, game.table, player) {
        return super::outlets::pay_resolving(
            game,
            resolution,
            player,
            cost.map_generic(L::Mana::from)
                .try_map_symbols()
                .expect("printed symbols fit"),
        );
    }
    if game.state.profile().payment == Payment::Manual {
        let mut remaining = cost;
        while !remaining.is_zero() {
            let options = mana::ManualOption::<L>::into_opts(mana::manual_options(
                game.state, game.table, player, remaining, none, paying,
            )?);
            let (options, step) = (options.as_slice(), mana.cost(remaining));
            let option = choices::pay(game, resolution, player, options, step)?;
            let option = mana::ManualOption::from_opt(option).expect("a manual payment option");
            let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
            sink.enter_action(player);
            let left = mana::manual_pay(s, t, sink, player, remaining, option, paying);
            sink.leave();
            remaining = left?.0;
        }
        return Ok(());
    }
    let greedy = game.state.profile().payment == Payment::Greedy;
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    let printed = cost;
    let mut cost: PaymentCost<L> =
        (cost.map_generic(L::Mana::from).try_map_symbols()).expect("printed symbols fit");
    let plans = mana::plans_matching(s, t, player, &mut cost, none, paying, |cost| {
        mana::plans(s, t, sink, player, cost, none, greedy, paying)
    })?;
    let mut opts: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for i in 0..plans.len() {
        opts.push(Opt::Plan(index::<L>(i)))?;
    }
    let plan = mana.cost(printed).part(Part::Plan);
    let Opt::Plan(i) = choices::pay(game, resolution, player, opts.as_slice(), plan)? else {
        unreachable!("a plan");
    };
    let plan = plans.get(i.into()).expect("an offered plan");
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    sink.enter_action(player);
    let paid = mana::pay(s, t, sink, player, cost, none, plan, paying);
    sink.leave();
    paid?;
    Ok(())
}

/// `player` discards one of `cards`, cards in their hand, or does not, as an effect offers
/// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "The action [do
/// something] is a cost, paid when the spell or ability resolves." They are asked `prompt`,
/// a yes or no about the cards, and on a yes choose which
/// (see [CR 701.9b](https://yawgatog.com/resources/magic-rules/#R7019b)). With no such card they
/// cannot pay and are not asked
/// ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)). Returns whether they
/// discarded.
pub fn may_discard<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    prompt: Prompt,
) -> Result<bool, Stop> {
    if cards.is_empty() || !choices::yes_no(game, resolution, player, prompt, cards)? {
        return Ok(false);
    }
    discard::discard_one_of(game, resolution, player, cards)?;
    Ok(true)
}

/// Whether to pay so that an [`Effect::Unless`] does not happen.
pub(crate) const UNLESS: Prompt = Prompt::new(Purpose::UnlessPays);

/// [`Effect::Unless`]: "[Effect] unless [player] pays [cost]"
/// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): "This means the same
/// thing as '[A player may do something else]. If [that player doesn't], [do something].'"
/// With no such player, no one pays. The outcome is the effect's, or nothing when the cost
/// was paid, except for whether it was done: "If they do" after it asks whether the cost was
/// paid ([`vellum_card::Condition::Did`]).
///
/// The cost is mana, life, mana and life together, generic mana or life for an amount that is
/// read now, the discard of one card, the sacrifice
/// of one or more permanents, tapping permanents, or waterbending ([`Cost::waterbends`]). A filter describes what a player can discard, sacrifice or tap.
pub(crate) fn unless_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Players,
    cost: Cost,
) -> Flow {
    let paid = match (run.one(player), cost.parts()) {
        (None, _) => false,
        (Some(player), _) if has_left(run.state(), player) => false,
        (Some(player), []) if cost.mana.x > 0 => {
            let x = run.scene().amount(Amount::X)?.to_u64();
            unless_generic(
                run,
                effect,
                player,
                u64::from(cost.mana.x).saturating_mul(x),
                cost,
            )?
        }
        (Some(player), []) => {
            let about = unless_about(run, effect);
            let (game, resolution) = run.resolving();
            may_pay(game, resolution, player, cost.mana, UNLESS, about)?
        }
        (Some(player), [CostPart::GenericFor(amount)]) => {
            let more = run.scene().amount(**amount)?.to_u64();
            unless_generic(run, effect, player, more, cost)?
        }
        (Some(player), [CostPart::LifeFor(amount)]) => {
            unless_life_for(run, effect, player, **amount)?
        }
        (Some(player), [CostPart::Life(n)]) if cost.mana.is_zero() => {
            let (prompt, about) = unless_life_about(run, effect);
            let (game, resolution) = run.resolving();
            may_pay_life(game, resolution, player, L::Life::from(*n), prompt, about)?
        }
        (Some(player), [CostPart::Life(n)]) => {
            let about = unless_about(run, effect);
            let (game, resolution) = run.resolving();
            may_pay_mana_and_life(game, resolution, player, cost.mana, *n, about)?
        }
        (
            Some(player),
            [
                CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: Zone::Hand,
                        filter,
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ],
        ) if cost.mana.is_zero() => unless_discards(run, effect, player, *filter)?,
        // "Ward—Discard a card at random."
        (Some(seat), [CostPart::DiscardAtRandom(n)]) if cost.mana.is_zero() => {
            unless_discards_at_random(run, seat, player, *n)?
        }
        (
            Some(player),
            [
                CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter,
                        other: false,
                        measure: Measure::Count(n),
                    },
                ),
            ],
        ) if cost.mana.is_zero() && *n > 0 => unless_sacrifices(run, player, *filter, *n)?,
        // "Unless you tap an untapped permanent you control".
        (Some(player), [CostPart::Chosen(CostAction::Tap, chosen)]) if cost.mana.is_zero() => {
            optional::may_tap(run, player, chosen)?.did
        }
        // "Unless they sacrifice a nonland permanent of their choice or discard a card."
        (Some(player), [CostPart::OneOf(alternatives)]) if cost.mana.is_zero() => {
            either::unless_either(run, effect, player, alternatives)?
        }
        // "Unless you waterbend {2}" and "Ward—Waterbend {4}".
        (Some(player), _) if cost.waterbends().is_some() => {
            let about = unless_about(run, effect);
            let (game, resolution) = run.resolving();
            waterbend::may_pay(game, resolution, player, cost.mana, UNLESS, about)?
        }
        _ => no_primitive(&cost),
    };
    run.carry_out_or_nothing((!paid).then_some(effect))?;
    run.paid_instead(paid);
    Ok(())
}

/// The mana of an [`Effect::Unless`] whose amount is known only as the instruction is reached:
/// `more` generic mana beside the mana of `cost`, for "unless its controller pays {X}" and "{1}
/// for each card in your graveyard" (see [CR 107.3a]): "While a spell is on the stack, any X in its
/// mana cost ... equals the announced value." The question names the amount, and {0} is asked for
/// too, since paying it takes the player's acknowledgment (see CR 118.5). Returns whether
/// `player` paid.
///
/// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
#[cold]
#[inline(never)]
fn unless_generic<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    more: u64,
    cost: Cost,
) -> Result<bool, Stop> {
    let generic = u64::from(cost.mana.generic).saturating_add(more);
    // A cost keeps its generic part in a byte, so more than that is a cost nobody can pay.
    let Ok(generic) = u8::try_from(generic) else {
        return Ok(false);
    };
    let mana = ManaCost {
        generic,
        x: 0,
        ..cost.mana
    };
    let about = unless_about(run, effect);
    let (game, resolution) = run.resolving();
    may_pay(game, resolution, player, mana, UNLESS, about)
}

/// The life of an [`Effect::Unless`] that is an amount, read as the ability resolves: "Ward—Pay
/// life equal to Raubahn's power." The permanent that has left is read as it last was
/// (see [CR 608.2h]): "if it's no longer in that zone, ... the effect uses the object's last known
/// information." Returns whether `player` paid.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn unless_life_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    amount: Amount,
) -> Result<bool, Stop> {
    let life = run.scene().amount(amount)?.to_i64();
    let life = L::Life::try_from_i64(life).ok_or(crate::fixed::Full::here())?;
    let (prompt, about) = unless_life_about(run, effect);
    let (game, resolution) = run.resolving();
    may_pay_life(game, resolution, player, life, prompt, about)
}

/// The objects an [`Effect::Unless`] question for mana is about: the permanents that a no would
/// destroy, sacrifice, exile or return to their owner's hand, as the Tabernacle at Pendrell
/// Vale's "destroy this creature unless you pay {1}" is about the creature that carries the
/// ability, or the spell that targeted a permanent which a no would counter, as ward's question
/// is. A counterspell's own question, "unless its controller pays {3}", stays about nothing. The player sees which permanent the payment keeps when several are asked in turn.
/// Any other effect leaves the question about nothing.
fn unless_about<L: Layout>(run: &Run<'_, '_, L>, effect: &'static Effect) -> Bitboard<L::Slot> {
    let (Effect::Destroy { objects, .. }
    | Effect::Sacrifice(objects)
    | Effect::Exile(objects)
    | Effect::Airbend(objects)
    | Effect::ReturnToHand(objects)
    | Effect::Counter(objects @ Objects::TriggeredOn)) = *effect
    else {
        return Bitboard::EMPTY;
    };
    run.scene().objects(objects)
}

/// The question of an [`Effect::Unless`] that asks for life, and the objects it is about. Where
/// the effect a no lets happen puts cards on the top or bottom of their owner's library, as
/// Sylvan Library's "For each of those cards, pay 4 life or put the card on top of your
/// library" does, the question is about those cards, and its no puts them at that end: the
/// player sees which card the payment keeps where it is. Otherwise it is about nothing.
fn unless_life_about<L: Layout>(
    run: &Run<'_, '_, L>,
    effect: &'static Effect,
) -> (Prompt, Bitboard<L::Slot>) {
    let Effect::PutIntoLibrary { objects, position } = *effect else {
        return (UNLESS_LIFE, Bitboard::EMPTY);
    };
    let end = match position {
        LibraryPosition::Top | LibraryPosition::TopAnyOrder => Place::Top,
        LibraryPosition::Bottom
        | LibraryPosition::BottomRandom
        | LibraryPosition::BottomAnyOrder => Place::Bottom,
        LibraryPosition::TopOrBottom
        | LibraryPosition::FromTopOrBottom(_)
        | LibraryPosition::FromTop(_) => {
            return (UNLESS_LIFE, Bitboard::EMPTY);
        }
    };
    (
        UNLESS_LIFE.places(Place::None, end),
        run.scene().objects(objects),
    )
}

/// The discard of an [`Effect::Unless`]: whether `player` discarded a card `filter` accepts
/// so that `effect` does not happen.
///
/// Where the effect is itself a discard by that player, "discard two cards unless you
/// discard a basic land card", the question is the discard's own, asked as one card
/// instead of that many ([`Part::Instead`]); and with one card in hand both ways discard
/// it, so nothing is asked and the effect's discard takes it. Any other effect asks whether to
/// discard at all ([`Part::Whether`]), as "Ward—Discard a card." does.
fn unless_discards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    filter: crate::filter::Filter,
) -> Result<bool, Stop> {
    let instead_of = discards_of(run, effect, player)?;
    let (game, resolution) = run.resolving();
    let hand = game.state.zone(ZoneKey::Of(player, Zone::Hand));
    if instead_of.is_some_and(|cards| cards > 0) && hand.count() == 1 {
        return Ok(false);
    }
    let words = resolution.words(game);
    let cards = filter.select(game.state, game.table, hand, player, &words);
    let discard = Prompt::new(Purpose::Discard);
    let prompt = match instead_of {
        Some(count) => discard.most(u16::from(count)).part(Part::Instead),
        None => discard.most(1).part(Part::Whether),
    };
    resolution.described_by(filter, |resolution| {
        may_discard(game, resolution, player, cards, prompt)
    })
}

/// The random discard of an [`Effect::Unless`]: whether `player` discarded `n` cards at random
/// so that the effect does not happen. A player with fewer cards can't pay and isn't asked
/// ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
#[cold]
#[inline(never)]
fn unless_discards_at_random<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    players: Players,
    n: u8,
) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    let hand = game.state.zone(ZoneKey::Of(player, Zone::Hand));
    let prompt = Prompt::new(Purpose::UnlessDiscardsAtRandom).count(u16::from(n));
    if hand.count() < u32::from(n)
        || !choices::yes_no(game, resolution, player, prompt, Bitboard::EMPTY)?
    {
        return Ok(false);
    }
    discard::at_random_instruction(run, players, Amount::Fixed(n))?;
    Ok(true)
}

/// Returns the filter and count when `cost` is a pure sacrifice cost of one or more
/// permanents on the battlefield, as [`Effect::Unless`] accepts in [`unless_sacrifices`].
pub(crate) fn unless_sacrifice_cost(cost: Cost) -> Option<(crate::filter::Filter, u8)> {
    if !cost.mana.is_zero() {
        return None;
    }
    match cost.parts() {
        [
            CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    zone: Zone::Battlefield,
                    filter,
                    other: false,
                    measure: Measure::Count(n),
                },
            ),
        ] if *n > 0 => Some((*filter, *n)),
        _ => None,
    }
}

/// Offers a sacrifice only if the player can pay ([CR 118.3]): "A player can't pay
/// a cost without having the necessary resources to pay it fully." Returns the chosen
/// permanents without sacrificing them yet, so callers that ask multiple players in turn
/// order (see [CR 101.4]) can collect every choice against the same battlefield before
/// sacrificing them simultaneously. The question is the sacrifice's own, a yes or no
/// ([`Part::Whether`]) about the permanents a yes picks among, as Arena asks "Sacrifice
/// two permanents?" over Decline and a count of those picked.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(crate) fn choose_unless_sacrifices<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: crate::filter::Filter,
    n: u8,
    excluded: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Stop> {
    if has_left(run.state(), player) {
        return Ok(None);
    }
    let (game, resolution) = run.resolving();
    let controlled = game
        .state
        .in_zone(Zone::Battlefield)
        .filter(|slot| game.state.controller(slot) == player)
        & !excluded;
    let words = resolution.words(game);
    let controlled =
        crate::continuous::rule_change::sacrificable(game.state, game.table, controlled);
    let candidates = filter.select(game.state, game.table, controlled, player, &words);
    if n > 1 {
        return choose_unless_sacrifices_several(game, resolution, player, candidates, n);
    }
    let prompt = Prompt::new(Purpose::Sacrifice).most(1);
    let Some(slot) = choices::may_pick(game, resolution, player, candidates, prompt)? else {
        return Ok(None);
    };
    let slot = if candidates.count() == 1 {
        crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?
    } else {
        slot
    };
    Ok(Some(Bitboard::single(slot)))
}

/// Offers and immediately performs the sacrifice of an [`Effect::Unless`] for one player.
#[cold]
#[inline(never)]
fn unless_sacrifices<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: crate::filter::Filter,
    n: u8,
) -> Result<bool, Stop> {
    let Some(chosen) = choose_unless_sacrifices(run, player, filter, n, Bitboard::EMPTY)? else {
        return Ok(false);
    };
    let permanents = run.state().permanents_in(chosen);
    crate::actions::sacrifice::sacrifice_all(run.game(), permanents)?;
    Ok(true)
}

/// Chooses `n` of `candidates`, more than one, to sacrifice all at once as one cost
/// (see CR 701.21a): asked only when `player` has that many (CR 118.3), as a yes or no about
/// the candidates, then a pick of each.
#[cold]
#[inline(never)]
fn choose_unless_sacrifices_several<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    candidates: Bitboard<L::Slot>,
    n: u8,
) -> Result<Option<Bitboard<L::Slot>>, Stop> {
    let prompt = Prompt::new(Purpose::Sacrifice).most(n.into());
    let whether = prompt.part(Part::Whether);
    if candidates.count() < u32::from(n)
        || !choices::yes_no(game, resolution, player, whether, candidates)?
    {
        return Ok(None);
    }
    let n = u32::from(n);
    let chosen = choices::pick_up_to(game, resolution, player, candidates, n, n, prompt)?;
    Ok(Some(chosen))
}

/// `player` pays `mana` and `life` life together, or does not, as an [`Effect::Unless`] offers
/// ([CR 118.12a]): one question with both, asked only when both can be paid ([CR 118.3]): "A
/// player can't pay a cost without having the necessary resources to pay it fully." Ward's
/// "Ward—{2}, Pay 2 life." Returns whether they paid.
///
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
fn may_pay_mana_and_life<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    mana: ManaCost,
    life: u8,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let amount = L::Life::from(life);
    let none = Bitboard::EMPTY;
    let prompt = UNLESS.cost(mana).count(life.into());
    // The mana abilities leave the life the player pays with the mana (see CR 119.4).
    let paying = mana::Paying::NOTHING.owing(life.into());
    if !life::can_pay_total(game.state, game.table, player, amount)
        || !mana::payable(game.state, game.table, player, mana, none, paying)?
        || !choices::yes_no(game, resolution, player, prompt, about)?
    {
        return Ok(false);
    }
    pay_owing(game, resolution, player, mana, paying)?;
    life::lose(game, player, amount)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    Ok(true)
}

/// How many cards `effect` has `player` discard, when it is a discard by that player.
#[expect(
    clippy::too_many_lines,
    reason = "the exhaustive match classifies each effect instruction"
)]
fn discards_of<L: Layout>(
    run: &Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
) -> Result<Option<u8>, crate::fixed::Full> {
    Ok(match *effect {
        Effect::Discard { player: who, count } if run.one(who) == Some(player) => {
            Some(run.scene().byte_amount(count)?)
        }
        Effect::Sequence(_)
        | Effect::RollDie(vellum_card::Roll { .. })
        | Effect::If { .. }
        | Effect::May { .. }
        | Effect::Unless { .. }
        | Effect::ForEachPlayer { .. }
        | Effect::ForEachObject { .. }
        | Effect::ForEachColor(_)
        | Effect::Repeat { .. }
        | Effect::Choose { .. }
        | Effect::ChooseCards { .. }
        | Effect::KeepByPowerSacrificeRest { .. }
        | Effect::KeepByTypeSacrificeRest { .. }
        | Effect::SacrificeChosen { .. }
        | Effect::ChooseAtRandom(_)
        | Effect::ChooseFor(_)
        | Effect::LookAt { .. }
        | Effect::ChooseValue { .. }
        | Effect::Counter(_)
        | Effect::CounterInto { .. }
        | Effect::CopySpell { .. }
        | Effect::Destroy { .. }
        | Effect::Regenerate(_)
        | Effect::Tap(_)
        | Effect::Untap(_)
        | Effect::SkipNextUntap(_)
        | Effect::Unattach(_)
        | Effect::ExiledInstead { .. }
        | Effect::PhaseOut(_)
        | Effect::Goad(_)
        | Effect::SetPrepared { .. }
        | Effect::Exile(_)
        | Effect::Airbend(_)
        | Effect::ExileUntilThisLeaves(_)
        | Effect::ExileLinked(_)
        | Effect::Sacrifice(_)
        | Effect::ReturnToHand(_)
        | Effect::PutIntoGraveyard(_)
        | Effect::ReturnToBattlefield(_)
        | Effect::PutOntoBattlefield(_)
        | Effect::PutOntoAttached { .. }
        | Effect::ReturnTransformed { .. }
        | Effect::Transform(_)
        | Effect::Meld(_)
        | Effect::Flip(_)
        | Effect::Reveal(_)
        | Effect::PutIntoLibrary { .. }
        | Effect::PutBack { .. }
        | Effect::PutAnyOnBottom { .. }
        | Effect::Shuffle { .. }
        | Effect::ChangeSpeed { .. }
        | Effect::ShuffleInto { .. }
        | Effect::Dig { .. }
        | Effect::ExileUntil { .. }
        | Effect::RevealUntil { .. }
        | Effect::Fateseal { .. }
        | Effect::Wish { .. }
        | Effect::Search { .. }
        | Effect::SearchZones { .. }
        | Effect::Draw { .. }
        | Effect::Discard { .. }
        | Effect::DiscardCards(_)
        | Effect::DiscardUpTo { .. }
        | Effect::DiscardAtRandom { .. }
        | Effect::Mill { .. }
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore(_)
        | Effect::Keyword(_)
        | Effect::ManifestDread(_)
        | Effect::Manifest(_)
        | Effect::Amass { .. }
        | Effect::Subgame
        | Effect::FlipCoin(_)
        | Effect::DealDamage { .. }
        | Effect::PreventDamage { .. }
        | Effect::GainLife { .. }
        | Effect::LoseLife { .. }
        | Effect::LoseLifeUnlessEach { .. }
        | Effect::SetLife { .. }
        | Effect::CreateTokens { .. }
        | Effect::CreateSizedTokens(_)
        | Effect::CreateCopies { .. }
        | Effect::BecomeCopy { .. }
        | Effect::Mutate(_)
        | Effect::AddCounters { .. }
        | Effect::Earthbend { .. }
        | Effect::AddPlayerCounters { .. }
        | Effect::DistributeCounters { .. }
        | Effect::MayPayAnyCounters { .. }
        | Effect::MayPay { .. }
        | Effect::RemoveCounters { .. }
        | Effect::RemoveAllCounters(_)
        | Effect::DoubleCounters { .. }
        | Effect::MoveCounter { .. }
        | Effect::PutCountersOf { .. }
        | Effect::AddCountersUpTo { .. }
        | Effect::EntersWithAdditional { .. }
        | Effect::Monstrosity(_)
        | Effect::Adapt(_)
        | Effect::MarkAbilityUsed
        | Effect::ItBecomes(_)
        | Effect::Proliferate
        | Effect::AddMana { .. }
        | Effect::AddManaOfKind { .. }
        | Effect::AddManaKept { .. }
        | Effect::AddManaInAnyCombination { .. }
        | Effect::AddManaOfOneColor { .. }
        | Effect::AddProduct { .. }
        | Effect::Modify { .. }
        | Effect::ModifyByChoice(_)
        | Effect::ChangeText { .. }
        | Effect::ExchangeLife { .. }
        | Effect::ExchangeControl(..)
        | Effect::DealDamageSplit { .. }
        | Effect::DealDamageFrom { .. }
        | Effect::Fight(..)
        | Effect::Attach { .. }
        | Effect::ChangeRule { .. }
        | Effect::ReplaceDamage { .. }
        | Effect::ChangeMana { .. }
        | Effect::GainGraveyardCast { .. }
        | Effect::PermitCast { .. }
        | Effect::MayCast { .. }
        | Effect::UntapUpTo { .. }
        | Effect::Delay { .. }
        | Effect::GrantTrigger { .. }
        | Effect::Reflexive { .. }
        | Effect::GetEmblem { .. }
        | Effect::WinGame(_)
        | Effect::TakeDesignation { .. }
        | Effect::VentureIntoUndercity { .. }
        | Effect::Venture { .. }
        | Effect::RingTempts(_)
        | Effect::LoseGame(_)
        | Effect::ControlPlayer(..)
        | Effect::RestartGame { .. }
        | Effect::CumulativeUpkeep
        | Effect::OnStack(_)
        | Effect::EndTurn
        | Effect::AdditionalStep(_)
        | Effect::AdditionalPhases { .. }
        | Effect::ExtraTurn(..) => None,
    })
}
