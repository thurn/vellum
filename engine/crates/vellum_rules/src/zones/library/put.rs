//! Where the cards a player looked at, revealed or found go ([`PutTo`]), and where the cards
//! left over go ([`LibraryRest`]).
//!
//! Implements: none. Uses the zone mutators and the library's ordering.

use vellum_card::{
    Amount, Choose, ChooseTotal, Filter, Keywords, LibraryOrder, LibraryRest, ManaCost, PutTo,
    Quality, Stat, Taken, Types, prompt,
};
use vellum_kernel::effects::LayerChange;
use vellum_kernel::store::Duration;

use super::{may_take_from_look, order_on_top, put_into, put_on_bottom_in_random_order, revealed};
use crate::actions::{manifest, reveal};
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::casting::targets::different::differ;
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Event, Reason};
use crate::resolution::Resolution;
use crate::state::Zone;
use crate::zone::Place;
use crate::zones;

/// `player` puts `cards` where `to` names, all in one event, so that what triggers on their
/// arrival sees them together. Onto the battlefield they enter under `player`'s control
/// (see [CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)): "If an effect
/// instructs a player to put an object onto the battlefield, that object enters the
/// battlefield under that player's control unless the effect states otherwise." Cards put
/// into a hand revealed are each shown first (see CR 701.20a).
pub(crate) fn put_to<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    to: PutTo,
) -> Result<(), Full> {
    if cards.is_empty() {
        return Ok(());
    }
    match to {
        PutTo::Hand { reveal } => {
            if reveal {
                for &slot in game.state.in_game_order(game.table, cards)?.iter() {
                    reveal::reveal(game, player, slot);
                }
            }
            zones::move_all_by(game, player, cards, Zone::Hand, Reason::Effect)
        }
        // A look offers the transform once the card is there (`choose_from_look`).
        PutTo::Battlefield { tapped: false } | PutTo::BattlefieldMayTransform => {
            zones::put_onto_battlefield_by(game, player, cards)
        }
        // Only a reveal-until has a card enter attacking, and it moves the card itself.
        PutTo::Battlefield { tapped: true } | PutTo::BattlefieldAttacking => {
            zones::put_onto_battlefield_tapped(game, player, cards)
        }
        PutTo::BattlefieldUnderYours { tapped } => {
            zones::put_onto_battlefield_under(game, player, cards, tapped)
        }
        PutTo::BattlefieldAttachedTo(_) => {
            unreachable!("a reveal-until moves the card it attaches itself")
        }
        PutTo::BattlefieldLandsTapped => {
            let lands = lands_among(game, cards);
            let others = cards & !lands;
            if !others.is_empty() {
                zones::put_onto_battlefield_by(game, player, others)?;
            }
            if lands.is_empty() {
                return Ok(());
            }
            zones::put_onto_battlefield_tapped(game, player, lands)
        }
        // A land creature card that entered has moved, and is a new object (see CR 400.7). One that
        // an effect kept off the battlefield is still a creature card to put into the hand.
        PutTo::LandsTappedElseHand => {
            let lands = lands_among(game, cards);
            let only_lands = lands
                .filter(|slot| !(game.state.types(game.table, slot)).contains(Types::CREATURE));
            put_to(game, player, lands, PutTo::Battlefield { tapped: true })?;
            let left = cards & !only_lands & game.state.in_zone(Zone::Library);
            put_to(game, player, left, PutTo::Hand { reveal: false })
        }
        PutTo::BattlefieldWithCounter(kind) => {
            zones::put_onto_battlefield_counted(game, player, cards, kind, 1, false)
        }
        PutTo::BattlefieldFaceDown(way) => {
            manifest::manifest_each(game, cards, player, way)?;
            Ok(())
        }
        PutTo::Graveyard => {
            zones::move_all_by(game, player, cards, Zone::Graveyard, Reason::Effect)
        }
        PutTo::Exile => zones::move_all_by(game, player, cards, Zone::Exile, Reason::Effect),
        // Only a reveal-until offers the cast, and it moves the cards itself.
        PutTo::CastFreeOrBottom => Ok(()),
        PutTo::LibraryBottom => {
            for &slot in game.state.in_game_order(game.table, cards)?.iter() {
                put_into(game, player, game.state.object_ref(slot), Place::Bottom)?;
            }
            Ok(())
        }
        PutTo::RevealOnTop => {
            reveal_each(game, player, cards)?;
            for &slot in game.state.in_game_order(game.table, cards)?.iter() {
                put_into(game, player, game.state.object_ref(slot), Place::Top)?;
            }
            Ok(())
        }
        // Only a look offers the battlefield first ([`battlefield_or_hand`]), and only a
        // reveal-until sorts the card it found, which it moves itself.
        PutTo::BattlefieldIfElseHand(_)
        | PutTo::BattlefieldOrHand { .. }
        | PutTo::BattlefieldOrHandIf { .. }
        | PutTo::MayEnterMatchingElseHand(_) => {
            zones::move_all_by(game, player, cards, Zone::Hand, Reason::Effect)
        }
    }
}

