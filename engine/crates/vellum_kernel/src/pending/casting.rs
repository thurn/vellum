//! A spell being cast or an ability being activated: what it puts on the stack, and the
//! choices made so far.
//!
//! Implements: none. Stores the progress of a casting while it waits for a decision.

use vellum_card::{LentSpending, ManaColor, SpecIx, Zone};

use super::CastStep;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::ids::SlotId as _;
use crate::layout::{Layout, Number, Small, UnsignedNumber as _};

/// What a [`Casting`] puts on the stack, which decides the steps it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastKind {
    /// A spell being cast.
    Spell(SpellCast),
    /// An activated ability being activated (see CR 602.2).
    Activation,
    /// A triggered ability being put on the stack: targets only, no costs and no change of
    /// priority (see CR 603.3d).
    Trigger,
}

/// How a spell is cast. "Free" is without paying its mana cost (see [CR 118.9]). "Resolving" is
/// during the resolution of another spell or ability, so no player receives priority after it is
/// cast (see [CR 608.2g]). One value of the two together takes no byte of its own in a
/// [`CastKind`].
///
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellCast {
    Paid,
    Free,
    Resolving,
    FreeResolving,
}

impl SpellCast {
    /// The cast that is free or not, and during a resolution or not.
    pub const fn new(free: bool, resolving: bool) -> SpellCast {
        match (free, resolving) {
            (false, false) => SpellCast::Paid,
            (true, false) => SpellCast::Free,
            (false, true) => SpellCast::Resolving,
            (true, true) => SpellCast::FreeResolving,
        }
    }

    const fn free(self) -> bool {
        matches!(self, SpellCast::Free | SpellCast::FreeResolving)
    }

    const fn resolving(self) -> bool {
        matches!(self, SpellCast::Resolving | SpellCast::FreeResolving)
    }
}

// The hash of the form with a field for each of the two, which the benchmark pins read.
impl std::hash::Hash for CastKind {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        match self {
            CastKind::Spell(cast) => (0_isize, cast.free(), cast.resolving()).hash(h),
            CastKind::Activation => 1_isize.hash(h),
            CastKind::Trigger => 2_isize.hash(h),
        }
    }
}

/// A spell being cast or an ability being activated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Casting<L: Layout = Small> {
    pub player: Seat,
    pub kind: CastKind,
    pub step: CastStep<L>,
    /// The target spec being chosen (see CR 601.2c).
    pub spec: SpecIx,
    /// Generic mana of the cost that a part paid with objects rather than with mana
    /// ([`vellum_card::Measure::ForGeneric`]). The steps after that part read it.
    pub substituted: u8,
    /// The colored symbols of the cost that creatures paid for convoke rather than mana
    /// ([`vellum_card::Measure::ForMana`]), three bits a color in W, U, B, R, G order: the
    /// count of color `c` is `(paid_colors >> (3 * c)) & 7`. Generic mana they paid is in
    /// `substituted`. The steps after that part read it ([`Casting::paid`]). An activation, which
    /// nothing convokes, keeps [`Casting::pays_nothing`], [`Casting::lent_spending`] and
    /// [`Casting::added_parts`] here. While another player pays for assist, which is before any
    /// creature convokes the spell, it holds [`Casting::assisting`].
    pub paid_colors: u16,
    /// Which hybrid symbols were paid by tapping creatures for convoke (see CR 702.51a).
    pub paid_hybrid: vellum_card::Hybrid,
    /// Where a spell was before it moved to the stack (see CR 601.2a).
    pub from: Zone,
    /// Whether the spell uses [`vellum_card::Ability::cast_from_graveyard_each_turn`]
    /// ([`Casting::from_graveyard_permission`]), or an activation's cost is reduced on a condition
    /// ([`Casting::mana_reduced`]), in bit 7, the color of [`Casting::life_for`] in bits 4 to 6,
    /// and [`Casting::cost_choice`] in bits 0 to 3: one byte, as `Pending::Casting` has no room
    /// for more. Read and write it through those methods; it is public so that a casting can be
    /// copied with another field changed.
    pub packed: u8,
    /// The symbols of the cost that are paid with 2 life each: how many Phyrexian ones
    /// ([`Casting::phyrexian_life`]) in bits 0 and 1, and how many of a color
    /// ([`Casting::life_for`]) in bits 2 to 7. One byte, as `packed` is.
    pub life_symbols: u8,
    /// The life the spell's targets add to its cost ([`vellum_card::SpellCost::Life`]), as "Spells
    /// your opponents cast that target this creature cost an additional 3 life to cast." says,
    /// kept once all of them are chosen (see [CR 601.2f]): "Then the resulting total cost becomes
    /// “locked in.”"
    ///
    /// The 2 life for each time its caster pays for it to cost fewer symbols of a color
    /// ([`CastStep::LifeForLess`]) is added to it.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    pub target_life: u8,
    /// Times a repeatable additional cost is paid: replicate or multikicker, as
    /// [`CastStep::Replicate`] chose (see CR 702.56a and see CR 702.33c). For an ability, which
    /// has no such cost, it holds [`Casting::activation_increase`] instead, as
    /// `Pending::Casting` has no room for another field: read it through that method.
    pub replicates: L::Count,
    /// The generic mana reduction determined before any activation costs are paid, and a
    /// spell's emerge or harmonize reduction (see CR 702.119a and see CR 702.180a). For a spell
    /// cast with offering, whose reduction is a mana cost, it holds
    /// [`Casting::reduced_by_mana_cost_of`] instead, as `Pending::Casting` has no room for
    /// another field: read it through that method. For a spell cast with offering and for a given
    /// emerge cost, it only says that a permanent was chosen, by being more than 0: what each takes
    /// off is read from the permanents ([`crate::state::State::reductions_in_order`]).
    pub activation_reduction: L::Mana,
}

