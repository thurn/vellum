//! What the zone-change pipeline notes as a permanent leaves or enters the battlefield or a card
//! goes to a graveyard, for the cards that ask about it later in the turn.
//!
//! Implements: none. Revolt and void are ability words, and [`super`] runs the zone change itself.

use vellum_card::{Span, Types, Words};
use vellum_kernel::{Number as _, PlayerSet};

use super::{MoveReasons, PreparedMove, Reason};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::layout::{Layout, Table};
use crate::state::{Count, State, TurnFlag, Zone};
use crate::table::{Capability, GameTable};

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
    t.can_any([Capability::LeftBattlefield, Capability::NonlandLeft])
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
pub(super) fn counts_graveyard(t: &GameTable) -> bool {
    t.tally_place(Count::CreaturesDied, Span::ThisTurn)
        .is_some()
        || t.tally_place(Count::Descended, Span::ThisTurn).is_some()
}

/// Counts what the batch puts into graveyards, before the move ends what each object was: each
/// creature that dies for its controller, by last known information (see [CR 700.4]): "The
/// term dies means 'is put into a graveyard from the battlefield.'", tokens included; and each
/// permanent card for its owner, from any zone (see [CR 700.11]): "'The number of times [a
/// player] descended this turn' means 'the number of permanent cards put into [that player's]
/// graveyard from anywhere this turn.'" A token or a copy of a spell is no card. A card has
/// its front face's characteristics in a graveyard, so that face says whether it is a
/// permanent card.
///
/// Collects all counts before writing them so that marking `derived_dirty` for a static
/// ability that reads a tally in layers does not dirty derived state mid-batch.
///
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
/// [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard has the characteristics of its front face"
)]
pub(super) fn note_put_into_graveyards<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) -> Result<(), Full> {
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
            let controller = s.controller(slot);
            let n = &mut died[controller.index()];
            *n = n.checked_add(L::Count::ONE).ok_or(Full::here())?;
        }
        if counts_descended {
            let object = s.object(slot);
            let card = (s.card_def(t, slot))
                .filter(|_| !object.is_token() && !L::TOKEN_POOL.contains(slot));
            if let Some(owner) = object.owner()
                && card.is_some_and(|def| def.front().types.intersects(Types::PERMANENT))
            {
                let n = &mut descended[owner.index()];
                *n = n.checked_add(L::Count::ONE).ok_or(Full::here())?;
            }
        }
    }
    for player in s.players().in_seat_order() {
        let n = died[player.index()];
        if !n.is_zero() {
            s.count_by(t, Count::CreaturesDied, player, n)?;
        }
        let n = descended[player.index()];
        if !n.is_zero() {
            s.count_by(t, Count::Descended, player, n)?;
        }
    }
    Ok(())
}

/// Whether a card of the game reads the permanents a player sacrificed this turn: one load of
/// the table.
#[inline]
pub(super) fn counts_sacrifices(t: &GameTable) -> bool {
    t.tally_place(Count::PermanentsSacrificed, Span::ThisTurn)
        .is_some()
}

/// Counts each permanent of the batch that is sacrificed for the player who controls it, before
/// any of them moves (see [CR 701.21a]): "To sacrifice a permanent, its controller moves it
/// from the battlefield directly to its owner's graveyard." One that a replacement effect sends
/// elsewhere was sacrificed all the same. As [`note_put_into_graveyards`] does, it reads every
/// controller before it writes a count.
///
/// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
#[cold]
#[inline(never)]
pub(super) fn note_sacrificed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    reasons: MoveReasons<'_, L::Slot>,
) -> Result<(), Full> {
    let mut sacrificed: L::PerPlayer<L::Count> = Table::filled(L::Count::ZERO);
    for &(slot, from, _, _, _) in moves {
        if from == Zone::Battlefield && reasons.for_slot(slot) == Reason::Sacrifice {
            let n = &mut sacrificed[s.controller(slot).index()];
            *n = n.checked_add(L::Count::ONE).ok_or(Full::here())?;
        }
    }
    for player in s.players().in_seat_order() {
        let n = sacrificed[player.index()];
        if !n.is_zero() {
            s.count_by(t, Count::PermanentsSacrificed, player, n)?;
        }
    }
    Ok(())
}

/// Whether a card of the game reads the cards a player discarded this turn: one load of the
/// table.
#[inline]
pub(super) fn counts_discards(t: &GameTable) -> bool {
    (t.tally_place(Count::CardsDiscarded, Span::ThisTurn)).is_some()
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
        if from != Zone::Graveyard || dest == Zone::Graveyard || s.object(slot).is_token() {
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
/// [`note_put_into_graveyards`] does, it reads every type and controller before it writes a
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
                s.count_entered_matching(t, place, player, n)?;
            }
        }
    }
    Ok(())
}

/// How many permanents the slot holds: each token of a stack is one.
fn objects_in<L: Layout>(s: &State<L>, slot: L::Slot) -> Result<L::Count, Full> {
    let each = usize::try_from(s.multiplicity(slot)).map_err(|_| Full::here())?;
    L::Count::try_from_usize(each).ok_or(Full::here())
}
