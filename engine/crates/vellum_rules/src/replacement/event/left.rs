//! What the zone-change pipeline notes as a permanent leaves or enters the battlefield or a card
//! goes to a graveyard, for the cards that ask about it later in the turn.
//!
//! Implements: none. Revolt and void are ability words, and [`super`] runs the zone change itself.

use vellum_card::{CardDef, Span, Types, Words, ZoneMoves};
use vellum_kernel::memos::{Memo, Met};
use vellum_kernel::{Number as _, PlayerSet};

use super::{MoveReasons, PreparedMove, Reason};
use crate::filter::{Evaluate as _, matches_outside};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _, Table};
use crate::state::{Count, State, TurnFlag, Zone};
use crate::table::{Capabilities, Capability, GameTable};

/// The players who controlled a permanent that a batch of moves takes off the battlefield.
#[derive(Clone, Copy)]
pub(super) struct Left {
    /// Those who controlled any permanent.
    any: PlayerSet,
    /// Those who controlled one that was not a land.
    nonland: PlayerSet,
}

impl Left {
    pub(super) const NOBODY: Left = Left {
        any: PlayerSet::NOBODY,
        nonland: PlayerSet::NOBODY,
    };

    #[inline]
    pub(super) fn is_empty(self) -> bool {
        self.any.is_empty()
    }
}

/// Whether a card of the game asks which permanents left the battlefield this turn (revolt,
/// void): one AND.
#[inline]
pub(super) fn notes_left(t: &GameTable) -> bool {
    t.can_any(
        const { Capabilities::any_of([Capability::LeftBattlefield, Capability::NonlandLeft]) },
    )
}

/// Finds each player who controlled a permanent in `moves` that is leaving the battlefield
/// (see CR 603.6c: "Leaves-the-battlefield abilities trigger when a permanent moves from the
/// battlefield to another zone"), and each who controlled a nonland one. A permanent is a land
/// by its types as it last existed on the battlefield, so an animated land is one, and a token
/// or a face-down permanent is not. Phasing out moves nothing (see CR 702.26d), so it never
/// comes here. Read before any tally write marks `derived_dirty`.
#[cold]
#[inline(never)]
pub(super) fn left_battlefield<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) -> Left {
    let mut left = Left::NOBODY;
    for &(slot, from, dest, _, _) in moves {
        if from == Zone::Battlefield && dest != Zone::Battlefield {
            let controller = s.controller(slot);
            left.any.insert(controller);
            if !s.types(t, slot).intersects(Types::LAND) {
                left.nonland.insert(controller);
            }
        }
    }
    left
}

/// Flags each controller in `left` as having had a permanent, or a nonland one, leave the
/// battlefield this turn. Each flag is written only in a game with a card that reads it.
#[cold]
#[inline(never)]
pub(super) fn flag_left_battlefield<L: Layout>(s: &mut State<L>, t: &GameTable, left: Left) {
    for controller in left.any.in_seat_order() {
        s.flag_turn(t, TurnFlag::LeftBattlefield, controller);
    }
    for controller in left.nonland.in_seat_order() {
        s.flag_turn(t, TurnFlag::NonlandLeft, controller);
    }
}

/// Whether a card of the game reads the creatures that died or the times a player descended
/// this turn: two loads of the table.
#[inline]
fn counts_graveyard(t: &GameTable) -> bool {
    t.tally_place(Count::CreaturesDied, Span::ThisTurn)
        .is_some()
        || t.tally_place(Count::Descended, Span::ThisTurn).is_some()
}