// `Pending::Casting` is held in the state: a field added to a casting fits in its padding.
const _: () = assert!(size_of::<Casting<Small>>() == 64);

// Preserve the state hash for ordinary casts and activations in saved rollout corpora.
impl<L: Layout> std::hash::Hash for Casting<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        (
            self.player,
            self.kind,
            self.step,
            self.spec,
            self.substituted,
        )
            .hash(h);
        if !matches!(self.from, Zone::Nowhere | Zone::Hand) {
            self.from.hash(h);
        }
        if self.from_graveyard_permission() {
            true.hash(h);
        }
        if self.paid_colors != 0 {
            self.paid_colors.hash(h);
        }
        if !self.paid_hybrid.is_empty() {
            self.paid_hybrid.hash(h);
        }
        if !self.activation_reduction.is_zero() {
            self.activation_reduction.hash(h);
        }
        if self.phyrexian_life() != 0 {
            self.phyrexian_life().hash(h);
        }
        if let Some((color, symbols)) = self.life_for() {
            (color, symbols).hash(h);
        }
        if self.life_for_less_settled() && self.life_for().is_none() {
            Self::LESS_SETTLED.hash(h);
        }
        if self.target_life != 0 {
            // The count alone could be another casting's Phyrexian symbols.
            (b't', self.target_life).hash(h);
        }
        if !self.replicates.is_zero() {
            self.replicates.hash(h);
        }
        if self.cost_choice().is_some() {
            self.cost_choice().hash(h);
        }
        if self.mana_reduced() {
            Self::MANA_REDUCED.hash(h);
        }
    }
}

impl<L: Layout> Casting<L> {
    /// A casting of `kind` by `player` that starts at `step`, at the first target spec.
    pub fn new(player: Seat, kind: CastKind, step: CastStep<L>) -> Casting<L> {
        Casting {
            player,
            kind,
            step,
            spec: SpecIx::default(),
            substituted: 0,
            paid_colors: 0,
            paid_hybrid: vellum_card::Hybrid::NONE,
            from: Zone::Nowhere,
            packed: 0,
            life_symbols: 0,
            target_life: 0,
            replicates: L::Count::ZERO,
            activation_reduction: L::Mana::ZERO,
        }
    }

    /// The generic mana that static abilities add to an activation's cost
    /// ([`vellum_card::AbilityCost::more`]), determined before any of its costs are paid, as one
    /// of them may move the permanent that adds it or the ability's own source: 0 for a spell.
    #[inline]
    pub fn activation_increase(&self) -> L::Count {
        match self.kind {
            CastKind::Activation => self.replicates,
            CastKind::Spell(_) | CastKind::Trigger => L::Count::ZERO,
        }
    }

    /// Keeps `more` as [`Casting::activation_increase`] of an activation.
    pub fn set_activation_increase(&mut self, more: L::Count) {
        debug_assert!(matches!(self.kind, CastKind::Activation));
        self.replicates = more;
    }

    /// The slot kept by [`Casting::reduce_by_mana_cost_of`], for a spell cast with offering. Once
    /// the permanent is chosen for good, [`crate::memos::Memo::ReducedWith`] on it says so, and is
    /// what to read first: another storage layout can number the slot differently.
    pub fn reduced_by_mana_cost_of(&self) -> Option<L::Slot> {
        debug_assert!(matches!(self.kind, CastKind::Spell(_)));
        let after = usize::try_from(self.activation_reduction.to_u64()).ok()?;
        L::Slot::try_from_index(after.checked_sub(1)?)
    }

