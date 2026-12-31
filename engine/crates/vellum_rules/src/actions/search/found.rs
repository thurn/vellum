//! What a search asks for and does with what it finds, by where it goes
//! ([CR 701.23](https://yawgatog.com/resources/magic-rules/#R70123)).
//!
//! Implements: none. Applies the parent module's rules to some of its destinations.

use vellum_card::{Amount, CounterKind, Found, Players, Quality};
use vellum_kernel::Attachment;

use crate::actions::reveal;
use crate::bitboard::Bitboard;
use crate::card::{Purpose, Stop};
use crate::casting::targets::different::differ;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::{Layout, Queue};
use crate::objects::linked;
use crate::replacement::event::Reason;
use crate::resolution::Resolution;
use crate::state::Zone;
use crate::zones;

/// [`Found::TappedSharingLandType`]: adds cards of `found` to `first` until `n` are chosen or
/// the searcher stops, each sharing at least one land subtype with every card already chosen
/// (see CR 205.3i).
#[cold]
#[inline(never)]
pub(super) fn with_shared_land_type<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    found: Bitboard<L::Slot>,
    first: Bitboard<L::Slot>,
    n: u32,
    prompt: vellum_card::Prompt,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut chosen = first;
    while game.state.unstacked(chosen).count() < n {
        let left = (found & !chosen).filter(|candidate| {
            chosen.all(|old| shares_land_type(game.state, game.table, candidate, old))
        });
        if left.is_empty() {
            break;
        }
        let remaining = u16::try_from(n - game.state.unstacked(chosen).count()).unwrap_or(u16::MAX);
        let Some(next) =
            super::choices::pick_or_end(game, resolution, player, left, prompt.most(remaining))?
        else {
            break;
        };
        chosen.insert(next);
    }
    Ok(chosen)
}

fn shares_land_type<L: Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    a: L::Slot,
    b: L::Slot,
) -> bool {
    let a_land = s
        .subtypes_now(t, a)
        .of_types(t.subtypes(), vellum_card::Types::LAND);
    let b_land = s
        .subtypes_now(t, b)
        .of_types(t.subtypes(), vellum_card::Types::LAND);
    a_land.intersects(b_land)
}

/// What a library search that puts what it finds where `found` says is asked for.
pub(super) const fn purpose(found: Found) -> Purpose {
    match found {
        Found::RevealOneOfEachToHand | Found::OneOfEach(_) => Purpose::SearchPair,
        Found::DifferentNamesOpponentSplit { .. }
        | Found::DifferentNamesOpponentSplitRestToHand { .. }
        | Found::DifferentNamesTargetSplitRestToHand { .. }
        | Found::DifferentNamesOpponentShuffle { .. }
        | Found::DifferentNamesExileOpponentShuffles { .. }
        | Found::DifferentNamesOpponentSplitToHand
        | Found::DifferentNamesOntoBattlefieldTapped
        | Found::DifferentNamesOntoBattlefield
        | Found::DifferentNamesRevealToHand
        | Found::DifferentNamesExileWithThis => Purpose::SearchDifferentNames,
        Found::DifferentQualityOpponentShuffles { .. } => Purpose::SearchDifferentPowers,
        Found::OntoBattlefieldTappedWithoutShuffle
        | Found::OntoBattlefieldWithoutShuffle
        | Found::KeepWithoutShuffle
        | Found::ToHand
        | Found::ItToHand
        | Found::RevealToHand
        | Found::RevealToHandOrGraveyard
        | Found::OntoBattlefield
        | Found::OntoBattlefieldUpToTotal { .. }
        | Found::OntoBattlefieldAttachedToThis
        | Found::OntoBattlefieldAttachedToTarget
        | Found::OntoBattlefieldAttachedToPlayer(_)
        | Found::ThatCardOntoBattlefield
        | Found::TappedSharingLandType
        | Found::OntoBattlefieldTapped
        | Found::OntoBattlefieldTappedOneUnderYou
        | Found::IntoGraveyard
        | Found::OnTopAfterShuffle
        | Found::RevealOnTopAfterShuffle
        | Found::Exile
        | Found::ExileAll
        | Found::ExileWithThis
        | Found::Split { .. }
        | Found::SplitMany { .. }
        | Found::Sorted { .. }
        | Found::ByType(_)
        | Found::MayEnterElseHand(_)
        | Found::MayEnterTappedIfElseHand(_)
        | Found::MayEnterInsteadOfHandIf(_)
        | Found::EntersInsteadOfHandIf { .. }
        | Found::RandomDistinctToHand { .. }
        | Found::ExileCounting { .. }
        | Found::ExileFaceDown
        | Found::TappedWithCounters { .. }
        | Found::OntoBattlefieldWithCounted { .. }
        | Found::OntoBattlefieldWithCounters { .. } => Purpose::Search,
    }
}