/// Counts what the batch puts into graveyards, before the move ends what each object was: each
/// creature that dies for its controller, by last known information (see [CR 700.4]): "The
/// term dies means 'is put into a graveyard from the battlefield.'", tokens included, each of a stack once; and each
/// permanent card for its owner, from any zone (see [CR 700.11]): "'The number of times [a
/// player] descended this turn' means 'the number of permanent cards put into [that player's]
/// graveyard from anywhere this turn.'" A token or a copy of a spell is no card. A card has
/// its front face's characteristics in a graveyard, so that face says whether it is a
/// permanent card.
///
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
/// [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard has the characteristics of its front face"
)]
fn put_into_graveyards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) -> Result<[L::PerPlayer<L::Count>; 2], Full> {
    let counts_died = t
        .tally_place(Count::CreaturesDied, Span::ThisTurn)
        .is_some();
    let counts_descended = t.tally_place(Count::Descended, Span::ThisTurn).is_some();
    let mut died: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    let mut descended: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    for &(slot, from, dest, _, _) in moves {
        if dest != Zone::Graveyard {
            continue;
        }
        if counts_died && from == Zone::Battlefield && s.types(t, slot).intersects(Types::CREATURE)
        {
            let n = &mut died[s.controller(slot).index()];
            *n = n.checked_add(objects_in(s, slot)?).ok_or(Full::here())?;
        }
        if counts_descended {
            for (owner, card) in cards_of(s, t, slot) {
                if card.front().types.intersects(Types::PERMANENT) {
                    let n = &mut descended[owner.index()];
                    *n = n.checked_add(L::Count::ONE).ok_or(Full::here())?;
                }
            }
        }
    }
    Ok([died, descended])
}

/// Whether a card of the game reads the creatures that died, were exiled or left, the descents, the
/// permanents sacrificed, the objects put into graveyards, the cards put into exile or the kinds of creature that died this
/// turn: one load of the table.
#[inline]
pub(super) fn counts_departures(t: &GameTable) -> bool {
    t.tallies().notes_departures()
}

/// Notes the creatures of the batch that die, are exiled or leave for any zone, the permanents sacrificed and the
/// permanent cards put into graveyards, before any of them moves. Every type and controller
/// is read before the first count is written: a count that a static ability reads in the
/// layers makes their results stale.
#[cold]
#[inline(never)]
pub(super) fn note_departures<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    reasons: MoveReasons<'_, L::Slot>,
) -> Result<(), Full> {
    let exiled = (reads_this_turn(t, Count::CreaturesExiled))
        .then(|| creatures_leaving(s, t, moves, |dest| dest == Zone::Exile))
        .transpose()?;
    let gone = (reads_this_turn(t, Count::CreaturesLeft))
        .then(|| creatures_leaving(s, t, moves, |dest| dest != Zone::Battlefield))
        .transpose()?;
    let put_into_exile = (reads_this_turn(t, Count::CardsPutIntoExile))
        .then(|| put_into_exile(s, moves))
        .transpose()?;
    let sacrificed =
        (counts_sacrifices(t).then(|| sacrificed(s, t, moves, reasons))).transpose()?;
    let types_sacrificed = (reads_this_turn(t, Count::SacrificedTypes))
        .then(|| types_sacrificed(s, t, moves, reasons));
    let buried = (counts_graveyard(t).then(|| put_into_graveyards(s, t, moves))).transpose()?;
    let mut matching = (t.tallies().moves().iter())
        .map(|&(counted, place)| Ok((place, moves_of(s, t, moves, counted)?)))
        .collect::<Result<Vec<_>, Full>>()?;
    for &(filter, place) in t.tallies().sacrificed_matching() {
        matching.push((place, sacrificed_of(s, t, moves, reasons, filter)?));
    }
    for places in t.tallies().power_died() {
        let [above, below] = power_of(s, t, moves, places.filter)?;
        matching.extend([(places.above, above), (places.below, below)]);
    }
    for (place, counts) in matching {
        for player in s.players().in_seat_order() {
            let n = counts[player.index()];
            if !n.is_zero() {
                s.count_at(t, place, player, n)?;
            }
        }
    }
    if let Some(exiled) = exiled {
        write_counts(s, t, Count::CreaturesExiled, &exiled)?;
    }
    if let Some(gone) = gone {
        write_counts(s, t, Count::CreaturesLeft, &gone)?;
    }
    if let Some(put) = put_into_exile {
        write_counts(s, t, Count::CardsPutIntoExile, &put)?;
    }
    if let Some((sacrificed, kinds)) = sacrificed {
        write_counts(s, t, Count::PermanentsSacrificed, &sacrificed)?;
        for player in s.players().in_seat_order() {
            let kinds = kinds[player.index()];
            if !kinds.is_zero() {
                s.note_sacrificed_kinds(t, player, kinds)?;
            }
        }
    }
    if let Some(types) = types_sacrificed {
        for player in s.players().in_seat_order() {
            let types = types[player.index()];
            if types != Types::NONE {
                s.note_sacrificed_types(t, player, types)?;
            }
        }
    }
    if let Some([died, descended]) = buried {
        write_counts(s, t, Count::CreaturesDied, &died)?;
        write_counts(s, t, Count::Descended, &descended)?;
    }
    Ok(())
}

