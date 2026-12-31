//! Mana made by a permanent of a subtype or card type that a card asks about ([`ManaMark`]), as Bat
//! Colony's "for each mana from a Cave spent to cast it" does (see [CR 106.3]): "If mana is produced by an
//! ability, the source of that mana is the source of that ability".
//!
//! As such a permanent makes mana, the mana is marked in its player's pool
//! (`vellum_kernel`'s `mana_memory::marks`). A payment for a spell whose face reads the marks
//! spends the marked mana first, and the spell remembers how much of it was spent
//! ([`State::add_mana_spent_from`]). Any other payment spends the unmarked mana first. Mana that
//! another effect adds as the permanent is tapped is not the permanent's (see CR 605.1b), so it
//! is not marked. A game without such a card has no marks ([`Capability::MarksMana`]).
//!
//! An ability that triggers as a spell is cast may ask it of that spell, as "Whenever you cast a
//! creature spell, if three or more mana from creatures was spent to cast it" does. A payment for
//! a spell such an ability is about reads the marks as one for a spell that asks itself
//! ([`counted_as_cast`]).
//!
//! A permanent's replacement effect may ask it of the spells that other permanents were, as "Other
//! creatures you control enter with an additional +1/+1 counter on them for each mana from a
//! Treasure spent to cast them" does. Every permanent spell of such a game remembers those marks
//! ([`noted`]), since that permanent may arrive after the mana is spent, and a payment takes the
//! marked mana first only for a spell such a permanent of its caster's is about.
//!
//! The mana of a permanent that asks which spells were cast with it is marked too
//! ([`ASKED_ABOUT`]), and the permanent's ability triggers as such mana is spent on a spell it
//! is about ([`super::rider::whenever_cast`]).
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
//!
//! Implements: none. The module above declares the rules of mana that remembers.

use vellum_card::{
    Filter, Node, Objects, Players, Replaced, Replacement, Rewrite, Rider, Subject, Supertypes,
    TriggerEvent,
};
use vellum_kernel::Number as _;
use vellum_kernel::mana_memory::RememberedMana;
use vellum_kernel::mana_memory::marks::{ASKED_ABOUT, MANA_MARKS, ManaMark};

use super::{Paying, rider};
use crate::bitboard::Bitboard;
use crate::card::{FaceIx, ManaColor, Words};
use crate::continuous::{layers, rule_change};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::{CardId, Seat};
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Sink};
use crate::state::{ObjectRef, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::reference::{Permanent, Spell};

/// The marks of the mana a permanent made as `source`: a bit for each subtype and card type of it
/// that a card of the game asks about, and [`ASKED_ABOUT`] if it asks about its mana itself: read now, or as it last existed on the battlefield if it was
/// sacrificed for the mana ([`keep_source`]). A card in a hand or a spell that makes mana is no
/// permanent, and "a Cave" means a permanent (see CR 109.2).
#[inline]
pub(crate) fn marks_of<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> u8 {
    if t.can(Capability::MarksMana) {
        permanent_marks(s, t, source)
    } else {
        0
    }
}

#[cold]
#[inline(never)]
fn permanent_marks<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> u8 {
    let current = s.is_current(source);
    if current && !s.object(source.slot).on_battlefield() {
        return 0;
    }
    let row = s.last_known(source);
    // An ability of a permanent that has left doesn't trigger, so its mana isn't marked for it.
    let asked = if current {
        let (card, face) = s.definition(source.slot).record(t);
        rider::asks_about(t, card, face).map_or(0, |_| ASKED_ABOUT)
    } else {
        0
    };
    (0..)
        .zip(t.mana_marks())
        .fold(asked, |marks, (bit, &mark)| {
            let has = match (mark, current) {
                (ManaMark::Subtype(subtype), true) => s.has_subtype(t, source.slot, subtype),
                (ManaMark::Subtype(subtype), false) => {
                    row.is_some_and(|row| row.derived.subtypes.contains(t.subtypes(), subtype))
                }
                (ManaMark::Types(types), true) => s.types(t, source.slot).intersects(types),
                (ManaMark::Types(types), false) => {
                    row.is_some_and(|row| row.derived.types.intersects(types))
                }
                // See CR 205.4a: basic is a supertype; a basic land has both Basic and Land.
                (ManaMark::BasicLand, true) => {
                    s.supertypes(t, source.slot).intersects(Supertypes::BASIC)
                        && s.types(t, source.slot).intersects(vellum_card::Types::LAND)
                }
                (ManaMark::BasicLand, false) => row.is_some_and(|row| {
                    row.derived.supertypes.intersects(Supertypes::BASIC)
                        && row.derived.types.intersects(vellum_card::Types::LAND)
                }),
                // See CR 205.4g: "Any permanent with the supertype “snow” is a snow permanent."
                (ManaMark::Snow, true) => s.supertypes(t, source.slot).intersects(Supertypes::SNOW),
                (ManaMark::Snow, false) => {
                    row.is_some_and(|row| row.derived.supertypes.intersects(Supertypes::SNOW))
                }
                // Known only as the mana is spent on a spell ([`spent_of_colors`]).
                (ManaMark::SnowOfSpellsColor, _) => false,
            };
            marks | u8::from(has) << bit
        })
}

/// Keeps what `permanent` is before the cost of its mana ability moves it, for [`marks_of`]
/// and for an ability that triggers as it is tapped for mana (see CR 608.2h).
#[inline]
pub(in crate::mana) fn keep_source<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    if t.can(Capability::MarksMana) || t.listens_anywhere().hears(EventKind::TappedForMana) {
        s.record_last_known(t, permanent)?;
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
    let marks = permanent_marks(s, t, source);
    if marks == 0 {
        return Ok(());
    }
    s.mark_mana(player, color, marks, amount, source)
}

/// Spends `amount` mana of `color` from the pool's counts on what `paying` is for: the marked
/// mana first for a spell that reads the marks, which then remembers how much of it was spent, and
/// the mana of snow sources first for a cost with {S}.
/// Each permanent that asks about the spells its mana casts and made some of it triggers.
#[inline]
pub(in crate::mana) fn spend_counted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
    paying: &Paying<L>,
) -> Result<(), Full> {
    if paying.marks | paying.only | paying.snow == 0 && noted(t, paying) == 0 {
        s.spend_mana(player, color, amount);
        return Ok(());
    }
    spend_marked(s, t, player, color, amount, paying)
}