    /// Keeps the permanent in `slot` as the one whose mana cost reduces the cost of the spell
    /// (see CR 702.48a): one more than its index, so that 0 is none.
    ///
    /// # Errors
    ///
    /// [`Full`] if the layout's count of mana can't hold the slot's number.
    pub fn reduce_by_mana_cost_of(&mut self, slot: L::Slot) -> Result<(), Full> {
        let after = u64::try_from(slot.index() + 1).map_err(|_| Full::here())?;
        self.activation_reduction = L::Mana::try_from_u64(after).ok_or(Full::here())?;
        Ok(())
    }

    const GRAVEYARD_PERMISSION: u8 = 1 << 7;
    /// The same bit as the permission, which only a spell uses.
    const MANA_REDUCED: u8 = Self::GRAVEYARD_PERMISSION;

    /// Whether the condition of the ability's own mana reduction
    /// ([`vellum_card::Ability::costs_less_mana_if`]) held as the activation began. The total
    /// cost becomes "locked in" (see CR 601.2f, and see CR 602.2b, which applies it to an ability), so what
    /// paying it does to the condition changes nothing.
    #[inline]
    pub fn mana_reduced(&self) -> bool {
        matches!(self.kind, CastKind::Activation) && self.packed & Self::MANA_REDUCED != 0
    }

    /// Keeps that the activation's cost is reduced ([`Casting::mana_reduced`]).
    pub fn reduce_mana(&mut self) {
        debug_assert!(matches!(self.kind, CastKind::Activation));
        self.packed |= Self::MANA_REDUCED;
    }

    const PAYS_NOTHING: u16 = 1 << 15;
    const LENT_ANY_COLOR: u16 = 1 << 14;
    /// Where one more than the index of the color of [`LentSpending::Mana`] is kept, in three bits
    /// above the low byte, which holds [`Casting::added_parts`].
    const LENT_COLOR: u32 = 8;

    /// Whether {0} is paid rather than the whole cost of the ability being activated, as
    /// [`vellum_card::EquipRule::FirstIsFree`] says. Determined as the activation begins, or as its
    /// player chooses between {0} and the printed cost, and only what raises the total is added to
    /// it (see CR 601.2f).
    #[inline]
    pub fn pays_nothing(&self) -> bool {
        self.paid_colors & Self::PAYS_NOTHING != 0 && matches!(self.kind, CastKind::Activation)
    }

    /// Keeps that {0} is paid rather than the activation's cost ([`Casting::pays_nothing`]).
    pub fn pay_nothing(&mut self) {
        debug_assert!(matches!(self.kind, CastKind::Activation));
        self.paid_colors |= Self::PAYS_NOTHING;
    }

    /// Which mana may be spent as though it were mana of any color to activate the ability being
    /// activated, if it was lent so ([`vellum_card::Lends::spending`], see CR 609.4b).
    #[inline]
    pub fn lent_spending(&self) -> Option<LentSpending> {
        if !matches!(self.kind, CastKind::Activation) {
            None
        } else if self.paid_colors & Self::LENT_ANY_COLOR != 0 {
            Some(LentSpending::AnyMana)
        } else {
            let color = usize::from(self.paid_colors >> Self::LENT_COLOR & 0b111).checked_sub(1)?;
            ManaColor::ALL.get(color).copied().map(LentSpending::Mana)
        }
    }

    /// Keeps how the activation's lending effect lets mana be spent ([`Casting::lent_spending`]).
    pub fn lend_spending(&mut self, spending: LentSpending) {
        debug_assert!(matches!(self.kind, CastKind::Activation));
        self.paid_colors |= match spending {
            LentSpending::AnyMana => Self::LENT_ANY_COLOR,
            LentSpending::Mana(color) => (color as u16 + 1) << Self::LENT_COLOR,
        };
    }

    /// How many permanents other permanents' rule changes add to the cost of the ability being
    /// activated ([`vellum_card::Governed::AbilityCostPart`]), counted as its activation begins (see CR
    /// 601.2f). It is kept in the low byte of [`Casting::paid_colors`].
    #[inline]
    pub fn added_parts(&self) -> u8 {
        if matches!(self.kind, CastKind::Activation) {
            self.paid_colors.to_le_bytes()[0]
        } else {
            0
        }
    }

    /// Keeps that so many permanents are added to the activation's cost ([`Casting::added_parts`]).
    pub fn set_added_parts(&mut self, count: u8) {
        debug_assert!(matches!(self.kind, CastKind::Activation));
        self.paid_colors = self.paid_colors & 0xff00 | u16::from(count);
    }