/// The cards that go to a graveyard with the object in `slot`, each with the player whose graveyard
/// it goes to: the card itself, and those under a merged or melded permanent (see [CR 731.3]):
/// "If a merged permanent leaves the battlefield, one permanent leaves the battlefield and each of
/// the individual components are put into the appropriate zone." A token or a copy of a spell is no
/// card. A permanent that is a copy is the card it really is again in the graveyard. In the shared
/// graveyard each counts for the player who put it there, as [`super::shared::putters`] says.
///
/// [CR 731.3]: https://yawgatog.com/resources/magic-rules/#R7313
fn cards_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> impl Iterator<Item = (Seat, &'static CardDef)> {
    std::iter::once(slot)
        .chain(s.pile(slot))
        .filter(|&card| !s.object(card).is_token() && !L::TOKEN_POOL.contains(card))
        .filter_map(move |card| {
            let player = if s.shares_zones() {
                s.controller_or_owner(slot)
            } else {
                s.object(card).owner()
            };
            Some((player?, t.def(s.card_really_is(card))))
        })
}

/// How many objects of the batch make a move that `counted` names, for each player
/// ([`vellum_card::Tally::ZoneMoves`]). `dest` is where replacement effects send an object, so one
/// exiled instead counts for nobody.
///
/// What is said of permanents ("artifacts that were put into graveyards from the battlefield") is
/// read of each as it last existed there, tokens included, and a merged permanent is one. What is
/// said of cards from anywhere is read of each card in the graveyard ([`cards_of`]), which has its
/// printed characteristics (see [CR 712.6a]): "While a double-faced card is outside the game or in
/// a zone other than the battlefield or stack, it has only the characteristics of its front face."
/// So a creature card that was no creature on the battlefield is a creature card, and a land that
/// an effect made a creature is not. A card that left a graveyard is read the same way, before it
/// moves, for the player whose graveyard it left ([`ZoneMoves::left_graveyard`]), and for every
/// player where they share one. A copy of a spell ceases to exist, so it never counts.
///
/// [CR 712.6a]: https://yawgatog.com/resources/magic-rules/#R7126a
fn moves_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    counted: ZoneMoves,
) -> Result<L::PerPlayer<L::Count>, Full> {
    let ZoneMoves {
        filter,
        from: zone,
        elsewhere,
        to,
        controlled,
    } = counted;
    let mut counts: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    let mut add = |player: Seat, by: L::Count| {
        let n = &mut counts[player.index()];
        *n = n.checked_add(by).ok_or(Full::here())?;
        Ok(())
    };
    for &(slot, from, dest, _, _) in moves {
        let left_out = elsewhere && from == Zone::Battlefield;
        let elsewhere_to = if counted.is_from_graveyard() {
            dest == Zone::Graveyard
        } else {
            dest != to
        };
        if elsewhere_to || left_out || zone.is_some_and(|zone| zone != from) {
            continue;
        }
        let token = s.object(slot).is_token() || L::TOKEN_POOL.contains(slot);
        if from == Zone::Battlefield && (token || zone.is_some()) {
            let player = if controlled || s.shares_zones() {
                s.controller_or_owner(slot)
            } else {
                s.object(slot).owner()
            };
            if let Some(player) = player
                && filter.matches(s, t, slot, player, &Words::NONE)
            {
                add(player, objects_in(s, slot)?)?;
            }
            if zone.is_some() {
                continue;
            }
        }
        for (player, card) in cards_of(s, t, slot) {
            if counted.is_from_graveyard() && s.shares_zones() {
                // The shared graveyard is every player's, as `note_left_graveyards` says.
                for player in s.players().in_seat_order() {
                    if matches_outside(filter, card, player, &Words::NONE, 0) {
                        add(player, L::Count::ONE)?;
                    }
                }
                continue;
            }
            if matches_outside(filter, card, player, &Words::NONE, 0) {
                add(player, L::Count::ONE)?;
            }
        }
    }
    Ok(counts)
}