#[cold]
#[inline(never)]
fn spend_marked<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
    paying: &Paying<L>,
) -> Result<(), Full> {
    let marked = s.player(player).marked_mana();
    let before: Vec<RememberedMana<L>> = (marked.iter())
        .filter(|m| m.maker.is_some() && m.color == color)
        .copied()
        .collect();
    // Where only some mana may pay, that mana alone, even beside mana the spell counts.
    let first = if paying.only != 0 {
        paying.only
    } else if paying.snow != 0 {
        paying.snow
    } else {
        paying.marks()
    };
    let spent = s.spend_marked_mana(player, color, amount, first);
    remember(s, t, player, paying, spent_of_colors(paying, color, spent))?;
    let held = |pool: &[RememberedMana<L>], maker| {
        (pool.iter())
            .filter(|m| m.maker == maker && m.color == color)
            .map(|m| u64::from(m.chosen_type))
            .sum::<u64>()
    };
    for m in &before {
        if held(s.player(player).marked_mana(), m.maker) < held(&before, m.maker) {
            made_by_asker(s, t, player, paying, m.maker)?;
        }
    }
    Ok(())
}

/// Spends `amount` mana of `color` on the price of a mana ability that another payment activates,
/// unmarked mana first, and gives the marks of it that an ability triggers on
/// ([`GameTable::mana_marks_of_payments`]), a bit each.
#[cold]
#[inline(never)]
pub(in crate::mana) fn spend_on_price<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
) -> u8 {
    let spent = s.spend_marked_mana(player, color, amount, 0);
    let made = (0u8..).zip(spent).filter(|&(_, n)| n > 0);
    made.fold(0, |marks, (mark, _)| marks | 1 << mark) & t.mana_marks_of_payments()
}

/// `spent`, how much mana of `color` with each mark was spent on what `paying` is for, with the snow
/// mana among it counted as of one of the spell's colors too, if `color` is one
/// ([`ManaMark::SnowOfSpellsColor`]).
fn spent_of_colors<L: Layout>(
    paying: &Paying<L>,
    color: ManaColor,
    mut spent: [u64; MANA_MARKS],
) -> [u64; MANA_MARKS] {
    let of = paying.of_colors;
    if of.mark != 0 && of.colors & (1 << color.index()) != 0 {
        spent[of.mark.trailing_zeros() as usize] = spent[of.snow.trailing_zeros() as usize];
    }
    spent
}

/// Has the permanent `maker` trigger if it asks about the spell that `paying` is for, on which
/// mana it made was just spent.
fn made_by_asker<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    paying: &Paying<L>,
    maker: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    match (maker, paying.object) {
        (Some(maker), Some(spell)) => rider::whenever_cast(s, t, player, maker, spell),
        _ => Ok(()),
    }
}

