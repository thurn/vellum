//! Direct state edit primitives for debugging and replay.
//!
//! These primitives deliberately sit outside the Comprehensive Rules. They mutate [`State`]
//! directly without running replacement effects, triggered abilities, state-based actions,
//! casting or timing rules, or zone-transfer restrictions. Callers must rebuild derived state
//! (layers) and check [`State::check_invariants`] after calling [`apply`].
//!
//! The session's `Game::edit` validates the mutation and replaces the open decision. Its
//! `with_rules` flag controls rule processing after the mutation. The session's `EditEntry`
//! records that flag and addresses objects by owner, zone, zone position, and card name so
//! replay can resolve them against the reconstructed state.
//!
//! Implements: none. Edit primitives deliberately sit outside the Comprehensive Rules.

use std::fmt;

use crate::event::Sink;
use crate::fixed::Full;
use crate::ids::{CardId, Seat, SlotId};
use crate::invariants::Violation;
use crate::layout::{Layout, Number, Small};
use crate::mana_memory::Keeps;
use crate::object::ObjectFlags;
use crate::relayout::Relayout;
use crate::state::{CounterKind, Flag, Pending, State, TurnStep, Zone, is_shared};
use crate::table::GameTable;
use crate::zone::Place;

/// A closed set of direct mutations that write a [`State`] outside the rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit<L: Layout = Small> {
    /// Moves `object` to `zone`, placing it at `position` (defaulting to the top) when `zone` is
    /// [`Zone::Library`]. Skips replacement effects, triggered abilities, and zone-transfer
    /// restrictions.
    Move {
        object: L::Slot,
        zone: Zone,
        position: Option<Place>,
    },
    /// Removes the stack entry at `index` (counted from the bottom of the stack). A spell card is
    /// moved to its owner's graveyard, a spell copy ceases to exist, and an ability is removed
    /// directly. Skips countering rules, replacement effects, and triggered abilities.
    RemoveStackEntry { index: usize },
    /// Sets `player`'s life total to `life`. Skips life-change replacement effects, damage rules,
    /// triggered abilities, and state-based actions.
    SetLife { player: Seat, life: L::Life },
    /// Sets the count of `kind` counters on battlefield permanent `object` to `count`. Skips
    /// counter replacement effects, triggered abilities, and state-based actions.
    SetCounters {
        object: L::Slot,
        kind: CounterKind,
        count: L::Count,
    },
    /// Sets whether battlefield permanent `object` is tapped. Skips tap/untap triggers and
    /// continuous-effect restrictions.
    SetTapped { object: L::Slot, tapped: bool },
    /// Sets the base controller of battlefield permanent `object` to `controller`. Skips
    /// control-changing effects, triggered abilities, and summoning-sickness rules.
    SetController { object: L::Slot, controller: Seat },
    /// Creates an object for `card` owned by `owner` directly in `zone` using a free pool slot.
    /// Skips casting, token-creation rules, replacement effects, and enters triggers.
    Create {
        card: L::Card,
        zone: Zone,
        owner: Seat,
    },
    /// Empties the stack (exiling spell cards, removing spell copies and abilities), ends combat,
    /// discards waiting triggers, empties mana pools, and moves to the cleanup step of the current
    /// turn. Skips remaining phases and steps, replacement effects, triggered abilities, and
    /// state-based actions.
    EndTurn,
}

impl<L: Layout> Edit<L> {
    /// Converts this edit into layout `M`, returning `None` if any slot, card index, or numeric
    /// value does not fit in `M`.
    #[cold]
    pub fn try_relayout<M: Layout>(&self) -> Option<Edit<M>> {
        Some(match *self {
            Edit::Move {
                object,
                zone,
                position,
            } => Edit::Move {
                object: object.to()?,
                zone,
                position,
            },
            Edit::RemoveStackEntry { index } => Edit::RemoveStackEntry { index },
            Edit::SetLife { player, life } => Edit::SetLife {
                player,
                life: life.to_layout()?,
            },
            Edit::SetCounters {
                object,
                kind,
                count,
            } => Edit::SetCounters {
                object: object.to()?,
                kind,
                count: count.to_layout()?,
            },
            Edit::SetTapped { object, tapped } => Edit::SetTapped {
                object: object.to()?,
                tapped,
            },
            Edit::SetController { object, controller } => Edit::SetController {
                object: object.to()?,
                controller,
            },
            Edit::Create { card, zone, owner } => Edit::Create {
                card: card.to()?,
                zone,
                owner,
            },
            Edit::EndTurn => Edit::EndTurn,
        })
    }
}

