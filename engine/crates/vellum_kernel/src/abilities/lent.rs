//! Resolves the abilities lent by a row of the grant table in game order.
//!
//! Implements: none. Indexes the donors of continuous effects that lend abilities.

use std::cell::Cell;
use std::ops::ControlFlow;

use vellum_card::{
    Ability, AbilityKind, BasicLandTypes, ChosenKind, FaceAbility, FaceIx, Filter, Keywords, Lends,
    Lent, LentFrom, LentSpending, Limit, Modification, ObjectAbility, Objects, Words, Zone,
};

use crate::bitboard::Bitboard;
use crate::effects::{LayerChange, LentOne};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::memos::LinkKind;
use crate::object::{
    AbilityMask, CACHED_LENT, CachedLent, GrantRow, GrantSource, LentAbility, LentSpan, ObjectRef,
};
use crate::pending::{Casting, ManaActionStart, Pending};
use crate::state::{GRANTS, State};
use crate::table::{Capability, GameTable};

/// The [`Lent`] that a lent row of the table of grants names, by its zero-based place among
/// the lending card's [`Modification::Lend`] parts across all faces.
pub(crate) fn lent_spec<L: Layout>(t: &GameTable, row: GrantRow<L>) -> Option<&'static Lent> {
    // A resolved effect says itself what it lends ([`State::card_loan`]).
    row.lender()?;
    let target = row.lent_index()?;
    let mut seen = 0usize;
    for face in t.def(row.card).faces {
        for ability in face.abilities {
            if let Some(spec) = ability.layer() {
                for modification in spec.modifications {
                    if let Modification::Lend(lent) = *modification {
                        if seen == target {
                            return Some(lent);
                        }
                        seen += 1;
                    }
                }
            }
        }
    }
    None
}

/// Whether a lending effect gives `ability`, one of a donor's: only a mana ability where the row
/// lends no other (`only_mana`, [`GrantRow::lends_only_mana`]).
pub(super) fn gives(which: Lends, only_mana: bool, ability: &Ability) -> bool {
    if only_mana && ability.kind() != AbilityKind::Mana {
        return false;
    }
    match ability.kind() {
        // A special action that is written as an ability of a permanent is no activated ability (see
        // CR 116.2).
        AbilityKind::Activated => {
            which.activated()
                && !ability.is_special_action_of_a_permanent()
                && match which {
                    Lends::NonloyaltyAnyColor => !ability.is_loyalty(),
                    Lends::Loyalty => ability.is_loyalty(),
                    Lends::Activated
                    | Lends::ActivatedNonMana
                    | Lends::ActivatedAndTriggered
                    | Lends::Triggered
                    | Lends::ActivatedOnceEachTurn
                    | Lends::ActivatedColorAsAny(_)
                    | Lends::ActivatedAnyColor => true,
                }
        }
        AbilityKind::Mana => which.mana(),
        AbilityKind::Triggered => which.triggered(),
        AbilityKind::Spell
        | AbilityKind::Static
        | AbilityKind::Replacement
        | AbilityKind::ManaChange => false,
    }
}

/// An ability a lending effect gives: the card and the face it is printed on, which of that
/// face's abilities it is, and the ability.
pub type LentIdentity<L> = (<L as Layout>::Card, FaceIx, FaceAbility, &'static Ability);

/// Whether a lending effect of `lender` takes abilities from `donor`, a permanent on the
/// battlefield, under `filter`. Two permanents share a name only if both have one: a face-down
/// creature "has no name" (see CR 708.2a). "This" is the lender, which "each other creature" leaves
/// out, and which an attachment, a host or a chosen value (see CR 607.2d) is read from.
fn lends<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: &Filter,
    donor: L::Slot,
    lender: L::Slot,
    words: &Words,
) -> bool {
    if let Filter::SameNameAs(Objects::This) = filter {
        (s.compared_name(t, donor)).is_some_and(|name| s.has_name(t, lender, name))
            || s.share_an_added_name(t, donor, lender)
    } else if let Filter::OneOf(Objects::This) = filter {
        donor == lender
    } else if let Filter::OneOf(Objects::AttachedTo) = filter {
        s.object(lender).attached_to() == Some(donor)
    } else if let Filter::AttachedTo(on @ (Objects::This | Objects::AttachedTo)) = filter {
        let host = if matches!(on, Objects::This) {
            Some(lender)
        } else {
            s.object(lender).attached_to()
        };
        host.is_some() && s.object(donor).attached_to() == host
    } else if let Filter::Chosen(kind) = filter {
        has_chosen(s, t, *kind, donor, lender)
    } else if let Filter::Not(filter) = filter {
        !lends(s, t, filter, donor, lender, words)
    } else if let Filter::All(filters) = filter {
        (filters.iter()).all(|f| lends(s, t, f, donor, lender, words))
    } else if let Filter::AnyOf(filters) = filter {
        (filters.iter()).any(|f| lends(s, t, f, donor, lender, words))
    } else {
        filter.matches(s, t, donor, s.controller(lender), words)
    }
}