/// The marks that a payment notes though what it is for doesn't count them, a bit each: those the
/// spell remembers ([`noted_by_spell`]), and those an ability triggers on ([`of_payment`]).
#[inline]
fn noted<L: Layout>(t: &GameTable, paying: &Paying<L>) -> u8 {
    if !t.can(Capability::MarksMana) {
        return 0;
    }
    noted_by_spell(t, paying) | of_payment(t, paying)
}

/// The marks that an ability triggers on having paid for what `paying` is for, a bit each
/// ([`vellum_card::ManaEvent::PaidFromSubtype`]): none unless it is the spell or activated
/// ability on the stack, or a mana ability with a price. A special action is told apart only once
/// it is taken (`casting::steps`).
#[inline]
fn of_payment<L: Layout>(t: &GameTable, paying: &Paying<L>) -> u8 {
    if paying.object.is_some() || paying.activates || paying.prices {
        t.mana_marks_of_payments()
    } else {
        0
    }
}

/// The marks that the spell `paying` is for remembers for other permanents to count as it enters
/// ([`GameTable::mana_marks_of_entrants`]), a bit each: none for a spell that is no permanent's.
#[inline]
fn noted_by_spell<L: Layout>(t: &GameTable, paying: &Paying<L>) -> u8 {
    if paying.object.is_none() {
        return 0;
    }
    let mut marks = t.mana_marks_of_spells_paid_from();
    if t.mana_marks_of_entrants() != 0 {
        marks |= noted_by_face(t, paying);
    }
    marks
}

/// Whether the spell `paying` is for remembers some mark for other permanents to count, so that
/// every unit of its payment must be spent through [`spend_counted`].
#[inline]
pub(in crate::mana) fn notes<L: Layout>(t: &GameTable, paying: &Paying<L>) -> bool {
    noted(t, paying) != 0
}

#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn noted_by_face<L: Layout>(t: &GameTable, paying: &Paying<L>) -> u8 {
    match paying.spell {
        Some((card, face)) if !t.def(card).face(face).is_instant_or_sorcery() => {
            t.mana_marks_of_entrants()
        }
        _ => 0,
    }
}

/// Has the spell `paying` is for remember the mana spent on it, by mark, that it reads, and
/// `player`'s payment the marks that an ability triggers on.
#[cold]
#[inline(never)]
fn remember<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    paying: &Paying<L>,
    spent: [u64; MANA_MARKS],
) -> Result<(), Full> {
    let made = (0u8..).zip(spent).filter(|&(_, n)| n > 0);
    let paid = made.fold(0, |marks, (mark, _)| marks | 1 << mark) & of_payment(t, paying);
    if paid != 0 {
        s.note_payment_marks(t, player, paid)?;
    }
    let Some(spell) = paying.object else {
        if paying.activation {
            // An ability that counts the mana reads one mark (`payable::activation`).
            if paying.marks.is_power_of_two()
                && (s.stack().last())
                    .and_then(|entry| entry.ability_in(t))
                    .is_some_and(vellum_card::Ability::counts_activation_mana)
            {
                return s.count_activation_spent(spent[paying.marks.trailing_zeros() as usize]);
            }
            let made = (0u8..).zip(spent).filter(|&(_, n)| n > 0);
            let marks = made.fold(0, |marks, (mark, _)| marks | 1 << mark) & paying.marks;
            if marks != 0 {
                s.record_activation_spent(marks);
            }
        }
        return Ok(());
    };
    let read = paying.marks | noted_by_spell(t, paying);
    for (mark, n) in (0u8..).zip(spent) {
        if n > 0 && read & (1 << mark) != 0 {
            let n = L::Count::try_from_u64(n).ok_or(Full::here())?;
            s.add_mana_spent_from(spell.slot(), mark, n)?;
        }
    }
    Ok(())
}