/// The land cards among `cards`.
fn lands_among<L: Layout>(game: &Game<'_, L>, cards: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
    cards.filter(|slot| (game.state.types(game.table, slot)).contains(Types::LAND))
}

/// Places the cards `take` chose where they wait in the library until the rest have left it
/// ([`PutTo::LandsTappedElseHand`]).
pub(super) fn after_rest<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    taken: Bitboard<L::Slot>,
    take: Taken,
) -> Result<(), Full> {
    if let Taken::Choose(&Choose {
        to: to @ PutTo::LandsTappedElseHand,
        ..
    }) = take
    {
        put_to(game, player, taken, to)?;
    }
    Ok(())
}

/// Prompt for arranging the remaining bottom cards of a dig: `Place::Top` is the first
/// destination when cards were kept or revealed back on top.
pub(crate) const fn bottom_arrange(take: Taken, top_count: u8, arrange: Prompt) -> Prompt {
    if top_count > 0
        || matches!(
            take,
            Taken::Choose(Choose {
                to: PutTo::RevealOnTop,
                ..
            })
        )
    {
        Prompt::new(Purpose::Arrange).places(prompt::Place::Top, prompt::Place::Bottom)
    } else {
        arrange
    }
}

/// Where a prompt says cards put by [`PutTo`] go.
pub(crate) const fn place_of(to: PutTo) -> prompt::Place {
    match to {
        PutTo::Hand { .. }
        | PutTo::BattlefieldOrHand { .. }
        | PutTo::BattlefieldOrHandIf { .. }
        | PutTo::MayEnterMatchingElseHand(_)
        | PutTo::LandsTappedElseHand
        | PutTo::BattlefieldIfElseHand(_) => prompt::Place::Hand,
        PutTo::Battlefield { .. }
        | PutTo::BattlefieldMayTransform
        | PutTo::BattlefieldLandsTapped
        | PutTo::BattlefieldUnderYours { .. }
        | PutTo::BattlefieldAttachedTo(_)
        | PutTo::BattlefieldAttacking
        | PutTo::BattlefieldWithCounter(_)
        | PutTo::BattlefieldFaceDown(_) => prompt::Place::Battlefield,
        PutTo::Graveyard => prompt::Place::Graveyard,
        PutTo::Exile => prompt::Place::Exile,
        PutTo::CastFreeOrBottom | PutTo::LibraryBottom => prompt::Place::Bottom,
        PutTo::RevealOnTop => prompt::Place::Top,
    }
}

