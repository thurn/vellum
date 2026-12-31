//! The mana spent on an activated ability's X, which its effect reads as it resolves: Illusionary
//! Mask's "a creature card in your hand whose mana cost could be paid by some amount of, or all
//! of, the mana you spent on {X}".
//!
//! And the colors of mana spent to cast a spell, which converge reads (`PaidAmount::ColorsSpent`):
//! Prismatic Ending's "if its mana value is less than or equal to the number of colors of mana
//! spent to cast this spell".
//!
//! And the colors of mana spent to activate an ability (`PaidAmount::ActivationColorsSpent`): Paragon of
//! Modernity's "If exactly three colors of mana were spent to activate this ability". And the types
//! of that mana, colorless among them, which `KeywordEffect::NoteManaSpent` notes: Jeweled Amulet.
//!
//! And how much mana was spent to activate an ability, which others trigger on
//! (`ManaEvent::ActivatesSpending`): Dynaheir, Invoker Adept.
//!
//! Implements: none. Records the mana an activation spent and compares a mana cost with it.
//!
//! The record is kept only in a game with such a card ([`Capability::SpentOnX`]), only for an
//! ability whose effect reads it, and only in the `Large` layout, so recording it in a `Small`
//! game is [`Full`] and moves the game to `Large` (`vellum_kernel`'s `SpentMana`). The colors
//! are kept only in a game with a card that reads them ([`Capability::ColorsSpent`]), only for
//! a spell whose face reads them or that a card may give sunburst or ask about
//! ([`GameTable::remembers_colors_spent`]), as a memo of the spell (`vellum_kernel`'s
//! `Memo::ColorsSpent`).

use vellum_kernel::mana_memory::marks::MANA_MARKS;
use vellum_kernel::{CardId, Number, UnsignedNumber};

use crate::card::{Behavior, Effect, FaceIx, ManaColor, ManaCost};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{CastKind, Casting, StackEntry, StackItem, State};
use crate::table::{Capabilities, Capability, GameTable};

/// Whether the effect of `entry`'s ability reads the mana spent on its X, or notes how much mana was
/// spent to activate it ([`vellum_card::KeywordEffect::NoteManaAmountSpent`]).
fn reads_spent<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    entry
        .ability_in(t)
        .is_some_and(|ability| match ability.body() {
            Behavior::Data(effect) => effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::MayCast { within_x: true, .. }
                        | Effect::Keyword(vellum_card::KeywordEffect::NoteManaAmountSpent)
                )
            }),
            Behavior::Custom(_) => false,
        })
}

/// For a rollout's choice of X for the spell `player` is casting, if it reads the number of
/// colors of mana spent to cast it: the colors their pool and untapped sources could add beyond
/// those its cost's colored symbols require, which is how many more colors a larger X could
/// count. X is chosen before the mana is paid (see CR 601.2b and see CR 601.2g), so Prismatic
/// Ending's {X}{W} is worth no more X than colors besides white. `None` for any other spell,
/// in a game whose cards never read the colors spent, or when inspecting a `Small` state's
/// mana sources exceeds `Small`'s class table: a rollout policy is an infallible heuristic over
/// already-legal options and cannot promote `Small` to `Large`, so falling back to `None` picks
/// the largest legal X without dropping any rule or legal choice.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed mana cost of the spell being cast"
)]
pub fn converge_x<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<u8> {
    if !t.can(Capability::ColorsSpent) {
        return None;
    }
    let entry = s.stack().last()?;
    let StackItem::Spell { card, face, .. } = entry.item else {
        return None;
    };
    if entry.controller() != player || !t.facts(card, face).reads_colors_spent() {
        return None;
    }
    // Rollout policies are infallible heuristics and do not promote `Small` to `Large`. If
    // `Small`'s mana-source class table is full, returning `None` falls back to picking the
    // largest legal X offered by the decision.
    let available = crate::mana::colors_available(s, t, player).ok()?;
    let symbols = t.def(card).face(face).cost.symbols;
    let required = (0..5)
        .filter(|&k| symbols[k] > 0)
        .fold(0_u8, |colors, k| colors | 1 << k);
    u8::try_from((available & !required).count_ones()).ok()
}

