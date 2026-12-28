//! The targeting events raised as a spell or ability gets its targets, and the crime its
//! controller commits by targeting what is an opponent's.
//!
//! Implements: CR 700.13

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{Event, EventKind, MatchedEvent, Sink};
use crate::stack::trigger;
use crate::state::{AbilityTarget, Count, StackEntry, State, Zone};
use crate::table::{Capability, GameTable};

use super::steps::top;

/// Matches the triggers of the objects the spell or ability on top of the stack targets, now
/// that its targets are chosen and it is cast, activated or put on the stack. Asked only in a
/// game whose cards listen to such an event, so others pay one AND.
#[cold]
#[inline(never)]
pub(crate) fn top_targeted<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let new = NewTargets::of(s, top(s));
    targeted(s, t, s.stack().len() - 1, &new)?;
    // The same moment is "put onto the stack": of a spell as it becomes cast (see CR 601.2i), of
    // an ability once it is activated or its targets are chosen, and of a copy.
    if t.can(Capability::WatchesStack) {
        let entry = top(s);
        let event = MatchedEvent::PutOntoStack {
            controller: entry.controller(),
            spell: entry.spell(),
            place: L::Index::try_from(s.stack().len() - 1).map_err(|_| Full::here())?,
        };
        trigger::match_built(s, t, &event)?;
    }
    Ok(())
}

/// The objects and players that a spell or ability has just made its targets.
pub(crate) struct NewTargets<L: Layout> {
    pub(crate) objects: Bitboard<L::Slot>,
    pub(crate) players: PlayerSet,
}

impl<L: Layout> NewTargets<L> {
    pub(crate) const NONE: Self = Self {
        objects: Bitboard::EMPTY,
        players: PlayerSet::NOBODY,
    };

    /// Every object and player that `entry` targets, each once.
    pub(crate) fn of(s: &State<L>, entry: &StackEntry<L>) -> Self {
        let objects = (entry.targets.iter())
            .filter_map(|target| target.as_object())
            .filter(|&object| s.is_current(object))
            .map(|object| object.slot)
            .collect();
        let players = PlayerSet::of(entry.targets.iter().filter_map(|target| target.as_player()));
        Self { objects, players }
    }

    /// These without those that `before`, the targets until now, has already.
    pub(crate) fn without(&self, before: &Self) -> Self {
        Self {
            objects: (self.objects).filter(|slot| !before.objects.contains(slot)),
            players: (self.players).filter(|player| !before.players.contains(player)),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.objects.is_empty() && self.players.is_empty()
    }
}

/// Matches the triggers of the `new` targets, which the spell or ability at `place` on the stack,
/// counted from the bottom, has just made its targets (see [CR 603.2e]): "Some trigger events
/// use the word 'becomes' ... These trigger only at the time the named event happens". Each
/// object and player once, however many of the targets it is. In a game that asks for the first time each
/// turn ([`Capability::TargetedThisTurn`]), a permanent then remembers whose spell or ability it
/// was. That is after its triggers are matched, so they read only the times before this one.
///
/// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
#[cold]
#[inline(never)]
pub(crate) fn targeted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    place: usize,
    new: &NewTargets<L>,
) -> Result<(), Full> {
    let entry = &s.stack()[place];
    let controller = entry.controller();
    let spell = entry.spell();
    let place = L::Index::try_from(place).map_err(|_| Full::here())?;
    for &slot in s.in_game_order(t, new.objects)?.iter() {
        let object = s.object_ref(slot);
        trigger::match_event(
            s,
            t,
            &Event::Targeted {
                object,
                controller,
                spell,
                place,
            },
        )?;
        if t.can(Capability::TargetedThisTurn) {
            s.note_targeted(slot, controller)?;
        }
    }
    if t.can(Capability::WatchesPlayersTargeted) {
        for player in new.players.in_seat_order() {
            let event = MatchedEvent::PlayerTargeted {
                player,
                controller,
                spell,
                place,
            };
            trigger::match_built(s, t, &event)?;
        }
    }
    // "You and/or" a permanent of yours is one event of the targets together.
    if !new.is_empty() {
        trigger::you_or_yours(s, t, place.into(), new.objects, new.players)?;
    }
    Ok(())
}

/// Counts the crime and raises [`Event::Crime`] if the spell or ability on top of the stack, now
/// cast, activated or put on the stack with its targets chosen, commits a crime ([`crime`]).
/// Asked only in a game whose cards listen to crimes or count them ([`asks_crime`]), so others
/// pay one AND and one load. A copy is neither cast nor activated
/// nor put on the stack as a triggered ability, so the copy path never asks.
///
/// The count can leave the layer results stale, in a game with a static ability that reads a
/// count of the turn, so they are refreshed before the triggers are matched against them.
#[cold]
#[inline(never)]
pub(crate) fn top_crime<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let Some(player) = crime(s, top(s)) else {
        return Ok(());
    };
    s.count(t, Count::Crimes, player)?;
    layers::refresh(s, t, sink)?;
    if t.listens_anywhere().hears(EventKind::Crime) {
        trigger::match_event(s, t, &Event::Crime { player })?;
    }
    Ok(())
}

/// Whether the game asks who commits a crime ([`top_crime`]): a card of it triggers on one, or
/// reads the crimes committed this turn.
#[inline]
pub(crate) fn asks_crime(t: &GameTable) -> bool {
    t.listens_anywhere().hears(EventKind::Crime)
        || t.tally_place(Count::Crimes, vellum_card::Span::ThisTurn)
            .is_some()
}

/// The player who commits a crime with `entry`, its controller, if any of its targets is
/// theirs to count ([CR 700.13]): "A player commits a crime as that player casts a spell,
/// activates an ability, or puts a triggered ability on the stack and that spell or ability
/// targets at least one opponent; at least one permanent, spell, or ability an opponent
/// controls; and/or at least one card in an opponent's graveyard." One crime however many such
/// targets it has. A card in a graveyard that no player owns, in a shared graveyard, is in
/// every player's graveyard, and so in an opponent's.
///
/// [CR 700.13]: https://yawgatog.com/resources/magic-rules/#R70013
pub(crate) fn crime<L: Layout>(s: &State<L>, entry: &StackEntry<L>) -> Option<Seat> {
    let criminal = entry.controller();
    let opponents = s.opponents_of(criminal);
    let opposing = |seat: Option<Seat>| seat.is_none_or(|seat| opponents.contains(seat));
    entry
        .targets
        .iter()
        .any(|target| {
            if let Some(player) = target.as_player() {
                return opponents.contains(player);
            }
            if let Some(AbilityTarget::At(place)) = target.as_ability() {
                return (s.stack().get(place))
                    .is_some_and(|ability| opponents.contains(ability.controller()));
            }
            let Some(object) = target.as_object().filter(|&object| s.is_current(object)) else {
                return false;
            };
            match s.object(object.slot).zone() {
                Zone::Battlefield | Zone::Stack => (s.controller_or_owner(object.slot))
                    .is_some_and(|controller| opponents.contains(controller)),
                Zone::Graveyard => opposing(s.object(object.slot).owner()),
                Zone::Library
                | Zone::Hand
                | Zone::Exile
                | Zone::Command
                | Zone::Nowhere
                | Zone::Merged
                | Zone::Outside
                | Zone::Ante => false,
            }
        })
        .then_some(criminal)
}