/// The power of the creatures of the batch that die and that `filter` accepts, for the player who
/// controlled each: the sum of the powers above zero, and the sum of how far the others are below it
/// ([`vellum_card::Tally::PowerDied`]). It is read of each as it last existed on the battlefield,
/// and each token of a stack has it. A permanent that is no creature has no power (see CR 208.3).
#[cold]
#[inline(never)]
fn power_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    filter: &vellum_card::Filter,
) -> Result<[L::PerPlayer<L::Count>; 2], Full> {
    let mut sums: [L::PerPlayer<L::Count>; 2] =
        core::array::from_fn(|_| Table::filled(L::Count::ZERO));
    for &(slot, from, dest, _, _) in moves {
        if from != Zone::Battlefield || dest != Zone::Graveyard {
            continue;
        }
        let derived = s.derived(slot);
        let Some(player) = s.controller_or_owner(slot) else {
            continue;
        };
        if !derived.types.contains(Types::CREATURE)
            || !filter.matches(s, t, slot, player, &Words::NONE)
        {
            continue;
        }
        let each = derived.power.to_i64();
        let tokens = i64::try_from(s.multiplicity(slot)).map_err(|_| Full::here())?;
        let power = each.checked_mul(tokens).ok_or(Full::here())?;
        let n = &mut sums[usize::from(power < 0)][player.index()];
        *n = L::Count::try_from_i64(power.saturating_abs())
            .and_then(|power| n.checked_add(power))
            .ok_or(Full::here())?;
    }
    Ok(sums)
}

/// Adds each player's number in `counts` to their `count`.
fn write_counts<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    count: Count,
    counts: &L::PerPlayer<L::Count>,
) -> Result<(), Full> {
    for player in s.players().in_seat_order() {
        let n = counts[player.index()];
        if !n.is_zero() {
            s.count_by(t, count, player, n)?;
        }
    }
    Ok(())
}

/// Whether a card of the game reads `count`, the creatures exiled, those that left the
/// battlefield or the cards put into exile this turn: one load of the table.
#[inline]
fn reads_this_turn(t: &GameTable, count: Count) -> bool {
    t.tally_place(count, Span::ThisTurn).is_some()
}

/// Counts each creature of the batch that goes from the battlefield to a zone `to` accepts, such
/// as exile, for the player who controls it, each token of a stack once. Its type and controller
/// are those it has just before it leaves (see [CR 608.2h]): "the effect uses the object's last
/// known information." A creature is a permanent (see [CR 109.2]), so a card exiled from another
/// zone is none. The zone is where replacement effects send the object, so a creature exiled
/// instead of dying counts as exiled.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
fn creatures_leaving<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    to: impl Fn(Zone) -> bool,
) -> Result<L::PerPlayer<L::Count>, Full> {
    let mut left: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    for &(slot, from, dest, _, _) in moves {
        if from == Zone::Battlefield && to(dest) && s.types(t, slot).intersects(Types::CREATURE) {
            let n = &mut left[s.controller(slot).index()];
            *n = n.checked_add(objects_in(s, slot)?).ok_or(Full::here())?;
        }
    }
    Ok(left)
}

/// Counts each card of the batch that is put into exile from another zone, for its owner (see
/// [CR 406.1]): "The exile zone is essentially a holding area for objects." The zone is where
/// replacement effects send it, so a card exiled instead of going to a graveyard counts. A token
/// and a copy of a spell are none (see [CR 111.6]): "A token isn't a card". The cards merged or
/// melded into a permanent go with it (see [CR 731.3]): "one permanent leaves the battlefield and
/// each of the individual components are put into the appropriate zone." Each counts, also under a
/// token. In the shared-deck format a card of the shared library or graveyard has no owner, and
/// counts for the active player: a card that says "a card was put into exile" sums every player.
///
/// [CR 406.1]: https://yawgatog.com/resources/magic-rules/#R4061
/// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
/// [CR 731.3]: https://yawgatog.com/resources/magic-rules/#R7313
fn put_into_exile<L: Layout>(
    s: &State<L>,
    moves: &[PreparedMove<L>],
) -> Result<L::PerPlayer<L::Count>, Full> {
    let mut put: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    for &(slot, from, dest, _, _) in moves {
        if from == Zone::Exile || dest != Zone::Exile {
            continue;
        }
        let under = (from == Zone::Battlefield).then(|| s.pile(slot));
        for card in std::iter::once(slot).chain(under.into_iter().flatten()) {
            let object = s.object(card);
            if object.is_token() || L::TOKEN_POOL.contains(card) {
                continue;
            }
            let owner = object.owner().unwrap_or(s.turn().active());
            let n = &mut put[owner.index()];
            *n = n.checked_add(L::Count::ONE).ok_or(Full::here())?;
        }
    }
    Ok(put)
}

