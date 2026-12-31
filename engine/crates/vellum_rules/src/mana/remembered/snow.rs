//! What a payment of a cost with {S} asks of the mana it spends (see [CR 107.4h]): "a cost that can
//! be paid with one mana of any type produced by a snow source".
//!
//! Such mana is marked as it is made, as mana that a spell counts is ([`super::marked`]).
//!
//! [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h
//!
//! Implements: none. [`crate::mana::snow`] declares the rule.

use vellum_card::mana::SymbolCount;
use vellum_card::{Ability, Colors, Face};
use vellum_kernel::mana_memory::RememberedMana;
use vellum_kernel::mana_memory::marks::{ManaMark, asks_snow_to_cast};
use vellum_kernel::reference::Spell;
use vellum_kernel::{Number as _, UnsignedNumber};

use super::marked::marks_of;
use super::{Paying, spend_counted};
use crate::card::{ManaColor, ManaCost};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> Paying<L> {
    /// The same payment, for activating `ability`, whose cost may have {S}. One AND in a game that
    /// marks no mana.
    #[inline]
    pub(crate) fn snowy(self, t: &GameTable, ability: &Ability) -> Self {
        self.asking_snow(t, ability.cost().mana.snow() > 0)
    }

    /// The same payment, of a cost with {S} if `asks`.
    #[inline]
    pub(crate) fn asking_snow(self, t: &GameTable, asks: bool) -> Self {
        if t.can(Capability::MarksMana) && asks {
            Paying {
                snow: snow_mark(t),
                ..self
            }
        } else {
            self
        }
    }

    /// The same payment, for casting `face`, some cost of which may have {S}. One AND in a game that
    /// marks no mana.
    #[inline]
    pub(super) fn for_snow_costs(self, t: &GameTable, face: &Face) -> Self {
        if t.can(Capability::MarksMana) && asks_snow_to_cast(face) {
            Paying {
                snow: snow_mark(t),
                ..self
            }
        } else {
            self
        }
    }

    /// The same payment, where mana of snow sources may be spent as though it were mana of any color
    /// if `any_color` (see CR 609.4b).
    #[inline]
    pub(crate) fn spending_snow_as_any_color(mut self, t: &GameTable, any_color: bool) -> Self {
        self.set_snow_as_any_color(t, any_color);
        self
    }

    /// [`Paying::spending_snow_as_any_color`] in place, for the search's main path: a payment is
    /// large to copy.
    #[inline]
    pub(crate) fn set_snow_as_any_color(&mut self, t: &GameTable, any_color: bool) {
        if any_color {
            self.snow = snow_mark(t);
            self.snow_any_color = true;
        }
    }

    /// Whether the spell, or an ability that triggers as it is cast, counts the snow mana spent on it.
    pub(in crate::mana) fn counts_snow(&self) -> bool {
        self.marks & self.snow != 0 || self.of_colors.mark != 0
    }

    /// Whether mana of snow sources may be spent on it as though it were mana of any color.
    #[inline]
    pub(in crate::mana) fn snow_any_color(&self) -> bool {
        self.snow_any_color
    }

    /// Whether what made the mana says whether it pays `cost`, which this payment is of: it has {S},
    /// or mana of snow sources pays its colored symbols.
    #[inline]
    pub(in crate::mana) fn asks_source(
        &self,
        cost: &ManaCost<impl UnsignedNumber, impl SymbolCount>,
    ) -> bool {
        cost.snow() > 0 || self.snow_any_color
    }

    /// Whether the permanent in `slot` makes mana that pays {S}.
    pub(in crate::mana) fn makes_snow(&self, s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
        self.snow != 0 && marks_of(s, t, s.object_ref(slot)) & self.snow != 0
    }

    /// How much floating mana of `color` in the counts of `player`'s pool is from a snow source.
    pub(in crate::mana) fn snow_held(&self, s: &State<L>, player: Seat, color: ManaColor) -> u64 {
        (s.player(player).marked_mana().iter())
            .filter(|m| m.color == color && self.is_snow(m))
            .fold(0, |sum: u64, m| sum + u64::from(m.chosen_type))
    }

    /// The colors of the spell paid for, a bit each, where an ability counts only snow mana of those
    /// colors: a source that may make several kinds of mana makes one of them for generic mana. 0 for
    /// any other payment.
    #[inline]
    pub(in crate::mana) fn colors_counted(&self) -> u8 {
        self.of_colors.colors
    }

    /// The kinds of mana that the payment counts, a bit each: every kind, but where only snow mana of
    /// the spell's colors is counted.
    pub(in crate::mana) fn kinds_counted(&self) -> u8 {
        let OfColors { mark, colors, .. } = self.of_colors;
        if mark == 0 || self.snow != 0 || self.marks & !mark != 0 {
            u8::MAX
        } else {
            colors
        }
    }

    /// Whether some of the cost is {S}, so that a plan is judged by how much snow mana it spends.
    #[inline]
    pub(in crate::mana) fn asks_snow(&self) -> bool {
        self.snow != 0
    }

    /// The same payment, once every {S} of its cost is paid: any mana pays the rest.
    #[inline]
    pub(in crate::mana) fn past_snow(self) -> Self {
        Paying {
            snow: 0,
            snow_any_color: false,
            ..self
        }
    }

    /// The same payment, by a plan for a cost with `snow` {S} symbols ([`spend_planned`]).
    #[inline]
    pub(in crate::mana) fn owing_snow(self, snow: u64) -> Self {
        Paying {
            snow_owed: u32::try_from(snow).unwrap_or(u32::MAX),
            ..self
        }
    }

    /// Whether `mana`, in a pool, is from a snow source.
    pub(in crate::mana) fn is_snow(&self, mana: &RememberedMana<L>) -> bool {
        mana.marks & self.snow != 0
    }

    /// Whether `player` has floating mana of `color` from a snow source in their pool's counts,
    /// which this payment spends before their other mana of the color.
    pub(in crate::mana) fn has_snow(&self, s: &State<L>, player: Seat, color: ManaColor) -> bool {
        self.snow_held(s, player, color) > 0
    }
}

