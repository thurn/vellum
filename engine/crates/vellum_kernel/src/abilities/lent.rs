//! Resolves the abilities lent by a row of the grant table in game order.
//!
//! Implements: none. Indexes the donors of continuous effects that lend abilities.

use std::ops::ControlFlow;

use vellum_card::{
    Ability, AbilityKind, BasicLandTypes, FaceAbility, FaceIx, Filter, Keywords, Lends, Lent,
    LentFrom, Limit, Modification, ObjectAbility, Objects, Words, Zone,
};

use crate::bitboard::Bitboard;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::memos::AbilityKey;
use crate::memos::LinkKind;
use crate::object::{AbilityMask, CACHED_LENT, CachedLent, GrantRow, LentAbility, LentSpan};
use crate::pending::{Casting, ManaActionStart, Pending};
use crate::state::{GRANTS, State};
use crate::table::{Capability, GameTable};

/// The [`Lent`] that a lent row of the table of grants names, by its zero-based place among
/// the lending card's [`Modification::Lend`] parts across all faces.
pub(crate) fn lent_spec<L: Layout>(t: &GameTable, row: GrantRow<L>) -> Option<&'static Lent> {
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

/// Whether a lending effect gives `ability`, one of a donor's.
fn gives(which: Lends, ability: &Ability) -> bool {
    match ability.kind() {
        AbilityKind::Activated => {
            which.activated() && (which != Lends::NonloyaltyAnyColor || !ability.is_loyalty())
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
/// creature "has no name" (see CR 708.2a).
fn lends<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: &Filter,
    donor: L::Slot,
    lender: L::Slot,
    words: &Words,
) -> bool {
    if let Filter::SameNameAs(Objects::This) = filter {
        let name = s.permanent_name(t, donor);
        !name.is_empty() && s.has_name(t, lender, name)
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

impl<L: Layout> State<L> {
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
        self.read_lent(t, row, k).map(|(_, _, lent)| lent)
    }

    /// The donor of the `k`th ability of the lent row at `row`, that ability as an ability of the
    /// donor's, and the text changes its wording is read with: those of a permanent that lends an
    /// ability of its own, or of the object that granted it the ability (see CR 612.3). A card
    /// away from the battlefield is read as printed.
    #[cold]
    #[inline(never)]
    pub(super) fn lent_words(&self, t: &GameTable, row: u8, k: u8) -> Words {
        match self.read_lent(t, usize::from(row), k) {
            Some((donor, Some(ability), _)) => self.ability_words(t, donor, ability),
            Some((_, None, _)) | None => Words::NONE,
        }
    }

    /// The permanent that granted the donor of a lent ability that ability, if one did.
    #[cold]
    #[inline(never)]
    pub fn lent_grant(
        &self,
        t: &GameTable,
        ability: ObjectAbility,
    ) -> Option<crate::object::GrantRow<L>> {
        let ObjectAbility::Lent(row, k) = ability else {
            return None;
        };
        let (donor, Some(ObjectAbility::Granted(k)), _) = self.read_lent(t, usize::from(row), k)?
        else {
            return None;
        };
        self.granted_row(donor, k).map(|(_, row)| row)
    }

    /// How often `ability`, which its card prints as `a`, can be activated: as `a` says, or only
    /// once each turn where the effect that lends it says so
    /// ([`Lends::ActivatedOnceEachTurn`]) and `a` has no limit of its own. One that `a` has is as
    /// strict: "only once" allows no second use in a turn, and an effect that lets an exhaust
    /// ability be activated again does so only if none was activated this turn (see CR 702.177b).
    #[inline]
    pub fn activation_limit(&self, t: &GameTable, ability: ObjectAbility, a: &Ability) -> Limit {
        match ability {
            ObjectAbility::Lent(row, _) if a.limit() == Limit::None => self.lent_limit(t, row),
            ObjectAbility::Lent(..)
            | ObjectAbility::Own(_)
            | ObjectAbility::Granted(_)
            | ObjectAbility::Merged(..)
            | ObjectAbility::CardGrant(_) => a.limit(),
        }
    }

    /// The limit that the row `row` of the table of grants puts on each ability it lends.
    #[cold]
    #[inline(never)]
    fn lent_limit(&self, t: &GameTable, row: u8) -> Limit {
        let once = t.can(Capability::AbilityUsedThisTurn)
            && (self.grant_rows().get(usize::from(row)))
                .and_then(|&row| lent_spec(t, row))
                .is_some_and(|spec| spec.which.once_each_turn());
        if once {
            Limit::OnceEachTurn
        } else {
            Limit::None
        }
    }

    /// Whether `ability` is a lent ability whose lending effect lets mana be spent as though it
    /// were mana of any color to activate it ([`Lends::ActivatedAnyColor`]).
    #[inline]
    pub fn lent_any_color(&self, t: &GameTable, ability: ObjectAbility) -> bool {
        if let ObjectAbility::Lent(row, _) = ability
            && t.can(Capability::LentAnyColor)
        {
            self.grant_rows()
                .get(usize::from(row))
                .and_then(|&row| lent_spec(t, row))
                .is_some_and(|spec| spec.which.any_color())
        } else {
            false
        }
    }

    /// The key of `ability` of the object in `slot` for the memos that count its uses this turn
    /// or since the object came to be. A lent ability is named by its donor and by which of the
    /// donor's abilities it is, and not by its place among the abilities lent now, since donors
    /// come and go between two uses.
    #[inline]
    pub fn ability_key(&self, t: &GameTable, ability: ObjectAbility) -> AbilityKey<L> {
        if let ObjectAbility::Lent(row, k) = ability {
            self.lent_key(t, row, k)
        } else {
            AbilityKey::of(ability)
        }
    }

    #[cold]
    #[inline(never)]
    fn lent_key(&self, t: &GameTable, row: u8, k: u8) -> AbilityKey<L> {
        self.read_lent(t, usize::from(row), k).map_or_else(
            || AbilityKey::of(ObjectAbility::Lent(row, k)),
            |(donor, has, (_, _, printed, _))| {
                let of_card = || match printed {
                    FaceAbility::Own(i) => ObjectAbility::Own(i),
                    FaceAbility::Grant(_) => unreachable!("a card lends its own abilities"),
                };
                AbilityKey::lent_by(donor, has.unwrap_or_else(of_card))
            },
        )
    }

    #[cold]
    #[inline(never)]
    fn read_lent(
        &self,
        t: &GameTable,
        row: usize,
        k: u8,
    ) -> Option<(L::Slot, Option<ObjectAbility>, LentIdentity<L>)> {
        let row = *self.grant_rows().get(row)?;
        let lender = row.lender()?;
        let spec = lent_spec(t, row)?;
        let matching = self.donors(t, lender, spec.from);
        let mut remaining = usize::from(k);
        let mut nth = |found| {
            if remaining == 0 {
                return ControlFlow::Break(found);
            }
            remaining -= 1;
            ControlFlow::Continue(())
        };
        if matches!(
            spec.from,
            LentFrom::Battlefield(_) | LentFrom::ChosenPermanent
        ) {
            return self
                .walk_permanents(t, matching, spec.which, |donor, ability, lent| {
                    nth((donor, Some(ability), lent))
                })
                .ok()
                .flatten();
        }
        self.walk_lent(t, matching, spec.which, |donor, lent| {
            nth((donor, None, lent))
        })
        .ok()
        .flatten()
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
                // A cached graveyard effect reads only the donors. Another copy of that
                // printed effect can use the same span without walking the card definition.
                if let Some((card, part, span)) = graveyards
                    && card == row.card
                    && part == row.grant
                {
                    return Some(span);
                }
                let lender = row.lender()?;
                let spec = lent_spec(t, row)?;
                // What a permanent has changes with the layers, so it is read as it is asked. So is
                // the top card of a library, whose changes don't mark the layers stale.
                if matches!(
                    spec.from,
                    LentFrom::Battlefield(_) | LentFrom::ChosenPermanent | LentFrom::LibraryTop(_)
                ) {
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
                        spec.which,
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
        if !spec.which.triggered() {
            return Bitboard::EMPTY;
        }
        self.donors(t, lender, spec.from)
    }

    /// The mana abilities that the basic land types of the permanents which lend through `row` give
    /// them (see [CR 305.6]): "An object with the land card type and a basic land type has the
    /// intrinsic ability “{T}: Add [mana symbol]”". No face lists them, so a permanent that
    /// borrows them gets them as an effect's basic land type gives them, by a keyword. `None` for
    /// a row that lends no permanent's abilities, or none that make mana.
    ///
    /// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
    #[cold]
    #[inline(never)]
    pub(crate) fn lent_land_mana(&self, t: &GameTable, row: GrantRow<L>) -> Option<Keywords> {
        let lender = row.lender()?;
        let &Lent { from, which } = lent_spec(t, row)?;
        if !matches!(from, LentFrom::Battlefield(_) | LentFrom::ChosenPermanent) || !which.mana() {
            return None;
        }
        let kinds = self.donors(t, lender, from).fold(0, |kinds, donor| {
            let row = self.derived(donor);
            let printed = if { row.lost } == <L::AbilityMask as AbilityMask>::ALL {
                0
            } else {
                crate::table::land_mana(self.definition(donor).face(t), &self.words_of(donor))
            };
            kinds | printed | { row.keywords }.intrinsic_mana()
        });
        Some(BasicLandTypes(kinds).mana())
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
                let linked = self.linked(LinkKind::ExiledWith, source);
                let (card, _) = self.definition(lender).record(t);
                (self.referred_to(t, card, linked), filter)
            }
            LentFrom::Graveyards(filter) => (self.in_zone(Zone::Graveyard), filter),
            // The phased-out permanents are "treated as though they don't exist" (see CR 702.26b).
            LentFrom::Battlefield(filter) => (self.battlefield().iter().copied().collect(), filter),
            LentFrom::ChosenPermanent => (self.chosen_as_entered(lender), Filter::Any),
            LentFrom::LastChosen => (
                self.linked(LinkKind::LastChosen, self.object_ref(lender)),
                Filter::Any,
            ),
            LentFrom::LibraryTop(filter) => (self.lending_top(self.controller(lender)), filter),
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
        which: Lends,
        mut visit: impl FnMut(L::Slot, LentIdentity<L>) -> ControlFlow<B>,
    ) -> Result<Option<B>, Full> {
        if matching.is_empty() {
            return Ok(None);
        }
        let ordered = self.in_game_order(t, matching)?;
        for &slot in ordered.as_slice() {
            let (card, face) = self.definition(slot).record(t);
            for (i, ability) in t.def(card).face(face).abilities.iter().enumerate() {
                if !gives(which, ability) {
                    continue;
                }
                let index = FaceAbility::own(u8::try_from(i).expect("abilities under 256"));
                if let ControlFlow::Break(value) = visit(slot, (card, face, index, ability)) {
                    return Ok(Some(value));
                }
            }
        }
        Ok(None)
    }

    /// [`State::walk_lent`] of permanents, each with the abilities it has now
    /// ([`State::unlent_abilities`]) rather than those of its card.
    #[cold]
    #[inline(never)]
    fn walk_permanents<B>(
        &self,
        t: &GameTable,
        donors: Bitboard<L::Slot>,
        which: Lends,
        mut visit: impl FnMut(L::Slot, ObjectAbility, LentIdentity<L>) -> ControlFlow<B>,
    ) -> Result<Option<B>, Full> {
        for &donor in self.in_game_order(t, donors)?.as_slice() {
            let (card, face) = self.definition(donor).record(t);
            for (ability, a) in self.unlent_abilities(t, donor) {
                if !gives(which, a) {
                    continue;
                }
                let identity = match ability {
                    ObjectAbility::Own(index) => (card, face, FaceAbility::Own(index), a),
                    ObjectAbility::Merged(..) => {
                        let Some((card, face, index, a)) = self.merged_ability(t, donor, ability)
                        else {
                            continue;
                        };
                        (card, face, FaceAbility::Own(index), a)
                    }
                    ObjectAbility::Granted(k) => {
                        let Some(grant) = self.granted_ability(donor, k) else {
                            continue;
                        };
                        let (face, index) = grant.printed(t);
                        (grant.card, face, FaceAbility::Grant(index), a)
                    }
                    ObjectAbility::Lent(..) => {
                        unreachable!("a donor's lent abilities are left out")
                    }
                    ObjectAbility::CardGrant(_) => {
                        unreachable!("only a card that is no permanent has one")
                    }
                };
                if let ControlFlow::Break(value) = visit(donor, ability, identity) {
                    return Ok(Some(value));
                }
            }
        }
        Ok(None)
    }
}