/// Whether a card of the game reads the permanents a player sacrificed this turn: one load of
/// the table.
#[inline]
fn counts_sacrifices(t: &GameTable) -> bool {
    t.tally_place(Count::PermanentsSacrificed, Span::ThisTurn)
        .is_some()
        || !t.tallies().sacrifice_filters().is_empty()
}

/// Counts each permanent of the batch that is sacrificed for the player who controls it, before
/// any of them moves (see [CR 701.21a]): "To sacrifice a permanent, its controller moves it
/// from the battlefield directly to its owner's graveyard." One that a replacement effect sends
/// elsewhere was sacrificed all the same. Beside them, the kinds each player sacrificed, of
/// those a card asks about, a bit each.
///
/// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
#[allow(clippy::type_complexity)]
fn sacrificed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    reasons: MoveReasons<'_, L::Slot>,
) -> Result<(L::PerPlayer<L::Count>, L::PerPlayer<L::Count>), Full> {
    let mut sacrificed: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    let mut of_kinds: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    let asked = !t.tallies().sacrifice_filters().is_empty();
    for &(slot, from, _, _, _) in moves {
        if from == Zone::Battlefield && reasons.for_slot(slot) == Reason::Sacrifice {
            let controller = s.controller(slot);
            let n = &mut sacrificed[controller.index()];
            *n = n.checked_add(objects_in(s, slot)?).ok_or(Full::here())?;
            if asked {
                let kinds = s.sacrificed_kinds_of(t, controller, slot)?;
                let all = &mut of_kinds[controller.index()];
                *all = L::Count::try_from_i64(all.to_i64() | kinds.to_i64()).ok_or(Full::here())?;
            }
        }
    }
    Ok((sacrificed, of_kinds))
}

/// The card types of the permanents that the batch sacrifices, for the player who controls each and
/// so sacrifices it ([`vellum_card::Tally::SacrificedTypes`]). Each is judged as it is just before it
/// leaves, wherever it then goes (see [CR 608.2h]): "the effect uses the object's last known
/// information." So the types an effect gave it count.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn types_sacrificed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    reasons: MoveReasons<'_, L::Slot>,
) -> L::PerPlayer<Types> {
    let mut found: L::PerPlayer<Types> = Table::filled(Types::NONE);
    for &(slot, from, _, _, _) in moves {
        if from == Zone::Battlefield && reasons.for_slot(slot) == Reason::Sacrifice {
            let types = &mut found[s.controller(slot).index()];
            *types = types.union(s.types(t, slot));
        }
    }
    found
}

/// Counts each permanent `filter` accepts that the batch sacrifices, for the player who controls
/// it and so sacrifices it ([`vellum_card::Tally::SacrificedMatching`]), each token of a stack once.
/// It is judged as it is just before it leaves, wherever it then goes (see [CR 608.2h]): "the
/// effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn sacrificed_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    reasons: MoveReasons<'_, L::Slot>,
    filter: &vellum_card::Filter,
) -> Result<L::PerPlayer<L::Count>, Full> {
    let mut counts: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    for &(slot, from, _, _, _) in moves {
        if from != Zone::Battlefield || reasons.for_slot(slot) != Reason::Sacrifice {
            continue;
        }
        let player = s.controller(slot);
        if filter.matches(s, t, slot, player, &Words::NONE) {
            let n = &mut counts[player.index()];
            *n = n.checked_add(objects_in(s, slot)?).ok_or(Full::here())?;
        }
    }
    Ok(counts)
}