/// [`vellum_card::Taken::Choose`]: `player` chooses up to `choose.count` of the cards
/// `looked` at that its filter accepts, and they go where it names together. Returns them.
///
/// - Without `up_to`, with no more such cards than the count, they all go unasked (see
///   [CR 609.3]): "If an effect attempts to do something impossible, it does only as much as
///   possible." Otherwise one pick for each; when `top_count == 0`, at the first part of an
///   arrangement whose count is the cards looked at, otherwise as a [`Purpose::Look`] pick.
///   Cards to manifest or cloak are always a [`Purpose::Look`] pick. One that can't enter the
///   battlefield stays in the library (see [CR 701.58f]), so it is none of the cards returned.
/// - With `up_to` and a count of one: whether to take a card and then which
///   ([`choices::may_pick`]).
/// - With `up_to` and a larger count: picks that may end at any time ([`choices::pick_up_to`]).
/// - [`PutTo::BattlefieldOrHand`] and [`PutTo::BattlefieldOrHandIf`]: the card is picked as
///   above, revealed if it was picked with `up_to`, and then offered for the battlefield
///   ([`battlefield_or_hand`]). `may_enter` is whether its condition held.
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
/// [CR 701.58f]: https://yawgatog.com/resources/magic-rules/#R70158f
#[allow(
    clippy::too_many_arguments,
    reason = "one question for each way to choose among the cards looked at"
)]
pub(super) fn choose_from_look<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    top_count: u8,
    rest_place: prompt::Place,
    choose: Choose,
    may_enter: bool,
) -> Result<Bitboard<L::Slot>, Stop> {
    let count = u16::try_from(run.state().unstacked(looked).count()).unwrap_or(u16::MAX);
    if choose.is_may_reveal_into_hand() {
        return may_take_from_look(run, player, looked, count, choose.filter, true);
    }
    let to = place_of(choose.to);
    // As [`may_take_from_look`] reads it (see CR 607.2d).
    let eligible = if choose.filter == Filter::Any {
        looked
    } else {
        run.scene().passing(looked, choose.filter)
    };
    let (game, resolution) = run.resolving();
    let most = u16::from(choose.count);
    let taken = if !choose.up_to
        && u16::try_from(game.state.unstacked(eligible).count()).unwrap_or(u16::MAX) <= most
    {
        game.state.record_automatic_look(game.sink, player, looked);
        eligible
    } else if !choose.up_to {
        let pick = if choose.to.face_down().is_some() {
            Prompt::new(Purpose::Look).places(to, rest_place)
        } else if top_count == 0 {
            Prompt::new(Purpose::Arrange)
                .places(to, rest_place)
                .part(Part::First)
        } else {
            Prompt::new(Purpose::Look).places(to, prompt::Place::None)
        };
        let pick = pick.count(count);
        let mut pick_all = |resolution: &mut Resolution<'_, L>| {
            let mut taken = Bitboard::EMPTY;
            for left in (1..=most).rev() {
                let candidates = eligible & !taken;
                let slot = choices::pick(game, resolution, player, candidates, pick.most(left))?;
                taken.insert(slot);
            }
            Ok::<_, Stop>(taken)
        };
        // Any card needs no description: the pick names none, as it always has.
        if choose.filter == Filter::Any {
            pick_all(resolution)?
        } else {
            resolution.described_by(choose.filter, pick_all)?
        }
    } else {
        let look = Prompt::new(Purpose::Look)
            .count(count)
            .most(most)
            .places(to, prompt::Place::None);
        resolution.described_by(choose.filter, |resolution| {
            if let Some(quality) = choose.different {
                pick_different(game, resolution, player, eligible, most, quality, look)
            } else if choose.count == 1 {
                let slot = choices::may_pick(game, resolution, player, eligible, look)?;
                Ok(slot.map_or(Bitboard::EMPTY, Bitboard::single))
            } else {
                let n = u32::from(choose.count);
                choices::pick_up_to(game, resolution, player, eligible, 0, n, look)
            }
        })?
    };
    let placed = place_chosen_from_look(
        game, resolution, player, taken, rest_place, choose, may_enter,
    )?;
    if choose.to == PutTo::BattlefieldMayTransform {
        crate::actions::transform::may_turn(run, player, placed)?;
    }
    Ok(placed)
}