    /// The same bit as [`Casting::pays_nothing`], which only an activation uses.
    const ASSISTING: u16 = Self::PAYS_NOTHING;
    /// Whether [`Casting::begin_assist`] kept the total.
    const ASSIST_TOTAL: u16 = 1 << 8;

    /// The generic mana that the player chosen for the spell's assist has undertaken to pay, while
    /// they pay it (see CR 702.132a). [`Casting::player`] is that player meanwhile, and the spell's
    /// controller is still its caster.
    #[inline]
    pub fn assisting(&self) -> Option<u8> {
        (self.paid_colors & Self::ASSISTING != 0 && matches!(self.kind, CastKind::Spell(_)))
            .then(|| self.paid_colors.to_le_bytes()[0])
    }

    /// Hands the payment over to `helper`, who pays `generic` mana for assist, of the `total` generic
    /// mana that the spell costs. The total is kept in [`Casting::activation_reduction`], where a spell
    /// cast for an emerge, harmonize or offering cost has no room for it.
    pub fn begin_assist(&mut self, helper: Seat, generic: u8, total: L::Mana) {
        debug_assert!(matches!(self.kind, CastKind::Spell(_)) && self.paid_colors == 0);
        self.player = helper;
        self.paid_colors = Self::ASSISTING | u16::from(generic);
        if self.activation_reduction.is_zero() {
            self.activation_reduction = total;
            self.paid_colors |= Self::ASSIST_TOTAL;
        }
    }

    /// Hands the payment back to `caster`, once the other player has paid or has left the game.
    /// Returns the generic mana of the total cost as it was before ([`Casting::begin_assist`]), if it
    /// was kept: "Then the resulting total cost becomes 'locked in.'" (see CR 601.2f)
    pub fn end_assist(&mut self, caster: Seat) -> Option<L::Mana> {
        self.player = caster;
        let kept = self.paid_colors & Self::ASSIST_TOTAL != 0;
        self.paid_colors = 0;
        kept.then(|| std::mem::replace(&mut self.activation_reduction, L::Mana::ZERO))
    }

    /// The spell is cast under a permanent's permission to cast from a graveyard:
    /// [`vellum_card::Ability::cast_from_graveyard_each_turn`], or a rule change
    /// ([`vellum_card::Governed::CastFromGraveyard`]). The permission limits the value of X, and
    /// is used, or the life it asks for is paid, as the spell becomes cast.
    #[inline]
    pub fn from_graveyard_permission(&self) -> bool {
        !matches!(self.kind, CastKind::Activation) && self.packed & Self::GRAVEYARD_PERMISSION != 0
    }

    /// The same casting, using the permission or not.
    #[must_use]
    pub fn with_graveyard_permission(mut self, uses: bool) -> Casting<L> {
        debug_assert!(!matches!(self.kind, CastKind::Activation));
        self.packed = (self.packed & !Self::GRAVEYARD_PERMISSION)
            | if uses { Self::GRAVEYARD_PERMISSION } else { 0 };
        self
    }

    const COST_CHOICE: u8 = 0b1111;

    /// The index of the alternative of the cost's choice of costs
    /// ([`vellum_card::CostPart::OneOf`]) that is paid, as [`CastStep::CostChoice`] chose
    /// (see CR 601.2b and see CR 601.2f), or `None` before the choice and for a cost with none.
    #[inline]
    pub fn cost_choice(&self) -> Option<u8> {
        (self.packed & Self::COST_CHOICE).checked_sub(1)
    }

    /// Records that the alternative at `index`, below 15, is paid.
    pub fn choose_cost(&mut self, index: u8) {
        debug_assert!(
            index < Self::COST_CHOICE,
            "a choice of costs has fewer than 15 alternatives"
        );
        self.packed = (self.packed & !Self::COST_CHOICE) | (index + 1);
    }

    /// How many of the cost's Phyrexian symbols are paid with 2 life each, as
    /// [`CastStep::Phyrexian`] chose (see CR 107.4f). The cost's other Phyrexian symbols
    /// are paid with mana. A spell cast for life rather than its mana cost, which has none, is
    /// marked with a count of 1.
    #[inline]
    pub fn phyrexian_life(&self) -> u8 {
        self.life_symbols & 0b11
    }

    /// The same casting, paying `symbols` Phyrexian symbols with life: a cost has at most three.
    #[must_use]
    pub fn with_phyrexian_life(mut self, symbols: u8) -> Casting<L> {
        debug_assert!(symbols <= 3, "a cost has at most three Phyrexian symbols");
        self.life_symbols = (self.life_symbols & !0b11) | symbols.min(3);
        self
    }