/// See [CR 701.9c]: "If a card is discarded, but an effect causes it to be put into a hidden
/// zone instead of into its owner's graveyard without being revealed, all values of that card's
/// characteristics are considered to be undefined." Keep only the cards the replacement reveals,
/// before a shuffle can change which card occupies each slot (see CR 701.20d).
///
/// [CR 701.9c]: https://yawgatog.com/resources/magic-rules/#R7019c
#[cold]
#[inline(never)]
pub(super) fn revealed_discards<L: Layout>(
    s: &State<L>,
    moves: &[PreparedMove<L>],
    revealed: [Option<crate::bitboard::Bitboard<L::Slot>>; 3],
    kept: &mut Vec<(Seat, crate::query::Copiable<L>)>,
) {
    for &(slot, from, to, ..) in moves {
        if from == Zone::Hand
            && to == Zone::Library
            && (revealed.iter().flatten()).any(|cards| cards.contains(slot))
            && let Some(owner) = s.object(slot).owner()
        {
            kept.push((owner, s.copiable_of_card(slot)));
        }
    }
}

/// Whether a card of the game reads the cards a player discarded this turn: one load of the
/// table.
#[inline]
pub(super) fn counts_discards(t: &GameTable) -> bool {
    (t.tally_place(Count::CardsDiscarded, Span::ThisTurn)).is_some()
        || !t.tallies().discarded_matching().is_empty()
}

/// Counts each card of a batch of discards for the player whose hand it leaves (see
/// [CR 701.9a]): "To discard a card, move it from its owner's hand to that player's graveyard."
/// One that a replacement effect sends elsewhere, as madness exiles it, was discarded all the
/// same (see [CR 702.35a]): "If a player would discard this card, that player discards it, but
/// exiles it instead of putting it into their graveyard".
///
/// [CR 701.9a]: https://yawgatog.com/resources/magic-rules/#R7019a
/// [CR 702.35a]: https://yawgatog.com/resources/magic-rules/#R70235a
#[cold]
#[inline(never)]
pub(super) fn note_discarded<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) -> Result<(), Full> {
    for &(slot, from, _, _, _) in moves {
        if from == Zone::Hand
            && let Some(player) = s.object(slot).owner()
        {
            s.count(t, Count::CardsDiscarded, player)?;
            s.count_discarded(t, player, slot)?;
        }
    }
    Ok(())
}

/// Whether a card of the game reads the cards that left a player's graveyard this turn: one load
/// of the table.
#[inline]
pub(super) fn counts_leaving_graveyards(t: &GameTable) -> bool {
    (t.tally_place(Count::CardsLeftGraveyard, Span::ThisTurn)).is_some()
}

/// Counts each card of the batch that leaves a graveyard for the player whose graveyard it is,
/// its owner, before any of them moves (see [CR 404.1]): "Each player's graveyard starts out
/// empty." In the shared-deck format it leaves every player's graveyard ("Anything referring to
/// 'your' graveyard or library is referencing the shared zone"). A token that ceases to exist
/// there is no card (see [CR 111.6]): "A token isn't a card".
///
/// [CR 404.1]: https://yawgatog.com/resources/magic-rules/#R4041
/// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
#[cold]
#[inline(never)]
pub(super) fn note_left_graveyards<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) -> Result<(), Full> {
    for &(slot, from, dest, _, _) in moves {
        if from != Zone::Graveyard
            || dest == Zone::Graveyard
            || s.object(slot).is_token()
            || L::TOKEN_POOL.contains(slot)
        {
            continue;
        }
        if s.shares_zones() {
            for player in s.players().in_seat_order() {
                s.count(t, Count::CardsLeftGraveyard, player)?;
            }
        } else if let Some(player) = s.object(slot).owner() {
            s.count(t, Count::CardsLeftGraveyard, player)?;
        }
    }
    Ok(())
}

/// Whether a card of the game reads the lands, the creatures, the artifacts or the permanents a
/// filter accepts that entered under a player's control this turn: one load of the table.
#[inline]
pub(super) fn counts_entered(t: &GameTable) -> bool {
    t.tallies().counts_entered()
}