/// Puts the cards chosen in [`choose_from_look`] into their destination and returns the ones
/// that moved there (for face-down and battlefield destinations, only those that moved).
fn place_chosen_from_look<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    taken: Bitboard<L::Slot>,
    rest_place: prompt::Place,
    choose: Choose,
    may_enter: bool,
) -> Result<Bitboard<L::Slot>, Stop> {
    if let PutTo::BattlefieldOrHand { tapped, only, .. } = choose.to {
        if choose.up_to {
            reveal_each(game, player, taken)?;
        }
        let may = may_enter.then_some(if only == Types::NONE {
            Filter::Any
        } else {
            Filter::Types(only)
        });
        battlefield_or_hand(game, resolution, player, taken, tapped, may)?;
    } else if let PutTo::BattlefieldOrHandIf {
        mana_value_at_most,
        haste,
    } = choose.to
    {
        if choose.up_to {
            reveal_each(game, player, taken)?;
        }
        let may = may_enter.then_some(vellum_card::prelude::mana_value_at_most(mana_value_at_most));
        battlefield_or_hand(game, resolution, player, taken, false, may)?;
        if haste {
            grant_on_battlefield(game, taken, Keywords::HASTE)?;
        }
    } else if let PutTo::MayEnterMatchingElseHand(filter) = choose.to {
        let may = may_enter.then_some(*filter);
        battlefield_or_hand(game, resolution, player, taken, false, may)?;
    } else if choose.to == PutTo::LandsTappedElseHand {
        // They move once the rest have left the library ([`after_rest`]).
        reveal_each(game, player, taken)?;
    } else if matches!(choose.to, PutTo::RevealOnTop) {
        reveal_each(game, player, taken)?;
        order_selected_on_top(game, resolution, player, taken, rest_place)?;
    } else if matches!(choose.to, PutTo::BattlefieldAttacking) {
        reveal::put_attacking(game, resolution, player, taken)?;
        return Ok(taken & game.state.in_zone(Zone::Battlefield));
    } else {
        put_to(game, player, taken, choose.to)?;
        if choose.to.face_down().is_some() {
            return Ok(taken & !game.state.in_zone(Zone::Library));
        }
        if matches!(
            choose.to,
            PutTo::Battlefield { .. }
                | PutTo::BattlefieldMayTransform
                | PutTo::BattlefieldLandsTapped
                | PutTo::BattlefieldUnderYours { .. }
                | PutTo::BattlefieldAttachedTo(_)
                | PutTo::BattlefieldWithCounter(_)
        ) {
            return Ok(taken & game.state.in_zone(Zone::Battlefield));
        }
    }
    Ok(taken)
}

/// What [`choose_total`] may take: up to `count` cards `filter` accepts whose `stat`s add up
/// to no more than `total`. A budget read in the game, not printed, is told to the prompt.
#[derive(Clone, Copy)]
pub(super) struct Within {
    filter: Filter,
    to: PutTo,
    stat: Stat,
    total: i64,
    count: u8,
    prompted: bool,
}

impl Within {
    pub(super) fn total(choose: ChooseTotal) -> Within {
        Within {
            filter: choose.filter,
            to: choose.to,
            stat: choose.stat,
            total: i64::from(choose.total),
            count: u8::MAX,
            prompted: false,
        }
    }

    pub(super) fn budget(choice: Choose, total: i64) -> Within {
        Within {
            filter: choice.filter,
            to: choice.to,
            stat: Stat::ManaValue,
            total,
            count: choice.count,
            prompted: true,
        }
    }
}