impl<L: Layout> Relayout for Edit<L> {
    type In<M: Layout> = Edit<M>;

    fn relayout<M: Layout>(&self) -> Edit<M> {
        self.try_relayout::<M>()
            .expect("an edit value fits in the target layout")
    }
}

/// Why an [`Edit`] could not be applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    /// The game is not at a human decision or paused, so an edit is not legal here.
    NotEditable,
    /// The addressed slot does not hold an object in the game.
    NoSuchObject,
    /// The addressed object is not on the battlefield.
    NotOnBattlefield,
    /// The stack has no entry at `index`.
    NoSuchStackEntry { index: usize, len: usize },
    /// `Seat` is not a seated player in the game.
    InvalidPlayer(Seat),
    /// The card index is not in the game's card table.
    NoSuchCard,
    /// A fixed layout capacity ran out while applying the edit.
    Full,
    /// Applying the edit violated a state invariant.
    Invariant(Violation),
}

impl From<Full> for EditError {
    fn from(_: Full) -> Self {
        EditError::Full
    }
}

impl From<Violation> for EditError {
    fn from(v: Violation) -> Self {
        EditError::Invariant(v)
    }
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditError::NotEditable => {
                write!(
                    f,
                    "edits are only legal at a human decision or while paused"
                )
            }
            EditError::NoSuchObject => write!(f, "no object exists at that slot"),
            EditError::NotOnBattlefield => write!(f, "object is not on the battlefield"),
            EditError::NoSuchStackEntry { index, len } => {
                write!(f, "no stack entry at index {index} (stack has {len})")
            }
            EditError::InvalidPlayer(seat) => write!(f, "player {} is not in the game", seat.get()),
            EditError::NoSuchCard => write!(f, "card is not in the game's card table"),
            EditError::Full => write!(f, "layout capacity exceeded while applying edit"),
            EditError::Invariant(v) => write!(f, "edit violated state invariant: {}", v.what),
        }
    }
}

impl std::error::Error for EditError {}

/// Applies `edit` directly to `state` outside the rules.
///
/// This function deliberately skips replacement effects, triggered abilities, state-based actions,
/// and timing rules. Derived characteristics may be left dirty; callers must rebuild derived state
/// and run [`State::check_invariants`] after calling this function.
#[cold]
pub fn apply<L: Layout>(
    state: &mut State<L>,
    table: &GameTable,
    edit: Edit<L>,
) -> Result<(), EditError> {
    match edit {
        Edit::Move {
            object,
            zone,
            position,
        } => apply_move(state, table, object, zone, position),
        Edit::RemoveStackEntry { index } => apply_remove_stack_entry(state, table, index),
        Edit::SetLife { player, life } => {
            if !state.players().contains(player) {
                return Err(EditError::InvalidPlayer(player));
            }
            state.board().set_life(player, life);
            Ok(())
        }
        Edit::SetCounters {
            object,
            kind,
            count,
        } => {
            if state.object(object).zone != Zone::Battlefield {
                return Err(EditError::NotOnBattlefield);
            }
            state.board().set_counters(object, kind, count)?;
            Ok(())
        }
        Edit::SetTapped { object, tapped } => {
            if state.object(object).zone != Zone::Battlefield {
                return Err(EditError::NotOnBattlefield);
            }
            state.board().set_tapped(object, tapped);
            state.forget_derived();
            Ok(())
        }
        Edit::SetController { object, controller } => {
            if !state.players().contains(controller) {
                return Err(EditError::InvalidPlayer(controller));
            }
            if state.object(object).zone != Zone::Battlefield {
                return Err(EditError::NotOnBattlefield);
            }
            state.board().set_controller(object, controller);
            Ok(())
        }
        Edit::Create { card, zone, owner } => apply_create(state, table, card, zone, owner),
        Edit::EndTurn => apply_end_turn(state),
    }
}