    /// The most symbols of a color that [`Casting::life_for`] counts, for which a player pays 124
    /// life: each number up to it is one of a decision's options ([`crate::decision::OPTIONS`]).
    pub const MOST_LIFE_FOR: u8 = 62;

    const LIFE_COLOR: u32 = 4;

    /// How many symbols of a color are paid with 2 life each under a rule change
    /// ([`vellum_card::Governed::LifeForMana`]), as [`CastStep::ColorForLife`] chose or as the
    /// one answer it had: `None` until then, and in every cast under no such rule. The choice
    /// stands if the permanent with the rule leaves while the cost is paid (see CR 601.2f).
    #[inline]
    pub fn life_for(&self) -> Option<(ManaColor, u8)> {
        let color = ((self.packed >> Self::LIFE_COLOR) & 0b111).checked_sub(1)?;
        let color = *ManaColor::ALL.get(usize::from(color))?;
        Some((color, self.life_symbols >> 2))
    }

    /// The value in place of the color of [`Casting::life_for`], past every color's, once
    /// [`Casting::settle_life_for_less`] is called.
    const LESS_SETTLED: u8 = 0b111;

    /// Whether the caster has chosen how often to pay life for fewer symbols
    /// ([`CastStep::LifeForLess`]), or had nothing to choose. The choices themselves are kept on
    /// the spell ([`crate::effects::CostChange::LifeForLess`]), and their life is part of
    /// [`Casting::target_life`]. [`Casting::life_for`] is chosen after them.
    #[inline]
    pub fn life_for_less_settled(&self) -> bool {
        (self.packed >> Self::LIFE_COLOR) & 0b111 != 0
    }

    /// The same casting, with that choice made ([`Casting::life_for_less_settled`]).
    #[must_use]
    pub fn settle_life_for_less(mut self) -> Casting<L> {
        if !self.life_for_less_settled() {
            self.packed |= Self::LESS_SETTLED << Self::LIFE_COLOR;
        }
        self
    }

    /// The same casting, paying `symbols` symbols of `color` with life, at most
    /// [`Casting::MOST_LIFE_FOR`].
    #[must_use]
    pub fn with_life_for(mut self, color: ManaColor, symbols: u8) -> Casting<L> {
        debug_assert!(symbols <= Self::MOST_LIFE_FOR);
        self.packed =
            (self.packed & !(0b111 << Self::LIFE_COLOR)) | ((color as u8 + 1) << Self::LIFE_COLOR);
        self.life_symbols = (self.life_symbols & 0b11) | (symbols.min(Self::MOST_LIFE_FOR) << 2);
        self
    }

    /// How many of the cost's colored symbols are paid with life, 2 each: its Phyrexian ones and
    /// those a rule change lets life pay for.
    pub fn symbols_for_life(&self) -> u16 {
        u16::from(self.phyrexian_life()) + self.life_for().map_or(0, |(_, symbols)| symbols.into())
    }

    /// How many symbols of the color with [`vellum_card::ManaColor`] index `color` (0 to 4)
    /// creatures paid for convoke ([`Casting::paid_colors`]).
    pub fn paid(&self, color: usize) -> u8 {
        if matches!(self.kind, CastKind::Activation) {
            return 0;
        }
        u8::try_from((self.paid_colors >> (3 * color)) & 7).expect("three bits")
    }

    /// Records that a creature paid one symbol of the color with index `color` (0 to 4). An
    /// eighth symbol of one color does not fit its three bits: no cost the card table holds
    /// has more than seven colored symbols of one color, so that is `Full`, and the game goes
    /// on in a larger layout, which keeps the same field.
    pub fn pay_color(&mut self, color: usize) -> Result<(), crate::fixed::Full> {
        debug_assert!(!matches!(self.kind, CastKind::Activation));
        if self.paid(color) == 7 {
            return Err(crate::fixed::Full::here());
        }
        self.paid_colors += 1 << (3 * color);
        Ok(())
    }

    /// Whether this is a spell cast without paying its mana cost (see CR 118.9).
    pub fn free(&self) -> bool {
        matches!(self.kind, CastKind::Spell(cast) if cast.free())
    }

    /// Whether this is a spell cast during another's resolution (see CR 608.2g).
    pub fn resolving(&self) -> bool {
        matches!(self.kind, CastKind::Spell(cast) if cast.resolving())
    }

    /// Whether this puts a triggered ability on the stack (see CR 603.3d).
    pub fn triggered(&self) -> bool {
        self.kind == CastKind::Trigger
    }
}