/// [`vellum_card::Taken::ChooseTotal`] and [`vellum_card::Taken::ChooseRevealedTotal`]:
/// `player` takes cards `looked` at [`Within`] the limits, one pick at a
/// time, each offering the cards that still fit (see [CR 608.2d]): "the player announces these
/// while applying the effect." They go where it names together. Returns them.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn choose_total<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    choose: Within,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut left = run.scene().passing(looked, choose.filter);
    let (game, resolution) = run.resolving();
    let count = u16::try_from(game.state.unstacked(looked).count()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::Look)
        .count(count)
        .most(
            u16::try_from(game.state.unstacked(left).count())
                .unwrap_or(u16::MAX)
                .min(u16::from(choose.count)),
        )
        .places(place_of(choose.to), prompt::Place::None);
    let prompt = if choose.prompted {
        prompt.cost(ManaCost::generic(
            u8::try_from(choose.total.max(0)).unwrap_or(u8::MAX),
        ))
    } else {
        prompt
    };
    let taken = resolution.described_by(choose.filter, |resolution| {
        let mut taken = Bitboard::EMPTY;
        let mut spent = 0_i64;
        while game.state.unstacked(taken).count() < u32::from(choose.count) {
            left = left.filter(|slot| {
                let number = game.state.filter_stat(game.table, slot, choose.stat);
                spent.saturating_add(number) <= choose.total
            });
            if left.is_empty() {
                break;
            }
            let Some(slot) = choices::pick_or_end(game, resolution, player, left, prompt)? else {
                break;
            };
            spent = spent.saturating_add(game.state.filter_stat(game.table, slot, choose.stat));
            left.remove(slot);
            taken.insert(slot);
        }
        Ok::<_, Stop>(taken)
    })?;
    put_to(game, player, taken, choose.to)?;
    // A card that couldn't enter, such as an Aura with nothing to enchant, stays in the library
    // (see CR 303.4g) and goes with the rest.
    Ok(taken & !game.state.in_zone(Zone::Library))
}

/// [`vellum_card::Taken::ChooseThen`]: `player` chooses among the cards `looked` at as `first`
/// says, those go where it names, and then they choose among the cards left as `then` says (see
/// [CR 608.2c]): "The controller of the spell or ability follows its instructions in the order
/// written." With no card left that the second pick's filter accepts, it is not asked. Returns
/// the cards of both picks. Choco, Seeker of Paradise puts one card into the hand, and then land
/// cards onto the battlefield.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
#[cold]
#[inline(never)]
pub(super) fn choose_twice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    rest_place: prompt::Place,
    (first, then): (Choose, Choose),
) -> Result<Bitboard<L::Slot>, Stop> {
    let taken = choose_from_look(run, player, looked, 0, rest_place, first, true)?;
    let left = looked & !taken & run.resolving().0.state.in_zone(Zone::Library);
    let more = choose_from_look(run, player, left, 0, rest_place, then, true)?;
    Ok(taken | more)
}

/// [`vellum_card::Taken::OneOfEach`]: for each of `kinds`, `player` may choose one of the cards
/// `looked` at that it accepts and that is not chosen yet, and then they all go to `to` in one
/// event. A kind that no card is left for is not asked about. Returns the cards chosen.
#[cold]
#[inline(never)]
pub(super) fn choose_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    kinds: Filter,
    to: PutTo,
) -> Result<Bitboard<L::Slot>, Stop> {
    let one = [kinds];
    let kinds = if let Filter::AnyOf(kinds) = kinds {
        kinds
    } else {
        &one
    };
    let look = Prompt::new(Purpose::Look)
        .count(u16::try_from(run.state().unstacked(looked).count()).unwrap_or(u16::MAX))
        .most(1)
        .places(place_of(to), prompt::Place::None);
    let mut taken = Bitboard::EMPTY;
    for &kind in kinds {
        // As [`may_take_from_look`] reads it (see CR 607.2d).
        let eligible = run.scene().passing(looked & !taken, kind);
        let (game, resolution) = run.resolving();
        let slot = resolution.described_by(kind, |resolution| {
            choices::may_pick(game, resolution, player, eligible, look)
        })?;
        if let Some(slot) = slot {
            taken.insert(slot);
        }
    }
    // One choice of place for all of them.
    if let PutTo::BattlefieldOrHand { tapped, .. } = to {
        if !taken.is_empty() {
            let (game, resolution) = run.resolving();
            let may = Some(Filter::Any);
            battlefield_or_hand(game, resolution, player, taken, tapped, may)?;
        }
    } else {
        put_to(run.game(), player, taken, to)?;
    }
    Ok(taken)
}

