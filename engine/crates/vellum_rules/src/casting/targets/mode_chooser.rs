//! The opponent who chose a spell's mode, whose permanents alone some of its targets may be: "up to
//! two target creatures that player controls"
//! ([`vellum_card::TargetSpec::controlled_by_mode_chooser`]).
//!
//! The spell remembers the player as a value it chose ([`Memo::Chosen`]), as it remembers a creature
//! type chosen for its targets ([`super::chosen_type`]), and a copy of it keeps the player the same
//! way (see CR 707.10).
//!
//! Implements: none. Applies the parent module's rules to one kind of restriction.

use vellum_card::ChosenKind;
use vellum_kernel::chosen::ChosenValue;

use super::Itself;
use super::chosen_type::player_of;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Memo, ObjectRef, State};

/// Has `spell` remember that `chooser` chose its mode.
#[cold]
#[inline(never)]
pub(in crate::casting) fn remember<L: Layout>(
    s: &mut State<L>,
    spell: ObjectRef<L>,
    chooser: Seat,
) -> Result<(), Full> {
    s.remember(spell.slot, Memo::Chosen(ChosenValue::Player(chooser)))
}

/// The permanents of `objects` that the opponent who chose the mode of the spell `itself` controls,
/// as the targets are chosen and again on resolution (see CR 608.2b). All of them before the mode is
/// chosen, when nobody is that player yet.
#[cold]
#[inline(never)]
pub(super) fn controlled<L: Layout>(
    s: &State<L>,
    objects: Bitboard<L::Slot>,
    itself: &Itself<L>,
) -> Bitboard<L::Slot> {
    let of_spell = |spell| s.chosen_of(spell, ChosenKind::Player)?.player();
    match player_of(itself.chosen).or_else(|| itself.spell.and_then(of_spell)) {
        Some(chooser) => objects.filter(|slot| s.controller(slot) == chooser),
        None => objects,
    }
}