fn apply_move<L: Layout>(
    state: &mut State<L>,
    table: &GameTable,
    object: L::Slot,
    zone: Zone,
    position: Option<Place>,
) -> Result<(), EditError> {
    let current_zone = state.object(object).zone;
    if current_zone == Zone::Nowhere {
        return Err(EditError::NoSuchObject);
    }
    if current_zone == zone && zone != Zone::Library {
        return Ok(());
    }
    if current_zone == Zone::Stack {
        let obj_ref = state.object_ref(object);
        if let Some(spell) = state.spell(obj_ref) {
            state.take_off_stack(table, &mut Sink::off(), spell)?;
            if state.stack().is_empty() && matches!(state.pending(), Pending::Casting(_)) {
                state.pending = Pending::None;
            }
        }
    }
    if state.object(object).owner.is_none() && !is_shared(zone) {
        let active = state.turn().active();
        state.claim(object, active);
    }
    state.move_object(
        &mut Sink::off(),
        object,
        zone,
        position.unwrap_or(Place::Top),
    )?;
    state.forget_derived();
    Ok(())
}

fn apply_remove_stack_entry<L: Layout>(
    state: &mut State<L>,
    table: &GameTable,
    index: usize,
) -> Result<(), EditError> {
    let len = state.stack().len();
    let Some(entry) = state.stack().get(index).cloned() else {
        return Err(EditError::NoSuchStackEntry { index, len });
    };
    if let Some(spell_ref) = entry.spell() {
        let Some(spell) = state.spell(spell_ref) else {
            return Err(EditError::NoSuchObject);
        };
        state.take_off_stack(table, &mut Sink::off(), spell)?;
        if state.object(spell_ref.slot).is_token() {
            state.cease_to_exist(spell_ref.slot)?;
        } else {
            state.move_object(
                &mut Sink::off(),
                spell_ref.slot,
                Zone::Graveyard,
                Place::Top,
            )?;
        }
    } else {
        state.take_ability_off_stack(&mut Sink::off(), index)?;
    }
    if index + 1 == len && matches!(state.pending(), Pending::Casting(_)) {
        state.pending = Pending::None;
    }
    state.forget_derived();
    Ok(())
}

fn apply_create<L: Layout>(
    state: &mut State<L>,
    table: &GameTable,
    card: L::Card,
    zone: Zone,
    owner: Seat,
) -> Result<(), EditError> {
    if !state.players().contains(owner) {
        return Err(EditError::InvalidPlayer(owner));
    }
    if card.index() >= table.len() {
        return Err(EditError::NoSuchCard);
    }
    let slot = L::Slot::pool()
        .find(|&s| state.object(s).zone == Zone::Nowhere)
        .ok_or(EditError::Full)?;
    let shared = state.shares_zones() && is_shared(zone);
    let o = state.object_mut(slot);
    if o.incarnation == u16::MAX {
        return Err(EditError::Full);
    }
    o.card = card;
    if shared {
        o.owner = None;
        o.base_controller = Seat::P0;
    } else {
        o.owner = Some(owner);
        o.base_controller = owner;
    }
    o.flags = ObjectFlags::NONE;
    if zone == Zone::Battlefield {
        o.flags.set(Flag::Token, true);
    }
    state.move_object(&mut Sink::off(), slot, zone, Place::Top)?;
    state.forget_derived();
    Ok(())
}

fn apply_end_turn<L: Layout>(state: &mut State<L>) -> Result<(), EditError> {
    state.discard_waiting_triggers();
    while let Some(entry) = state.take_top_of_stack() {
        if let Some(spell_ref) = entry.spell() {
            if state.object(spell_ref.slot).is_token() {
                state.cease_to_exist(spell_ref.slot)?;
            } else {
                state.move_object(&mut Sink::off(), spell_ref.slot, Zone::Exile, Place::Top)?;
            }
        }
    }
    let remaining = state.in_zone(Zone::Stack);
    for slot in remaining.iter() {
        if state.object(slot).is_token() {
            state.cease_to_exist(slot)?;
        } else {
            state.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)?;
        }
    }
    state.settle_captured_words();
    state.end_combat();
    // Mana kept until end of turn lasts into the cleanup step this skips to (see CR 500.5),
    // unless the turn is ended during one.
    let turn = state.turn().step() != TurnStep::Cleanup;
    state.empty_mana_pools(Keeps {
        combat: false,
        turn,
    });
    state.pending = Pending::None;
    let active = state.turn().active();
    state.board().set_step(TurnStep::Cleanup);
    state.board().set_priority(active);
    state.set_cleanup_check(true);
    state.forget_derived();
    Ok(())
}