/// Whether `face` of `card` enters as a copy of another object, and so may become a
/// permanent that reads what was spent on its spell.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the spell being cast"
)]
pub(crate) fn copies_as_it_enters(t: &GameTable, card: impl CardId, face: FaceIx) -> bool {
    (t.def(card).face(face).abilities.iter()).any(vellum_card::Ability::copies_as_it_enters)
}

/// The colors among `spent`, mana spent by kind, a bit per color: colorless mana is none.
pub(crate) fn colors_of<N: Copy + Default + PartialEq>(spent: &[N; 6]) -> u8 {
    (0..5)
        .filter(|&k| spent[k] != N::default())
        .fold(0, |colors, k| colors | 1 << k)
}

/// The types among `spent`, a bit per [`ManaColor`], colorless mana's included (see CR 106.1b).
fn types_of<N: Copy + Default + PartialEq>(spent: &[N; 6]) -> u8 {
    let colorless = spent[ManaColor::Colorless.index()] != N::default();
    colors_of(spent) | u8::from(colorless) << ManaColor::Colorless.index()
}

/// Records `spent`, mana just spent paying the cost of what `c` casts or activates, on its
/// stack entry, if it is an ability whose effect reads it, and its colors, if it is a spell
/// whose face or an ability that reads them. The mana cost of an ability that reads the mana
/// spent on its X is its {X} alone, so all of it was spent on X. One AND in a game whose cards never read either.
#[inline]
pub(super) fn record<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    spent: [L::Mana; 6],
) -> Result<(), Full> {
    if !t.can_any(
        const {
            Capabilities::any_of([
                Capability::SpentOnX,
                Capability::ColorsSpent,
                Capability::ManaSpent,
                Capability::ManaSpentOnAnySpell,
                Capability::CountsActivationMana,
            ])
        },
    ) && t
        .tally_place(
            crate::state::Count::ManaSpentOnSpells,
            vellum_card::Span::ThisTurn,
        )
        .is_none()
    {
        return Ok(());
    }
    record_read(s, t, sink, c, spent)
}

#[cold]
#[inline(never)]
fn record_read<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    spent: [L::Mana; 6],
) -> Result<(), Full> {
    let entry = s
        .stack()
        .last()
        .expect("the spell or ability being paid for");
    if let StackItem::Spell { card, face, .. } = entry.item
        && let Some(spell) = entry.spell()
    {
        let counts_x = super::costs::counts(t, entry);
        if t.can(Capability::ColorsSpent)
            && (t.remembers_colors_spent(card, face)
                || super::costs::takes_one_of_each_color(t, entry))
        {
            s.add_colors_spent(spell.slot, colors_of(&spent))?;
        }
        let copies = t.can(Capability::CopiesReadManaSpent) && copies_as_it_enters(t, card, face);
        let record_total = copies
            || t.can(Capability::ManaSpentOnAnySpell)
            || (t.can(Capability::ManaSpent) && t.facts(card, face).reads_mana_spent());
        if record_total {
            let mut total: u32 = 0;
            for &amount in &spent {
                let n = u32::try_from(vellum_kernel::Number::to_i64(amount))
                    .map_err(|_| Full::here())?;
                total = total.checked_add(n).ok_or(Full::here())?;
            }
            s.add_mana_spent(spell.slot, total)?;
        }
        if t.can(Capability::ManaSpent)
            && (t.can(Capability::EntersReadingManaSpent)
                || t.facts(card, face).reads_color_spent()
                || counts_x
                || (copies && t.can(Capability::CopiesReadColorSpent)))
        {
            for (&color, &amount) in ManaColor::ALL.iter().zip(spent.iter()) {
                if amount != L::Mana::default() {
                    let count = u32::try_from(vellum_kernel::Number::to_i64(amount))
                        .map_err(|_| Full::here())?;
                    s.add_color_spent(spell.slot, color, count)?;
                }
            }
        }
        if counts_x {
            super::costs::note_counted(s, t, c)?;
        }
        if t.tally_place(
            crate::state::Count::ManaSpentOnSpells,
            vellum_card::Span::ThisTurn,
        )
        .is_some()
        {
            super::expend::record(s, t, sink, c.player, &spent)?;
        }
        return Ok(());
    }
    if t.can(Capability::CountsActivationMana)
        && c.kind == CastKind::Activation
        // A special action, such as foretelling a card, is no activated ability (see CR 116.2).
        && !crate::game::special::is_special_action(s, t, entry)
    {
        let total = spent.iter().map(|&n| n.to_u64()).sum();
        s.note_activation_mana(t, c.player, total)?;
    }
    let entry = s
        .stack()
        .last()
        .expect("the spell or ability being paid for");
    if t.can(Capability::ColorsSpent)
        && c.kind == CastKind::Activation
        && let Some(ability) = entry.ability_in(t)
        && ability.reads_activation_kinds()
        && !ability.notes_activation_amounts()
    {
        let kinds = if ability.notes_activation_mana() {
            types_of(&spent)
        } else {
            colors_of(&spent)
        };
        s.record_activation_spent(kinds);
        return Ok(());
    }
    if !t.can(Capability::SpentOnX) {
        return Ok(());
    }
    if c.kind != CastKind::Activation || !reads_spent(t, entry) {
        return Ok(());
    }
    for (&color, &amount) in ManaColor::ALL.iter().zip(spent.iter()) {
        if amount != L::Mana::default() {
            s.record_spent_on_x(
                color,
                u8::try_from(vellum_kernel::Number::to_i64(amount)).map_err(|_| Full::here())?,
            )?;
        }
    }
    Ok(())
}

