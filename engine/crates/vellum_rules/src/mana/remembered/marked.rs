//! Mana made by a permanent of a subtype that a card asks about, as Bat Colony's "for each mana
//! from a Cave spent to cast it" does (see [CR 106.3]): "If mana is produced by an
//! ability, the source of that mana is the source of that ability".
//!
//! As a permanent of such a subtype makes mana, the mana is marked in its player's pool
//! (`vellum_kernel`'s `mana_memory::marks`). A payment for a spell whose face reads the marks
//! spends the marked mana first, and the spell remembers how much of it was spent
//! ([`State::add_mana_spent_from`]). Any other payment spends the unmarked mana first. Mana that
//! another effect adds as the permanent is tapped is not the permanent's (see CR 605.1b), so it
//! is not marked. A game without such a card has no marks ([`Capability::MarksMana`]).
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
//!
//! Implements: none. The module above declares the rules of mana that remembers.

use vellum_card::{Amount, Node, Objects, Rewrite};
use vellum_kernel::Number as _;
use vellum_kernel::mana_memory::marks::MANA_MARKS;

use super::Paying;
use crate::bitboard::Bitboard;
use crate::card::{FaceIx, ManaColor};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::{CardId, Seat};
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::reference::Permanent;

/// The marks a permanent has that made mana as `source`, a bit for each subtype of it that a
/// card of the game asks about: read now, or as it last existed on the battlefield if it was
/// sacrificed for the mana ([`keep_source`]). A card in a hand or a spell that makes mana is no
/// permanent, and "a Cave" means a permanent (see CR 109.2).
#[inline]
pub(crate) fn marks_of<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> u8 {
    if t.can(Capability::MarksMana) {
        subtypes_of(s, t, source)
    } else {
        0
    }
}

#[cold]
#[inline(never)]
fn subtypes_of<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> u8 {
    let current = s.is_current(source);
    if current && !s.object(source.slot).on_battlefield() {
        return 0;
    }
    let row = s.last_known(source);
    (0..).zip(t.mana_marks()).fold(0, |marks, (bit, &subtype)| {
        let has = if current {
            s.has_subtype(t, source.slot, subtype)
        } else {
            row.is_some_and(|row| row.derived.subtypes.contains(t.subtypes(), subtype))
        };
        marks | u8::from(has) << bit
    })
}

/// Keeps what `permanent` is before the cost of its mana ability moves it, for [`marks_of`].
#[inline]
pub(in crate::mana) fn keep_source<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    if t.can(Capability::MarksMana) {
        s.record_last_known(permanent)?;
    }
    Ok(())
}

/// Marks `amount` mana of `color` that `source` just added to `player`'s pool.
#[inline]
pub(crate) fn mark<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    source: Option<ObjectRef<L>>,
    color: ManaColor,
    amount: L::Mana,
) -> Result<(), Full> {
    match source {
        Some(source) if t.can(Capability::MarksMana) => {
            mark_from(s, t, player, source, color, amount)
        }
        _ => Ok(()),
    }
}

#[cold]
#[inline(never)]
fn mark_from<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    source: ObjectRef<L>,
    color: ManaColor,
    amount: L::Mana,
) -> Result<(), Full> {
    // Adding the mana may have changed what an ability that counts unspent mana does.
    layers::refresh(s, t, &mut Sink::off())?;
    let marks = subtypes_of(s, t, source);
    if marks == 0 {
        return Ok(());
    }
    s.mark_mana(player, color, marks, amount)
}

/// Spends `amount` mana of `color` from the pool's counts on what `paying` is for: the marked
/// mana first for a spell that reads the marks, which then remembers how much of it was spent.
#[inline]
pub(in crate::mana) fn spend_counted<L: Layout>(
    s: &mut State<L>,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
    paying: &Paying<L>,
) -> Result<(), Full> {
    if paying.marks == 0 {
        s.spend_mana(player, color, amount);
        return Ok(());
    }
    let spent = s.spend_marked_mana(player, color, amount, paying.marks);
    remember(s, paying, spent)
}

/// Has the spell `paying` is for remember the mana spent on it, by mark, that it reads.
#[cold]
#[inline(never)]
fn remember<L: Layout>(
    s: &mut State<L>,
    paying: &Paying<L>,
    spent: [u64; MANA_MARKS],
) -> Result<(), Full> {
    let Some(spell) = paying.object else {
        return Ok(());
    };
    for (mark, n) in (0u8..).zip(spent) {
        if paying.marks & (1 << mark) != 0 {
            let n = L::Count::try_from_u64(n).ok_or(Full::here())?;
            s.add_mana_spent_from(spell.slot(), mark, n)?;
        }
    }
    Ok(())
}

/// [`remember`] of one mana with the marks `marks`, whose spending is restricted.
#[inline]
pub(super) fn remember_one<L: Layout>(
    s: &mut State<L>,
    paying: &Paying<L>,
    marks: u8,
) -> Result<(), Full> {
    if marks & paying.marks == 0 {
        return Ok(());
    }
    let one = std::array::from_fn(|bit| u64::from(marks >> bit & 1));
    remember(s, paying, one)
}

/// The marks of the mana that a spell cast as `face` of `card` counts, a bit each. One that may
/// enter as a copy of another permanent counts every mark, for it may become a permanent that
/// reads one of the mana spent to cast it.
#[inline]
pub(crate) fn marks_read(t: &GameTable, card: impl CardId, face: FaceIx) -> u8 {
    if t.can(Capability::MarksMana) {
        read_by_face(t, card, face)
    } else {
        0
    }
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed face of the spell being cast or resolving"
)]
fn read_by_face(t: &GameTable, card: impl CardId, face: FaceIx) -> u8 {
    let mut read = 0;
    for ability in t.def(card).face(face).abilities {
        if ability
            .replacement()
            .is_some_and(|r| matches!(r.rewrite, Rewrite::EnterAsCopy { .. }))
        {
            return u8::MAX;
        }
        ability.walk(&mut |node| {
            if let Node::Amount(Amount::ManaSpentFrom {
                objects: Objects::This,
                from,
            }) = node
                && let Some(mark) = t.mana_marks().iter().position(|of| of == from)
            {
                read |= 1 << mark;
            }
        });
    }
    read
}

impl<L: Layout> Paying<L> {
    /// The permanents of `player` that a plan of this payment keeps in classes of their own:
    /// those that could also pay a mandatory tap ([`Paying::tap_candidates`]), and the second
    /// set too, those whose mana the spell counts, which the payment taps first.
    #[inline]
    #[allow(clippy::type_complexity)]
    pub(in crate::mana) fn set_apart(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
    ) -> (Option<Bitboard<L::Slot>>, Option<Bitboard<L::Slot>>) {
        let candidates = self.tap_candidates(s, t, player);
        if self.marks == 0 {
            return (candidates, None);
        }
        let watched = self.watched(s, t, player);
        (
            Some(candidates.unwrap_or(Bitboard::EMPTY) | watched),
            Some(watched),
        )
    }

    /// The permanents of `player` whose mana the spell counts.
    #[cold]
    #[inline(never)]
    fn watched(self, s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
        let mut watched = Bitboard::EMPTY;
        for (slot, _) in super::super::sources::controlled(s, player) {
            if subtypes_of(s, t, s.object_ref(slot)) & self.marks != 0 {
                watched.insert(slot);
            }
        }
        watched
    }

    /// The marks of the mana that the spell counts.
    #[inline]
    pub(in crate::mana) fn marks(&self) -> u8 {
        self.marks
    }
}