/// [`remember`] of the one mana `mana`, whose spending is restricted.
#[inline]
pub(super) fn remember_one<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    paying: &Paying<L>,
    mana: &RememberedMana<L>,
) -> Result<(), Full> {
    let marks = mana.marks;
    if marks & (paying.marks() | noted(t, paying)) == 0 {
        return Ok(());
    }
    let one = std::array::from_fn(|bit| u64::from(marks >> bit & 1));
    remember(
        s,
        t,
        player,
        paying,
        spent_of_colors(paying, mana.color, one),
    )?;
    made_by_asker(s, t, player, paying, mana.maker)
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
        if ability.replacement().is_some_and(|r| {
            matches!(
                r.rewrite,
                Rewrite::EnterAsCopy { .. }
                    | Rewrite::EnterAsCopyWithCounter { .. }
                    | Rewrite::EnterAsCopyGaining { .. }
                    | Rewrite::EnterAsCopyThenGain { .. }
                    | Rewrite::EnterAsCopyWithCounters { .. }
                    | Rewrite::CopyOneExilePair { .. }
                    | Rewrite::EnterAsCopyWithCopiedCounters { .. }
            )
        }) {
            return !ASKED_ABOUT;
        }
        ability.walk(&mut |node| {
            if let Some((Objects::This, mark)) = ManaMark::asked(node)
                && let Some(mark) = t.mana_mark(mark)
            {
                read |= 1 << mark;
            }
        });
    }
    read
}

/// The marks of the mana that the triggered abilities of permanents, and their replacements of
/// other permanents' entering, count of a spell being cast, a bit each: the spell `object` with the player casting it, or while it is not yet on the stack,
/// one cast as `face` of `card` by whoever controls such a permanent. Mana is spent as the cost is
/// paid, before the abilities trigger (see CR 601.2h, see CR 601.2i).
#[inline]
pub(super) fn counted_as_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (card, face): (L::Card, FaceIx),
    object: Option<(Spell<L>, Seat)>,
) -> u8 {
    if !t.can(Capability::MarksMana) {
        return 0;
    }
    let mut marks = t.mana_marks_of_spells_paid_from();
    if t.mana_marks_of_spells_cast() | t.mana_marks_of_entrants() != 0 {
        marks |= counted_by_triggers(s, t, (card, face), object);
    }
    marks
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of a spell that is not on the stack yet"
)]
fn counted_by_triggers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (card, face): (L::Card, FaceIx),
    object: Option<(Spell<L>, Seat)>,
) -> u8 {
    // Only an ability that asks about the mana has its spells matched: any other may filter
    // them by something a card not yet on the stack has no answer to, such as their targets.
    let about = |spells: &Filter, words: &Words| match object {
        Some((spell, player)) => spells.matches(s, t, spell.slot(), player, words),
        None => rule_change::accepts_through(*spells, t.def(card).face(face), None, 0, words),
    };
    let enters = |permanents: &Filter, words: &Words| match object {
        Some((spell, player)) => permanents.matches(s, t, spell.slot(), player, words),
        // Of a card not on the stack yet, only whether it would be a permanent is asked.
        None => !t.def(card).face(face).is_instant_or_sorcery(),
    };
    let mut marks = 0;
    for &slot in s.battlefield() {
        if object.is_some_and(|(_, player)| s.controller(slot) != player) {
            continue;
        }
        for (id, ability) in s.abilities(t, slot) {
            if let Some(&Replacement {
                replaces: Replaced::Enters { objects, .. },
                rewrite: Rewrite::EntersWithCounters(_, amount),
            }) = ability.replacement()
                && let Some((Objects::Those, mark)) = ManaMark::asked(Node::Amount(amount))
                && enters(objects, &s.ability_words(t, slot, id))
                && let Some(mark) = t.mana_mark(mark)
            {
                marks |= 1 << mark;
            }
            if let Some(trigger) = ability.trigger()
                && trigger.event == TriggerEvent::Casts
                && trigger.whose == Players::You
                && let Subject::A(spells) = &trigger.subject
            {
                let mut asked = 0;
                ability.walk(&mut |node| {
                    if let Some((Objects::TriggeredOn, mark)) = ManaMark::asked(node)
                        && let Some(mark) = t.mana_mark(mark)
                    {
                        asked |= 1 << mark;
                    }
                });
                if asked != 0 && about(spells, &s.ability_words(t, slot, id)) {
                    marks |= asked;
                }
            }
        }
    }
    marks
}

/// [`ASKED_ABOUT`] if some permanent's ability may trigger as the spell is cast with that
/// permanent's mana ([`Rider::WheneverCast`]): the spell `object` with the player
/// casting it, or while it is not yet on the stack, one cast as `face` of `card`.
#[inline]
pub(super) fn asked_about<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (card, face): (L::Card, FaceIx),
    object: Option<(Spell<L>, Seat)>,
) -> u8 {
    if t.can(Capability::MarksMana) && some_ability_asks(s, t, (card, face), object) {
        ASKED_ABOUT
    } else {
        0
    }
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of a spell that is not on the stack yet"
)]
fn some_ability_asks<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (card, face): (L::Card, FaceIx),
    object: Option<(Spell<L>, Seat)>,
) -> bool {
    let about = |spells: Filter, words: &Words| match object {
        Some((spell, player)) => spells.matches(s, t, spell.slot(), player, words),
        None => rule_change::accepts_through(spells, t.def(card).face(face), None, 0, words),
    };
    if s.changes_text() {
        // Two permanents with the ability may name different spells, so each is asked.
        return s.battlefield().iter().any(|&slot| {
            let (card, face) = s.definition(slot).record(t);
            rider::asks_about(t, card, face)
                .is_some_and(|(spells, _)| about(spells, &s.words_of(slot)))
        });
    }
    t.restrictions().iter().any(|restriction| {
        matches!(restriction.rider, Some(Rider::WheneverCast { spells, .. }) if about(spells, &Words::NONE))
    })
}