/// Whether `donor` has the value of `kind` that `lender` chose (see CR 607.2d).
fn has_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: ChosenKind,
    donor: L::Slot,
    lender: L::Slot,
) -> bool {
    if kind == ChosenKind::CardName {
        return s.has_chosen_name(t, lender, donor);
    }
    s.chosen_of(lender, kind).is_some_and(|value| {
        if kind == ChosenKind::Parity {
            return value.is_parity_of(s.mana_value(t, donor));
        }
        let (types, colors) = (s.types(t, donor), s.colors(t, donor));
        value.is_of(t, types, colors, s.subtypes_now(t, donor))
    })
}

/// A permanent that lends on an ability it was lent itself, and the one that has the ability from
/// it in turn: the way an ability took from the object that has it of its own to the borrower,
/// the permanent nearest that object first.
#[derive(Clone, Copy)]
pub(super) struct Through<'a, L: Layout> {
    pub(super) slot: L::Slot,
    pub(super) next: Option<&'a Through<'a, L>>,
}

/// One ability that a row of the table of grants lends.
#[derive(Clone, Copy)]
pub(super) struct Loan<'a, L: Layout> {
    /// The object that has the ability other than by a loan.
    pub(super) donor: L::Slot,
    /// The ability as one of the donor's, or `None` for one that a card away from the
    /// battlefield prints.
    pub(super) has: Option<ObjectAbility>,
    /// The permanents the ability was lent to on its way to the borrower.
    pub(super) through: Option<&'a Through<'a, L>>,
    /// The card, face and place that print the ability.
    pub(super) lent: LentIdentity<L>,
    /// Which of the resolved effects that lend this card to these permanents it is, from 1
    /// ([`CardLoan::nth`]), or 0 for a loan of a static ability.
    pub(super) nth: usize,
    /// The permanent a resolved effect remembers as what gave its target the ability
    /// ([`LentOne::granter`]).
    pub(super) granter: Option<ObjectRef<L>>,
}

/// What a resolved effect lends ([`LayerChange::LendCard`]).
#[derive(Clone, Copy)]
pub(crate) struct CardLoan<L: Layout> {
    card: L::Card,
    of: L::Slot,
    which: Lends,
    one: Option<LentOne<L>>,
    /// Which of the effects that lend the same card to the same permanent it is, from 1 in the
    /// order they began. Each gives abilities of its own, with their own activation limits.
    nth: usize,
}