/// Counts each land, each creature, each artifact and each permanent a tally's filter accepts of
/// `arrived`, the permanents the batch put onto the battlefield, for the player it entered under the control of (see [CR 603.6a]):
/// "Enters-the-battlefield abilities trigger when a permanent enters the battlefield." A token
/// counts, each token of a stack once, and an artifact creature counts as both. The layer results
/// are current, so a permanent that an effect makes a land as it enters is one. As
/// [`note_departures`] does, it reads every type and controller before it writes a
/// count.
///
/// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
#[cold]
#[inline(never)]
pub(super) fn note_entered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    arrived: &[L::Slot],
) -> Result<(), Full> {
    let kinds = [
        (Types::LAND, Count::LandsEntered),
        (Types::CREATURE, Count::CreaturesEntered),
        (Types::ARTIFACT, Count::ArtifactsEntered),
    ];
    let mut entered: [L::PerPlayer<L::Count>; 3] =
        std::array::from_fn(|_| Table::filled(L::Count::ZERO));
    for &slot in arrived {
        let types = s.types(t, slot);
        for (counts, (kind, _)) in entered.iter_mut().zip(kinds) {
            if types.intersects(kind) {
                let n = &mut counts[s.controller(slot).index()];
                *n = n.checked_add(objects_in(s, slot)?).ok_or(Full::here())?;
            }
        }
    }
    let mut matching = Vec::new();
    for &(filter, place) in t.tallies().entered_matching() {
        let mut counts: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
        for &slot in arrived {
            let player = s.controller(slot);
            if filter.matches(s, t, slot, player, &Words::NONE) {
                let n = &mut counts[player.index()];
                *n = n.checked_add(objects_in(s, slot)?).ok_or(Full::here())?;
            }
        }
        matching.push((place, counts));
    }
    // The kinds each permanent is, of those a card asks about, read of every one before a
    // count is written, as the types are.
    let mut of_kinds: L::Queue<(L::Slot, Seat, L::Count), 128> = Default::default();
    if !t.tallies().entry_filters().is_empty() {
        for &slot in arrived {
            let controller = s.controller(slot);
            let noted = s.entry_kinds_of(t, controller, slot)?;
            of_kinds.push((slot, controller, noted))?;
        }
    }
    // See CR 708.3: "Objects that are put onto the battlefield face down are turned face down
    // before they enter the battlefield".
    let notes_face_down = (t.tallies())
        .place(Count::FaceDownPlays, Span::ThisTurn)
        .is_some();
    for &slot in arrived.iter().filter(|_| notes_face_down) {
        if s.object(slot).face().is_face_down() {
            crate::objects::face_down::note_face_down_play(s, t, s.controller(slot))?;
        }
    }
    // The controller now, whoever controls the permanent later.
    if t.tallies().met().contains(&Met::EnteredUnder) {
        for &slot in arrived {
            let under = s.controller(slot);
            s.note_met(t, slot, &|_, met, you| {
                met == Met::EnteredUnder && you == under
            })?;
        }
    }
    for (counts, (_, count)) in entered.iter().zip(kinds) {
        for player in s.players().in_seat_order() {
            let n = counts[player.index()];
            if !n.is_zero() {
                s.count_by(t, count, player, n)?;
            }
        }
    }
    for (place, counts) in matching {
        for player in s.players().in_seat_order() {
            let n = counts[player.index()];
            if !n.is_zero() {
                s.count_at(t, place, player, n)?;
            }
        }
    }
    for &(slot, controller, noted) in of_kinds.as_slice() {
        let stacked = s.multiplicity(slot) > 1;
        let (first, _) = s.note_entry_kinds(t, controller, noted, stacked)?;
        // For "another": what each was the first to enter as.
        if t.tallies().ranks_entries() && !first.is_zero() {
            s.remember(slot, Memo::FirstEntry(controller, first))?;
        }
    }
    Ok(())
}

/// How many permanents the slot holds: each token of a stack is one.
fn objects_in<L: Layout>(s: &State<L>, slot: L::Slot) -> Result<L::Count, Full> {
    let each = usize::try_from(s.multiplicity(slot)).map_err(|_| Full::here())?;
    L::Count::try_from_usize(each).ok_or(Full::here())
}