/// What a payment for an activated ability reads of the mana spent on it, and whether the ability
/// is on the stack.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MarksRead {
    marks: u8,
    snow: u8,
    colors: bool,
    activates: bool,
}

/// The marks of the mana that `ability` asks about or counts among that spent to activate it, a bit
/// each.
#[cold]
#[inline(never)]
fn activation_marks(t: &GameTable, ability: &vellum_card::Ability) -> u8 {
    let mut marks = 0;
    ability.activation_sources(&mut |from| {
        if let Some(mark) = t.mana_mark(ManaMark::Subtype(from)) {
            marks |= 1 << mark;
        }
    });
    marks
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
        if self.marks() == 0 {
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
            if permanent_marks(s, t, s.object_ref(slot)) & self.marks() != 0 {
                watched.insert(slot);
            }
        }
        watched
    }

    /// The marks of the mana that the spell or ability counts, or that alone pays for it. For a cost
    /// with {S}, the mark of snow mana alone, since how much of that a plan spends says whether it
    /// pays.
    #[inline]
    pub(in crate::mana) fn marks(&self) -> u8 {
        if self.snow != 0 {
            self.snow
        } else {
            // Snow mana of the spell's colors is marked in the pool as snow mana.
            self.marks | self.only | self.of_colors.snow
        }
    }

    /// `paying`, marked as a payment for a spell that reads the colors of mana spent to cast
    /// it if `entry` is one. One AND in a game whose cards never read them.
    #[inline]
    pub(super) fn colors_of(t: &GameTable, entry: &StackEntry<L>, paying: Paying<L>) -> Paying<L> {
        if !t.can_either(Capability::ColorsSpent, Capability::ManaSpent) {
            return paying;
        }
        let colors = match entry.item {
            StackItem::Spell { card, face, .. } => {
                let facts = t.facts(card, face);
                facts.reads_color_spent()
                    || t.remembers_colors_spent(card, face)
                    || (t.can(Capability::CopiesReadColorSpent)
                        && crate::casting::copies_as_it_enters(t, card, face))
            }
            StackItem::Activated { .. } => {
                (entry.ability_in(t)).is_some_and(vellum_card::Ability::reads_activation_kinds)
            }
            StackItem::Triggered { .. } => false,
        };
        Paying { colors, ..paying }
    }

    /// Whether the spell paid for reads the colors of mana spent to cast it, so that the
    /// payment's plans differ by the colors they spend.
    #[inline]
    pub(crate) fn reads_colors(&self) -> bool {
        self.colors
    }

    /// The same payment, distinguishing plans that spend different colors of mana.
    #[inline]
    pub(crate) fn reading_colors(self) -> Self {
        Self {
            colors: true,
            ..self
        }
    }

    /// The same payment, for the ability `ability` being activated, which may ask whether mana from
    /// a permanent of some subtype was spent on it (`Condition::ActivationSpentFrom`), or how much
    /// (`PaidAmount::ActivationManaFrom`).
    #[inline]
    pub(super) fn reading(self, t: &GameTable, ability: &vellum_card::Ability) -> Self {
        if !t.can(Capability::MarksMana) {
            return self;
        }
        let marks = activation_marks(t, ability);
        Paying {
            marks,
            activation: marks != 0,
            ..self
        }
    }

    /// The same payment, reading of the mana spent what `other` reads.
    #[inline]
    pub(crate) fn reading_as(self, other: MarksRead) -> Self {
        Paying {
            marks: other.marks,
            snow: other.snow,
            activation: other.marks != 0,
            activates: other.activates,
            colors: other.colors,
            ..self
        }
    }

    /// What it reads of the mana spent on it, for [`Paying::reading_as`].
    #[inline]
    pub(crate) fn reads(&self) -> MarksRead {
        MarksRead {
            marks: self.marks,
            snow: self.snow,
            colors: self.colors,
            activates: self.activates,
        }
    }
}