/// [`Found::OntoBattlefieldWithCounted`]: `player` puts `cards` onto the battlefield under their
/// control with `count` counters of `kind`, counted before any of them moves.
pub(super) fn enter_with_counted<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    kind: CounterKind,
    count: Amount,
) -> Result<(), Full> {
    let count = run.scene().amount(count)?;
    zones::put_onto_battlefield_under_with(run.game(), player, cards, (kind, count))
}

/// [`Found::OntoBattlefieldAttachedToPlayer`]: the Aura cards found enter attached to the
/// player `to` names (see CR 303.4f), and stay in the library where it names nobody (see
/// CR 303.4i).
#[cold]
#[inline(never)]
pub(super) fn attach_to_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    to: Players,
) -> Result<(), Stop> {
    let host = run.scene().players(to).in_seat_order().next();
    if let Some(host) = host {
        let host = Attachment::Player(host);
        zones::put_onto_battlefield_attached(run.game(), player, cards, host)?;
    }
    Ok(())
}

/// [`Found::OntoBattlefieldAttachedToTarget`]: each card found enters attached to the permanent
/// the ability's first target names. With none, the cards stay where they are.
#[cold]
#[inline(never)]
pub(super) fn attach_to_target<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    let host = crate::zones::tokens::stack::sole_permanent(
        run,
        vellum_card::Objects::Target(vellum_card::SpecIx::new(0)),
    );
    if let Some(host) = host {
        let host = Attachment::Object(host);
        zones::put_onto_battlefield_attached(run.game(), player, cards, host)?;
    }
    Ok(())
}

/// [`Found::ExileWithThis`]: the cards found are exiled face up, and those that reached exile
/// are linked to the ability's source, so that its other ability names them (see [CR 607.2a]):
/// "The second ability refers only to cards in the exile zone that were put there as a result
/// of an instruction to exile them in the first ability." A source that has left its zone by
/// now links nothing (see CR 400.7).
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
#[cold]
#[inline(never)]
pub(super) fn exile_with_source<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    zones::move_all_by(game, player, cards, Zone::Exile, Reason::Effect)?;
    link_exiled(game, resolution, cards)
}

/// [`Found::ExileFaceDown`]: the cards found are exiled face down, seen by the searcher alone
/// (see CR 406.3), and linked to the ability's source as [`exile_with_source`] links them, so
/// that "the exiled card" of its other abilities is this one.
#[cold]
#[inline(never)]
pub(super) fn exile_face_down_with_source<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    zones::exile_face_down_by(game, player, cards, Reason::Effect)?;
    game.state
        .allow_exile_look(cards, vellum_kernel::PlayerSet::only(player))?;
    link_exiled(game, resolution, cards)
}

/// Links those of `cards` that reached exile to the source of the resolving ability.
fn link_exiled<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    cards: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    if let Some(source) = resolution.source() {
        let exiled = cards & game.state.in_zone(Zone::Exile);
        linked::link_by(game, exiled, source, resolution.text().0)?;
    }
    Ok(())
}

/// [`Found::RandomDistinctToHand`]: every card found is revealed (see CR 701.20a). With
/// `required` cards found, no two sharing a name (see CR 201.2b), one of them chosen at random
/// goes to the hand. The rest stay in the library, which the caller shuffles.
#[cold]
#[inline(never)]
pub(super) fn random_distinct_to_hand<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    required: u8,
) -> Result<(), Full> {
    let order = game.state.in_game_order(game.table, cards)?;
    for &slot in order.iter() {
        reveal::reveal(game, player, slot);
    }
    let distinct = order.iter().enumerate().all(|(i, &a)| {
        (order.iter().skip(i + 1)).all(|&b| differ(game.state, game.table, Quality::Name, a, b))
    });
    if required == 0 || game.state.unstacked(cards).count() != u32::from(required) || !distinct {
        return Ok(());
    }
    let chosen = crate::chance::pick_at_random(game.state, game.table, game.sink, cards)?;
    let card = game.state.object_ref(chosen);
    zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)
}