/// [`vellum_card::Taken::OneOfEachColorPair`]: every card `looked` at is revealed
/// (see [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a): "To reveal a card, show
/// that card to all players for a brief time."), then for each color pair `player` chooses one
/// card of exactly those colors, and the chosen cards go to hand in one event. The choice is not
/// optional, so a pair with one card takes it without asking, and a pair with none takes nothing
/// (see CR 609.3). No card is of two pairs, so the choices don't limit one another.
#[cold]
#[inline(never)]
pub(super) fn choose_color_pairs<L: Layout>(
    run: &mut Run<'_, '_, L>,
    owner: Seat,
    player: Seat,
    looked: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Stop> {
    super::revealed::reveal_dig(run.resolving().0, owner, looked)?;
    let to = PutTo::Hand { reveal: false };
    let look = Prompt::new(Purpose::Look)
        .count(u16::try_from(run.state().unstacked(looked).count()).unwrap_or(u16::MAX))
        .most(1)
        .places(place_of(to), prompt::Place::None);
    let mut taken = Bitboard::EMPTY;
    let Filter::AnyOf(pairs) = Filter::COLOR_PAIRS else {
        unreachable!("the pairs are alternatives")
    };
    for &pair in pairs {
        let eligible = run.scene().passing(looked, pair);
        if eligible.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let slot = resolution.described_by(pair, |resolution| {
            choices::pick(game, resolution, player, eligible, look)
        })?;
        taken.insert(slot);
    }
    put_to(run.game(), player, taken, to)?;
    Ok(taken)
}

/// [`vellum_card::Taken::ChooseElse`]: `player` chooses among the cards `looked` at as `first`
/// says, and only if that took none, as `otherwise` says
/// (see [CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of
/// the spell or ability follows its instructions in the order written."
#[cold]
#[inline(never)]
pub(super) fn choose_else<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    rest_place: prompt::Place,
    (first, otherwise): (Choose, Choose),
    may_enter: bool,
) -> Result<Bitboard<L::Slot>, Stop> {
    let taken = choose_from_look(run, player, looked, 0, rest_place, first, may_enter)?;
    if !taken.is_empty() {
        return Ok(taken);
    }
    choose_from_look(run, player, looked, 0, rest_place, otherwise, may_enter)
}

/// [`PutTo::BattlefieldOrHand`]: `player` may put the card onto the battlefield, if `may`
/// accepts it. A card they don't, and one that can't enter, goes to its owner's hand (see
/// CR 609.3): "If an effect attempts to do something impossible, it does only as much as
/// possible." A search asks alike ([`vellum_card::Found::MayEnterElseHand`]). `may` is none where the condition did not hold, and then nothing is asked.
#[cold]
#[inline(never)]
pub(crate) fn battlefield_or_hand<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    card: Bitboard<L::Slot>,
    tapped: bool,
    may: Option<Filter>,
) -> Result<(), Stop> {
    if let Some(may) = may {
        let words = resolution.words(game);
        if !may
            .select(game.state, game.table, card, player, &words)
            .is_empty()
        {
            let offer =
                Prompt::new(Purpose::May).places(prompt::Place::Battlefield, prompt::Place::Hand);
            if choices::yes_no(game, resolution, player, offer, card)? {
                put_to(game, player, card, PutTo::Battlefield { tapped })?;
            }
        }
    }
    let left = card & game.state.in_zone(Zone::Library);
    put_to(game, player, left, PutTo::Hand { reveal: false })?;
    Ok(())
}

fn reveal_each<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for &slot in game.state.in_game_order(game.table, cards)?.iter() {
        reveal::reveal(game, player, slot);
    }
    Ok(())
}