/// [`record`] of one mana of the kind `color`, spent a unit at a time by a manual payment.
#[inline]
pub(super) fn record_one<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    color: ManaColor,
) -> Result<(), Full> {
    let mut spent = [L::Mana::default(); 6];
    spent[color.index()] = L::Mana::from(1);
    record(s, t, sink, c, spent)
}

/// Whether `cost`, a card's mana cost, "could be paid by some amount of, or all of" the mana
/// `spent`: each colored or colorless symbol by mana of its own kind, and the generic part by
/// what is left of any kind. Both the amount and the kinds count, as the card's ruling says:
/// with {U}{U} spent, {U}{U}, {1}{U} and {2} could be paid, and {2}{U} and {G} could not. An {X}
/// in the cost is 0, as it is for a card cast without paying its mana cost (see CR 107.3b).
pub(crate) fn pays(cost: ManaCost, spent: [u32; 6]) -> bool {
    let cost = cost.with_x(0);
    if !cost.hybrid.is_empty() {
        // A hybrid symbol by mana of either of its colors (see CR 107.4e).
        return crate::mana::amounts_pay(spent, cost);
    }
    let mut left = 0_u64;
    for (&need, &have) in cost.symbols.iter().zip(spent.iter()) {
        let need = u32::from(need);
        if have < need {
            return false;
        }
        left += u64::from(have - need);
    }
    left >= u64::from(cost.generic)
}

/// Carries the total mana and per-color pip counts spent to cast a resolving permanent spell
/// onto its [`crate::replacement::event::Entry`], when the spell's face reads them, so
/// entering replacements and enters triggers can read them before and after the permanent
/// arrives.
#[cold]
#[inline(never)]
pub(crate) fn carry_mana_spent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell_slot: L::Slot,
    card: L::Card,
    face: FaceIx,
    how: &mut crate::replacement::event::Entry<L>,
) {
    // An enter-as-copy spell may become a permanent that reads what was spent as it enters, so
    // in a game with such a card every spell carries it. A card that reads the mana spent on
    // spells, as Lavinia, Azorius Renegade does, asks nothing of permanents, and carrying it
    // there would tell apart permanents that are the same.
    let copies = t.can(Capability::CopiesReadManaSpent) && copies_as_it_enters(t, card, face);
    if !copies
        && !t.can(Capability::EntersReadingManaSpent)
        && !t.facts(card, face).reads_mana_spent()
    {
        return;
    }
    let total = s.mana_spent(spell_slot);
    if total == 0 {
        return;
    }
    how.mana_spent = total;
    // A spell that enters as a copy carries the colors for the card it copies to count.
    if t.can(Capability::EntersReadingManaSpent)
        || t.facts(card, face).reads_color_spent()
        || (copies && t.can(Capability::CopiesReadColorSpent))
    {
        how.color_spent = ManaColor::ALL.map(|color| {
            let count = s.color_spent(spell_slot, color);
            L::Count::try_from_u64(u64::from(count)).expect("a memo count fits its layout")
        });
    }
}