/// The mark of snow mana. A game with a payment that asks for it has one.
fn snow_mark(t: &GameTable) -> u8 {
    t.mana_mark(ManaMark::Snow).map_or(0, |mark| 1 << mark)
}

/// That an ability counts the snow mana spent on a spell that is of one of the spell's colors, as "if
/// {S} of any of that spell's colors was spent to cast it" does.
#[derive(Clone, Copy, Debug)]
pub(super) struct OfColors {
    /// The mark such mana is remembered by, which no mana in a pool has, or 0 where none asks.
    pub(super) mark: u8,
    /// The mark of snow mana.
    pub(super) snow: u8,
    /// The spell's colors, a bit each.
    pub(super) colors: u8,
}

impl OfColors {
    pub(super) const NONE: OfColors = OfColors {
        mark: 0,
        snow: 0,
        colors: 0,
    };

    /// What a payment that counts the mana of `marks` for a spell of the colors `colors` reads.
    #[inline]
    pub(super) fn of(t: &GameTable, marks: u8, colors: &dyn Fn() -> Colors) -> OfColors {
        if marks == 0 {
            OfColors::NONE
        } else {
            OfColors::of_marks(t, marks, colors)
        }
    }

    #[cold]
    #[inline(never)]
    fn of_marks(t: &GameTable, marks: u8, colors: &dyn Fn() -> Colors) -> OfColors {
        match t.mana_mark(ManaMark::SnowOfSpellsColor) {
            Some(mark) if marks & (1 << mark) != 0 => OfColors {
                mark: 1 << mark,
                snow: snow_mark(t),
                colors: colors().0,
            },
            _ => OfColors::NONE,
        }
    }

    /// [`OfColors::of`] for the spell `spell`, on the stack.
    #[inline]
    pub(super) fn of_spell<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        marks: u8,
        spell: Option<Spell<L>>,
    ) -> OfColors {
        spell.map_or(OfColors::NONE, |spell| {
            OfColors::of(t, marks, &|| s.colors(t, spell.slot()))
        })
    }
}

/// Spends `amount` mana of `color` from the pool's counts for a plan, as [`spend_counted`] does. Of a
/// cost with {S}, it spends snow mana first only for the {S} symbols still owed, and then other mana
/// first, so that a player who floats both keeps snow mana for the next {S}.
#[inline]
pub(in crate::mana) fn spend_planned<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
    paying: &mut Paying<L>,
) -> Result<(), Full> {
    if paying.asks_snow() {
        spend_sparing(s, t, player, color, amount, paying)
    } else {
        spend_counted(s, t, player, color, amount, paying)
    }
}

#[cold]
#[inline(never)]
fn spend_sparing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
    paying: &mut Paying<L>,
) -> Result<(), Full> {
    let snow = (paying.snow_held(s, player, color))
        .min(paying.snow_owed.into())
        .min(amount.to_u64());
    paying.snow_owed -= u32::try_from(snow).expect("no more than is owed");
    let rest = amount.to_u64() - snow;
    for (n, paying) in [(snow, *paying), (rest, paying.past_snow())] {
        if n > 0 {
            let n = L::Mana::try_from_u64(n).ok_or(Full::here())?;
            spend_counted(s, t, player, color, n, &paying)?;
        }
    }
    Ok(())
}