/// Orders the revealed cards selected by [`PutTo::RevealOnTop`] from the top down as
/// [`Part::First`]. When two or more cards are reordered privately, opponents keep the
/// revealed event but forget which card occupies which slot (see CR 401.4).
fn order_selected_on_top<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    mut cards: Bitboard<L::Slot>,
    rest_place: prompt::Place,
) -> Result<(), Stop> {
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    let top = Prompt::new(Purpose::Arrange)
        .places(prompt::Place::Top, rest_place)
        .part(Part::First);
    while !cards.is_empty() {
        let count = u16::try_from(game.state.unstacked(cards).count()).unwrap_or(u16::MAX);
        let slot = choices::pick(game, resolution, player, cards, top.count(count))?;
        cards.remove(slot);
        order.push(slot)?;
    }
    let hide_order = order.len() > 1;
    for &slot in order.iter().rev() {
        put_into(game, player, game.state.object_ref(slot), Place::Top)?;
        if hide_order {
            for other in game.state.players().in_seat_order() {
                if other != player {
                    game.state.forget(other, slot);
                }
            }
        }
    }
    Ok(())
}

/// Gives those of `cards` that are now on the battlefield `gains` until end of turn, the "it
/// gains haste until end of turn" of [`PutTo::BattlefieldOrHandIf`]. A card that went to the
/// hand instead gets nothing.
#[cold]
#[inline(never)]
fn grant_on_battlefield<L: Layout>(
    game: &mut Game<'_, L>,
    cards: Bitboard<L::Slot>,
    gains: Keywords,
) -> Result<(), Full> {
    let entered = cards & game.state.in_zone(Zone::Battlefield);
    if entered.is_empty() {
        return Ok(());
    }
    for &slot in game.state.in_game_order(game.table, entered)?.iter() {
        let (card, _) = game.state.definition(slot).record(game.table);
        let one = game.state.permanents_in(Bitboard::single(slot));
        game.state.start_effect_on_set(
            card,
            one,
            &[LayerChange::AddKeywords(gains)],
            Duration::EndOfTurn,
        )?;
    }
    Ok(())
}

/// Puts the cards `left` of a look or a reveal where `rest` names (CR 401.4):
///
/// - [`LibraryRest::Bottom`] with [`LibraryOrder::Any`]: one pick for each card at the second
///   part of `bottom`, whose count is the cards still to place, each going under the ones
///   before ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "the owner of
///   those cards may arrange them in any order."
/// - [`LibraryRest::Bottom`] with [`LibraryOrder::Random`]: nothing is asked
///   ([`put_on_bottom_in_random_order`]).
/// - [`LibraryRest::Top`]: one pick for each card at the second part of `top`, from the top
///   down.
/// - [`LibraryRest::Graveyard`]: the cards go there together, without a pick.
/// - [`LibraryRest::Exile`]: the cards are exiled together, face up, without a pick.
/// - [`LibraryRest::Hand`]: the cards go there together, without a pick, and are not revealed.
/// - [`LibraryRest::Shuffled`]: they stay, and `player` shuffles their library once.
pub(crate) fn put_rest<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    mut left: Bitboard<L::Slot>,
    rest: LibraryRest,
    (bottom, top): (Prompt, Prompt),
) -> Result<(), Stop> {
    match rest {
        LibraryRest::Bottom(LibraryOrder::Any) => {
            // Every other player forgets the cards' order before the arranger reorders them
            // unseen (CR 401.4).
            if crate::engine::collapse(game.state, left)
                .one_per_stack()
                .count()
                >= 2
            {
                game.state.hide_library_order(player, left);
            }
            while !left.is_empty() {
                let count = u16::try_from(game.state.unstacked(left).count()).unwrap_or(u16::MAX);
                let bottom = bottom.count(count).part(Part::Second);
                let slot = choices::pick(game, resolution, player, left, bottom)?;
                put_into(game, player, game.state.object_ref(slot), Place::Bottom)?;
                left.remove(slot);
            }
        }
        LibraryRest::Bottom(LibraryOrder::Random) => {
            if !left.is_empty() {
                put_on_bottom_in_random_order(game, player, left)?;
            }
        }
        LibraryRest::Top => order_on_top(game, resolution, player, &mut left, top, None)?,
        LibraryRest::Graveyard => revealed::rest_to_graveyard(game, player, left)?,
        LibraryRest::Exile => revealed::rest_to_exile(game, player, left)?,
        LibraryRest::Hand => revealed::rest_to_hand(game, player, left)?,
        LibraryRest::Shuffled => crate::actions::shuffle::shuffle(game, player)?,
        LibraryRest::TopOrBottom => top_or_bottom(game, resolution, player, left)?,
    }
    Ok(())
}