/// Remembers the total mana and per-color pip counts spent to cast the spell that became
/// `slot`, so its enters triggers can read them at trigger time and on resolution (see CR 603.4).
#[cold]
#[inline(never)]
pub(crate) fn remember_mana_spent<L: Layout>(
    s: &mut State<L>,
    slot: L::Slot,
    mana_spent: u32,
    color_spent: [L::Count; 6],
) -> Result<(), Full> {
    s.add_mana_spent(slot, mana_spent)?;
    for (&color, count) in ManaColor::ALL.iter().zip(color_spent) {
        if count != L::Count::default() {
            let count = u32::try_from(count.to_u64()).map_err(|_| Full::here())?;
            s.add_color_spent(slot, color, count)?;
        }
    }
    Ok(())
}

/// How much of the mana spent to cast a resolving permanent spell each kind of source made, by
/// the marks of the mana, of those the spell counts. The permanent remembers it as it arrives
/// ([`remember_mana_sources`]), before any of its enters abilities reads it.
#[cold]
#[inline(never)]
pub(crate) fn mana_sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell_slot: L::Slot,
    card: L::Card,
    face: FaceIx,
) -> [L::Count; MANA_MARKS] {
    let read = crate::mana::marks_read(t, card, face) | t.mana_marks_of_entrants();
    std::array::from_fn(|mark| {
        if read & (1 << mark) == 0 {
            return L::Count::ZERO;
        }
        s.mana_spent_from(spell_slot, u8::try_from(mark).expect("a bit of a byte"))
    })
}

/// Has the permanent in `slot` remember what made the mana spent to cast its spell.
#[cold]
#[inline(never)]
pub(crate) fn remember_mana_sources<L: Layout>(
    s: &mut State<L>,
    slot: L::Slot,
    spent: [L::Count; MANA_MARKS],
) -> Result<(), Full> {
    for (mark, count) in (0u8..).zip(spent) {
        s.add_mana_spent_from(slot, mark, count)?;
    }
    Ok(())
}

/// The event may reach the other player after resolution has cleared the source's counters.
/// Save X on the announcement alone, leaving the stack entry used by the rules unchanged.
pub(super) fn announcement<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    recording: bool,
) -> crate::replacement::event::Event<L> {
    let mut announced = entry.clone();
    if recording
        && let Some(ability) = entry.ability_in(t)
        && let Some(x) = sacrifice_x(s, entry, ability)
    {
        announced.x = x;
    }
    crate::replacement::event::Event::Ability { entry: announced }
}

/// When the cost sacrifices the source, its badge disappears before anyone can respond.
/// Read the same counters during targeting and from the departed permanent after payment
/// (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)).
pub fn sacrifice_x<L: Layout>(
    state: &State<L>,
    entry: &StackEntry<L>,
    ability: &vellum_card::Ability,
) -> Option<L::Count> {
    if !ability.says_where_x() || !ability.cost().does(vellum_card::CostAction::Sacrifice) {
        return None;
    }
    let source = entry.source()?;
    let mut kind = None;
    let mut ambiguous = false;
    ability.walk(&mut |node| {
        if let vellum_card::Node::Amount(vellum_card::Amount::Counters(
            vellum_card::Objects::This,
            counter,
        )) = node
        {
            ambiguous |= kind.is_some_and(|previous| previous != *counter);
            kind = Some(*counter);
        }
    });
    let kind = kind.filter(|_| !ambiguous)?;
    let count = if state.is_current(source) {
        state.counters_of(source.slot, kind)
    } else {
        // The announcement can outlive even the last-known row if nobody responded.
        state
            .last_known(source)
            .map_or(entry.x, |row| row.counters.get(kind))
    };
    Some(count)
}