/// What is asked of each ability a row lends, in order, until it answers `Break`.
type Visit<'a, L> = &'a mut dyn FnMut(Loan<'_, L>) -> ControlFlow<()>;

impl<L: Layout> State<L> {
    /// What the resolved effect that wrote `row` lends, or `None` for any other row.
    #[cold]
    #[inline(never)]
    pub(crate) fn card_loan(&self, row: GrantRow<L>) -> Option<CardLoan<L>> {
        let GrantSource::Effect(index) = row.source else {
            return None;
        };
        let (_, on, change) = self.layer_effects().nth(index.into())?;
        let LayerChange::LendCard {
            card,
            of,
            which,
            one,
        } = change
        else {
            return None;
        };
        let earlier = (self.layer_effects().take(index.into()))
            .filter(|&(_, permanents, earlier)| permanents == on && earlier == change)
            .count();
        Some(CardLoan {
            card,
            of,
            which,
            one,
            nth: earlier + 1,
        })
    }

    /// Which abilities the lent row `row` gives.
    fn lends_in(&self, t: &GameTable, row: GrantRow<L>) -> Option<Lends> {
        if row.lender().is_some() {
            lent_spec(t, row).map(|spec| spec.which)
        } else {
            self.card_loan(row).map(|loan| loan.which)
        }
    }

    /// For a lent row whose effect lends mana abilities, the row that lends only those.
    pub fn mana_loans(&self, t: &GameTable, row: GrantRow<L>) -> Option<GrantRow<L>> {
        (row.is_lent() && self.lends_in(t, row)?.mana()).then(|| row.only_mana())
    }

    /// The card that `spell`, a spell a trigger names, is or was, even if it left the stack before
    /// the trigger resolved, when its slot may hold another card (see [CR 608.2h]): "if it's no
    /// longer in that zone ... the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub fn card_cast(&self, spell: ObjectRef<L>) -> Option<L::Card> {
        if self.is_current(spell) {
            Some(self.object(spell.slot).card)
        } else {
            self.departed_spell(spell).map(|row| row.copiable.card())
        }
    }

    /// The abilities lent by one row, indexed in `State::in_game_order` of the donors and
    /// then by each donor's face order. A live read covers rows that cannot be cached.
    #[inline]
    pub(super) fn lent_in_row(&self, t: &GameTable, row: usize, k: u8) -> Option<LentIdentity<L>> {
        if !self.is_derived_stale() {
            match self.grants.cached_lent(row, k) {
                CachedLent::Found(entry) => {
                    let (card, face, index) = entry.identity();
                    return Some((
                        card,
                        face,
                        FaceAbility::Own(index),
                        &t.def(card).face(face).abilities[index.index()],
                    ));
                }
                CachedLent::Exhausted => return None,
                CachedLent::Uncached => {}
            }
        }
        self.read_lent(t, row, k, |loan| loan.lent)
    }

    /// The text changes that the wording of the `k`th ability of the lent row at `row` is read
    /// with: those of the permanent whose own ability it is, or of the object that granted that
    /// permanent the ability (see CR 612.3), however many permanents lent it on. A card away
    /// from the battlefield is read as printed.
    #[cold]
    #[inline(never)]
    pub(super) fn lent_words(&self, t: &GameTable, row: u8, k: u8) -> Words {
        match self.read_lent(t, usize::from(row), k, |loan| (loan.donor, loan.has)) {
            Some((donor, Some(ability))) => self.ability_words(t, donor, ability),
            Some((_, None)) | None => Words::NONE,
        }
    }

    /// How often `ability`, which its card prints as `a`, can be activated: as `a` says, or only
    /// once each turn where the effect that lends it says so
    /// ([`Lends::ActivatedOnceEachTurn`]) and `a` allows more than one use in a turn. Another limit
    /// that `a` has is as strict: "only once" allows no second use in a turn, and an effect that lets
    /// an exhaust ability be activated again does so only if none was activated this turn (see CR
    /// 702.177b). A number of times that an amount gives may be zero, so that limit stays, and
    /// [`State::lent_once_each_turn`] says whether one use is the most beside it.
    #[inline]
    pub fn activation_limit(&self, t: &GameTable, ability: ObjectAbility, a: &Ability) -> Limit {
        let limit = a.limit();
        if matches!(
            limit,
            Limit::None | Limit::TwiceEachTurn | Limit::ThriceEachTurn
        ) && self.lent_once_each_turn(t, ability)
        {
            Limit::OnceEachTurn
        } else {
            limit
        }
    }

    /// Whether `ability` is one that an effect lends with "you may activate each of those abilities
    /// only once each turn" ([`Lends::ActivatedOnceEachTurn`]).
    #[inline]
    pub fn lent_once_each_turn(&self, t: &GameTable, ability: ObjectAbility) -> bool {
        matches!(ability, ObjectAbility::Lent(row, _) if self.row_lends_once(t, row))
    }

    /// Whether each ability that the row `row` of the table of grants lends can be activated only once
    /// each turn.
    #[cold]
    #[inline(never)]
    fn row_lends_once(&self, t: &GameTable, row: u8) -> bool {
        t.can(Capability::AbilityUsedThisTurn)
            && (self.grant_rows().get(usize::from(row)))
                .and_then(|&row| self.lends_in(t, row))
                .is_some_and(Lends::once_each_turn)
    }

    /// Which mana may be spent as though it were mana of any color to activate `ability`, if it is a
    /// lent ability whose lending effect says so ([`Lends::spending`]).
    #[inline]
    pub fn lent_spending(&self, t: &GameTable, ability: ObjectAbility) -> Option<LentSpending> {
        if let ObjectAbility::Lent(row, _) = ability
            && t.can(Capability::LentAnyColor)
        {
            self.grant_rows()
                .get(usize::from(row))
                .and_then(|&row| self.lends_in(t, row))
                .and_then(Lends::spending)
        } else {
            None
        }
    }

    /// What `read` makes of the `k`th ability that the lent row at `row` lends, if it lends so
    /// many.
    #[cold]
    #[inline(never)]
    pub(super) fn read_lent<T>(
        &self,
        t: &GameTable,
        row: usize,
        k: u8,
        read: impl Fn(Loan<'_, L>) -> T,
    ) -> Option<T> {
        let mut remaining = k;
        let mut found = None;
        self.walk_row_at(t, row, &mut |loan| {
            if remaining == 0 {
                found = Some(read(loan));
                return ControlFlow::Break(());
            }
            remaining -= 1;
            ControlFlow::Continue(())
        });
        found
    }

    /// Shows `visit` each ability that the row at `row` of the table of grants lends.
    fn walk_row_at(&self, t: &GameTable, row: usize, visit: Visit<'_, L>) {
        if let Some(&lending) = self.grant_rows().get(row) {
            // A list of donors with no room for one lends nothing.
            let _ = self.walk_row(t, lending, row, None, &Cell::default(), visit);
        }
    }

    /// Shows `visit` each ability that `row` lends. A permanent lends what it has once the
    /// effects before this one have applied, so of what it was lent, only what the rows before
    /// `end` lent it. The rows stand in the order their effects applied, which waits for the
    /// effects that an effect depends on (see [CR 613.8b]): "An effect dependent on one or more other
    /// effects waits to apply until just after all of those effects have been applied." So a
    /// chain of loans passes an ability all the way on. "If several dependent effects form a
    /// dependency loop, then this rule is ignored and the effects in the dependency loop are
    /// applied in timestamp order", so of two permanents that lend to each other, only the later
    /// has what the earlier was lent. Each step reads fewer rows, so every walk ends.
    ///
    /// `through` is the way from the owner of `row` to the borrower the walk began with. `barren`
    /// collects the rows found to lend nothing, which are not walked again: many permanents that
    /// lend to each other have a great many ways between them.
    ///
    /// [CR 613.8b]: https://yawgatog.com/resources/magic-rules/#R6138b
    fn walk_row(
        &self,
        t: &GameTable,
        row: GrantRow<L>,
        end: usize,
        through: Option<&Through<'_, L>>,
        barren: &Cell<L::AbilityMask>,
        visit: Visit<'_, L>,
    ) -> Result<ControlFlow<()>, Full> {
        let only_mana = row.lends_only_mana();
        let Some((lender, &Lent { from, which })) = row.lender().zip(lent_spec(t, row)) else {
            let Some(loan) = self.card_loan(row) else {
                return Ok(ControlFlow::Continue(()));
            };
            let mut lend = |lent| {
                visit(Loan {
                    donor: loan.of,
                    has: None,
                    through,
                    lent,
                    nth: loan.nth,
                    granter: loan.one.and_then(|one| one.granter),
                })
            };
            if let Some(LentOne {
                face,
                ability: index,
                ..
            }) = loan.one
            {
                let ability = t.def(loan.card).face(face).ability(index);
                return Ok(if gives(loan.which, only_mana, ability) {
                    lend((loan.card, face, index, ability))
                } else {
                    ControlFlow::Continue(())
                });
            }
            let lends = (loan.which, only_mana);
            let stopped = walk_face::<L, _>(t, (loan.card, FaceIx::FRONT), lends, &mut lend);
            return Ok(stopped.map_or(ControlFlow::Continue(()), ControlFlow::Break));
        };
        let donors = self.donors(t, lender, from);
        if !from.takes_from_permanents() {
            let stopped = self.walk_lent(t, donors, (which, only_mana), |donor, lent| {
                visit(Loan {
                    donor,
                    has: None,
                    through,
                    lent,
                    nth: 0,
                    granter: None,
                })
            })?;
            return Ok(stopped.map_or(ControlFlow::Continue(()), ControlFlow::Break));
        }
        for &donor in self.in_game_order(t, donors)?.as_slice() {
            // "All other planeswalkers": the lender is none of its own donors.
            if which == Lends::Loyalty && donor == lender {
                continue;
            }
            for (ability, a) in self.unlent_abilities(t, donor) {
                if gives(which, only_mana, a)
                    && let Some(lent) = self.printed_identity(t, donor, ability, a)
                    && visit(Loan {
                        donor,
                        has: Some(ability),
                        through,
                        lent,
                        nth: 0,
                        granter: None,
                    })
                    .is_break()
                {
                    return Ok(ControlFlow::Break(()));
                }
            }
            let step = Through {
                slot: donor,
                next: through,
            };
            for (k, lending) in self.lent_rows_before(donor, end) {
                if barren.get().has_row(k) {
                    continue;
                }
                let mut lends_any = false;
                let walked = self.walk_row(t, lending, k, Some(&step), barren, &mut |loan| {
                    lends_any = true;
                    if gives(which, only_mana, loan.lent.3)
                        && !self.lost_loan(donor, k, (loan.lent.0, loan.lent.1, loan.lent.2), end)
                    {
                        visit(loan)
                    } else {
                        ControlFlow::Continue(())
                    }
                })?;
                if walked.is_break() {
                    return Ok(walked);
                }
                if !lends_any && let Some(more) = barren.get().with_row(k) {
                    barren.set(more);
                }
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// The rows before `end` that lend abilities to the permanent in `slot`, with their places.
    fn lent_rows_before(
        &self,
        slot: L::Slot,
        end: usize,
    ) -> impl Iterator<Item = (usize, GrantRow<L>)> + '_ {
        let has = self.granted_to(slot);
        (self.grant_rows().iter().copied().enumerate())
            .take(end)
            .filter(move |&(k, row)| row.is_lent() && row.protection().is_none() && has.has_row(k))
    }

    /// The card, face and place that print `a`, the ability `ability` that the permanent in `donor`
    /// has other than by a loan.
    pub(super) fn printed_identity(
        &self,
        t: &GameTable,
        donor: L::Slot,
        ability: ObjectAbility,
        a: &'static Ability,
    ) -> Option<LentIdentity<L>> {
        match ability {
            ObjectAbility::Own(index) => {
                let (card, face) = self.definition(donor).record(t);
                Some((card, face, FaceAbility::Own(index), a))
            }
            ObjectAbility::Merged(..) => {
                let (card, face, index, a) = self.merged_ability(t, donor, ability)?;
                Some((card, face, FaceAbility::Own(index), a))
            }
            ObjectAbility::Granted(k) => {
                let grant = self.granted_ability(donor, k)?;
                let (face, index) = grant.printed(t);
                Some((grant.card, face, FaceAbility::Grant(index), a))
            }
            ObjectAbility::Lent(..) => unreachable!("a donor's loans are walked row by row"),
            ObjectAbility::CardGrant(_) => {
                unreachable!("only a card that is no permanent has one")
            }
        }
    }

    /// A hash of what `row`, a lending row not yet in the table, would lend if its effect applied
    /// now: the layers compare it before and after another effect applies, to find whether the
    /// row's effect depends on that one (see [CR 613.8a]).
    ///
    /// [CR 613.8a]: https://yawgatog.com/resources/magic-rules/#R6138a
    #[cold]
    #[inline(never)]
    pub(crate) fn lending_now(&self, t: &GameTable, row: GrantRow<L>) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        let end = self.grant_rows().len();
        let mut left = u8::MAX;
        let _ = self.walk_row(t, row, end, None, &Cell::default(), &mut |loan| {
            let (card, face, printed, _) = loan.lent;
            (loan.donor, card, face, printed.number()).hash(&mut h);
            loan.nth.hash(&mut h);
            let mut through = loan.through;
            while let Some(step) = through {
                step.slot.hash(&mut h);
                through = step.next;
            }
            // A row lends no more than the numbering of its abilities reaches.
            left -= 1;
            if left == 0 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        self.land_mana_kinds(t, row, end, &Cell::default())
            .hash(&mut h);
        h.finish()
    }

    /// Rebuilds the index after the layers. Types and unconditional filters on cards away
    /// from the battlefield can use it when no layer effect reaches those zones. The zone
    /// and memo mutators mark the layers dirty when a donor enters or leaves a pool, so this
    /// runs again before the index is read. Other filters can read inputs that change between
    /// refreshes and are evaluated by `read_lent`.
    #[inline(never)]
    pub(crate) fn index_lent_abilities(&mut self, t: &GameTable) {
        let mut spans: L::Queue<LentSpan, GRANTS> = Default::default();
        let mut lent: L::Queue<LentAbility<L>, CACHED_LENT> = Default::default();
        let reaches = self.reaches_elsewhere();
        let mut graveyards = None;
        for &row in self.grant_rows() {
            let start = lent.len();
            let span = (|| {
                if row.protection().is_some() {
                    return Some(LentSpan::new(start, start, false));
                }
                // A resolved effect is read as it is asked: its row names the card it lends, which
                // may itself be a card that lends from graveyards.
                let lender = row.lender()?;
                // A cached graveyard effect reads only the donors. Another copy of that
                // printed effect can use the same span without walking the card definition.
                if let Some((card, part, span)) = graveyards
                    && card == row.card
                    && part == row.grant
                {
                    return Some(span);
                }
                let spec = lent_spec(t, row)?;
                // What a permanent has changes with the layers, so it is read as it is asked. So is
                // the top card of a library, whose changes don't mark the layers stale.
                if spec.from.takes_from_permanents() || matches!(spec.from, LentFrom::LibraryTop(_))
                {
                    return None;
                }
                let (pool, filter) = self.lent_pool(t, lender, spec.from);
                let matching = if matches!(filter, Filter::Any) {
                    pool
                } else if let Filter::Types(types) = filter
                    && !reaches
                    && (pool & self.in_zone(Zone::Battlefield)).is_empty()
                {
                    // A type filter on a card away from the battlefield reads neither
                    // the lender's text nor its controller.
                    pool.filter(|slot| self.types(t, slot).intersects(types))
                } else {
                    return None;
                };
                let mut mana = false;
                let full = self
                    .walk_lent(
                        t,
                        matching,
                        (spec.which, row.lends_only_mana()),
                        |_, (card, face, index, ability)| {
                            let FaceAbility::Own(index) = index else {
                                return ControlFlow::Break(());
                            };
                            let Some(identity) = LentAbility::new(card, face, index) else {
                                return ControlFlow::Break(());
                            };
                            if lent.len() == LentSpan::MAX_END || lent.push(identity).is_err() {
                                return ControlFlow::Break(());
                            }
                            mana |= ability.kind() == AbilityKind::Mana;
                            ControlFlow::Continue(())
                        },
                    )
                    .ok()?;
                if full.is_some() {
                    return None;
                }
                let span = LentSpan::new(start, lent.len(), mana);
                if matches!(spec.from, LentFrom::Graveyards(_)) {
                    graveyards = Some((row.card, row.grant, span));
                }
                Some(span)
            })();
            if span.is_none() {
                while lent.len() > start {
                    lent.pop();
                }
            }
            // One span per grant row and the span queue has as many places as the grant table.
            spans.push_bounded(span.unwrap_or_default());
        }
        self.grants.spans = spans;
        self.grants.lent = lent;
    }

    /// The cards whose triggered abilities the row `row` of the table of grants lends: none for
    /// a row that grants an ability or lends only activated ones. The rules match each card's
    /// triggered abilities as abilities of the permanents that have the row.
    pub fn lends_triggers(&self, t: &GameTable, row: GrantRow<L>) -> Bitboard<L::Slot> {
        let Some((lender, spec)) = row.lender().zip(lent_spec(t, row)) else {
            return Bitboard::EMPTY;
        };
        if !spec.which.triggered() || row.lends_only_mana() {
            return Bitboard::EMPTY;
        }
        self.donors(t, lender, spec.from)
    }

    /// The mana abilities that the basic land types of the permanents which lend through row `k` give
    /// them (see [CR 305.6]): "An object with the land card type and a basic land type has the
    /// intrinsic ability “{T}: Add [mana symbol]”". No face lists them, so a permanent that
    /// borrows them gets them as an effect's basic land type gives them, by a keyword. `None` for
    /// a row that lends none.
    ///
    /// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
    #[cold]
    #[inline(never)]
    pub(crate) fn lent_land_mana(&self, t: &GameTable, k: usize) -> Option<Keywords> {
        let &row = self.grant_rows().get(k)?;
        let kinds = self.land_mana_kinds(t, row, k, &Cell::default());
        (kinds != 0).then(|| BasicLandTypes(kinds).mana())
    }

    /// The kinds of mana of the abilities [`State::lent_land_mana`] describes, those that the rows
    /// before `end` lent a donor among them ([`State::walk_row`]). `seen` collects the rows
    /// already read, which add nothing twice.
    fn land_mana_kinds(
        &self,
        t: &GameTable,
        row: GrantRow<L>,
        end: usize,
        seen: &Cell<L::AbilityMask>,
    ) -> u8 {
        let Some((lender, &Lent { from, which })) = row.lender().zip(lent_spec(t, row)) else {
            return 0;
        };
        if !from.takes_from_permanents() || !which.mana() {
            return 0;
        }
        self.donors(t, lender, from).fold(0, |kinds, donor| {
            let row = self.derived(donor);
            let printed = if { row.lost } == <L::AbilityMask as AbilityMask>::ALL {
                0
            } else {
                crate::table::land_mana(self.definition(donor).face(t), &self.words_of(donor))
            };
            let mut kinds = kinds | printed | { row.keywords }.intrinsic_mana();
            for (k, lending) in self.lent_rows_before(donor, end) {
                if !seen.get().has_row(k)
                    && let Some(more) = seen.get().with_row(k)
                {
                    seen.set(more);
                    kinds |= self.land_mana_kinds(t, lending, k, seen);
                }
            }
            kinds
        })
    }

    /// The objects a lending effect of `lender` takes abilities from now.
    fn donors(&self, t: &GameTable, lender: L::Slot, from: LentFrom) -> Bitboard<L::Slot> {
        let (pool, filter) = self.lent_pool(t, lender, from);
        let words = self.words_of(lender);
        if let LentFrom::Battlefield(_) = from {
            return pool.filter(|donor| lends(self, t, &filter, donor, lender, &words));
        }
        let you = self.controller(lender);
        pool.filter(|slot| filter.matches(self, t, slot, you, &words))
    }

    fn lent_pool(
        &self,
        t: &GameTable,
        lender: L::Slot,
        from: LentFrom,
    ) -> (Bitboard<L::Slot>, Filter) {
        match from {
            LentFrom::ExiledWithThis(filter) => {
                let source = self.object_ref(lender);
                let linked = self.exiled_by_abilities_of(source);
                let (card, _) = self.definition(lender).record(t);
                (self.referred_to(t, card, linked), filter)
            }
            LentFrom::Graveyards(filter) => (self.in_zone(Zone::Graveyard), filter),
            LentFrom::Exile(filter) => (self.in_zone(Zone::Exile), filter),
            // The phased-out permanents are "treated as though they don't exist" (see CR 702.26b).
            LentFrom::Battlefield(filter) => (self.battlefield().iter().copied().collect(), filter),
            LentFrom::ChosenPermanent => (self.chosen_as_entered(lender), Filter::Any),
            LentFrom::LastChosen => (
                self.linked(LinkKind::LastChosen, self.object_ref(lender)),
                Filter::Any,
            ),
            LentFrom::LibraryTop(filter) => (self.lending_top(self.controller(lender)), filter),
            LentFrom::DelvePayment => {
                unreachable!("the definition check refuses abilities lent by a delve payment")
            }
            LentFrom::RemovedFromDraft(_) => {
                unreachable!("the definition check refuses abilities lent by a draft's cards")
            }
            LentFrom::Carried => {
                unreachable!("the definition check refuses a carried card in a static ability")
            }
            LentFrom::Target(_) => unreachable!("a static ability has no target"),
        }
    }

    /// The top card of `player`'s library, if it can lend its abilities
    /// ([`LentFrom::LibraryTop`]): every player knows it, and no spell is being cast from that
    /// library (see CR 401.5).
    #[cold]
    #[inline(never)]
    fn lending_top(&self, player: Seat) -> Bitboard<L::Slot> {
        self.library_cards_from_top(player)
            .next()
            .filter(|&top| self.known_to_all(top) && !self.is_casting_from_library_of(player))
            .map_or(Bitboard::EMPTY, Bitboard::single)
    }

    /// Whether every player knows the card in `slot`.
    pub fn known_to_all(&self, slot: L::Slot) -> bool {
        (self.players().in_seat_order()).all(|player| self.knows(player, slot))
    }

    /// The spell being cast or the ability being activated, also while a mana ability activated to
    /// pay for it asks its player something.
    pub fn being_cast(&self) -> Option<&Casting<L>> {
        if let Pending::Casting(casting) = self.pending() {
            Some(casting)
        } else if let Pending::ManaAction(action) = self.pending()
            && let ManaActionStart::Casting(casting) = &action.start
        {
            Some(casting)
        } else {
            None
        }
    }

    /// Whether a spell is being cast from `player`'s library. That spell is on the stack, and the
    /// card that was under it is now on top.
    pub fn is_casting_from_library_of(&self, player: Seat) -> bool {
        // Players who share a library have the same top card.
        let top = |player| self.library_cards_from_top(player).next();
        self.being_cast().is_some_and(|casting| {
            casting.from == Zone::Library && top(casting.player) == top(player)
        })
    }

    fn walk_lent<B>(
        &self,
        t: &GameTable,
        matching: Bitboard<L::Slot>,
        (which, only_mana): (Lends, bool),
        mut visit: impl FnMut(L::Slot, LentIdentity<L>) -> ControlFlow<B>,
    ) -> Result<Option<B>, Full> {
        if matching.is_empty() {
            return Ok(None);
        }
        let ordered = self.in_game_order(t, matching)?;
        for &slot in ordered.as_slice() {
            let printed = self.definition(slot).record(t);
            let stopped = walk_face::<L, _>(t, printed, (which, only_mana), &mut |lent| {
                visit(slot, lent)
            });
            if stopped.is_some() {
                return Ok(stopped);
            }
        }
        Ok(None)
    }
}

/// Shows `visit` each ability printed on a face of a card that an effect which lends `which`
/// gives, in the order printed, until it answers `Break`.
fn walk_face<L: Layout, B>(
    t: &GameTable,
    (card, face): (L::Card, FaceIx),
    (which, only_mana): (Lends, bool),
    visit: &mut dyn FnMut(LentIdentity<L>) -> ControlFlow<B>,
) -> Option<B> {
    for (i, ability) in t.def(card).face(face).abilities.iter().enumerate() {
        if !gives(which, only_mana, ability) {
            continue;
        }
        let index = FaceAbility::own(u8::try_from(i).expect("abilities under 256"));
        if let ControlFlow::Break(value) = visit((card, face, index, ability)) {
            return Some(value);
        }
    }
    None
}