/// [`LibraryRest::TopOrBottom`]: `player` chooses for each card of `left` whether it goes back on
/// top of their library or to its bottom, a yes for the top
/// (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an effect of a
/// spell or ability offers any choices other than choices already made as part of casting the
/// spell, activating the ability, or otherwise putting the spell or ability on the stack, the
/// player announces these while applying the effect."
#[cold]
#[inline(never)]
fn top_or_bottom<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    left: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    let ask = Prompt::new(Purpose::TopOrBottom).places(prompt::Place::Top, prompt::Place::Bottom);
    for &slot in game.state.in_game_order(game.table, left)?.iter() {
        let top = choices::yes_no(game, resolution, player, ask, Bitboard::single(slot))?;
        let place = if top { Place::Top } else { Place::Bottom };
        put_into(game, player, game.state.object_ref(slot), place)?;
        game.sink.note(Event::TopOrBottom {
            player,
            from_top: top.then_some(1),
        });
    }
    Ok(())
}

/// Picks up to `most` of `eligible`, one at a time, no two with the same `quality`: "any number
/// of creature and/or Vehicle cards with different powers". A card that has the value of one
/// already picked is no longer offered
/// (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "The player can't
/// choose an option that's illegal or impossible".
#[cold]
#[inline(never)]
fn pick_different<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    eligible: Bitboard<L::Slot>,
    most: u16,
    quality: Quality,
    prompt: Prompt,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut taken = Bitboard::EMPTY;
    let mut left = eligible;
    while !left.is_empty() && game.state.unstacked(taken).count() < u32::from(most) {
        let Some(slot) = choices::pick_or_end(game, resolution, player, left, prompt)? else {
            break;
        };
        taken.insert(slot);
        left.remove(slot);
        let (state, table) = (&*game.state, game.table);
        left = left.filter(|other| differ(state, table, quality, slot, other));
    }
    Ok(taken)
}

/// Puts up to `most` of the cards of `left` on top of `player`'s library, as many as they
/// choose: each pick, from the top down, opens with whether to put another there
/// ([`choices::may_pick`]), and the first "no" ends the picks. The chosen cards then go on
/// top in that order
/// (see [CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "the owner of those
/// cards may arrange them in any order."
#[cold]
#[inline(never)]
pub(super) fn up_to_on_top<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    left: &mut Bitboard<L::Slot>,
    most: u8,
    rest_place: prompt::Place,
) -> Result<(), Stop> {
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    for rem in (1..=u16::from(most)).rev() {
        let count = u16::try_from(game.state.unstacked(*left).count()).unwrap_or(u16::MAX);
        let look = Prompt::new(Purpose::Look)
            .count(count)
            .most(rem)
            .places(prompt::Place::Top, rest_place);
        let Some(slot) = choices::may_pick(game, resolution, player, *left, look)? else {
            break;
        };
        left.remove(slot);
        order.push(slot)?;
    }
    for &slot in order.iter().rev() {
        put_into(game, player, game.state.object_ref(slot), Place::Top)?;
    }
    Ok(())
}

/// The place beneath the top `count` cards of a library, `count` read now
/// (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the answer is determined
/// only once, when the effect is applied". A library with fewer cards takes the card on its
/// bottom (see CR 401.7), so a count past what a place can hold is the largest one.
#[cold]
#[inline(never)]
pub(super) fn under_top<L: Layout>(run: &mut Run<'_, '_, L>, count: Amount) -> Result<Place, Stop> {
    let (game, _) = run.resolving();
    layers::refresh(game.state, game.table, game.sink)?;
    let count = run.scene().count_amount(count)?;
    Ok(Place::UnderTop(u8::try_from(count).unwrap_or(u8::MAX)))
}
