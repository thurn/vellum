//! The abilities other objects grant a permanent: the rows of the state's table of grants and
//! the hash of the layer results' mask of them (architecture §9).
//!
//! Implements: none. Holds what the layers found granted.

use std::hash::Hash;

use vellum_card::{AbilityIx, FaceIx, GrantIx};

use super::{AbilityMask, Derived};
use crate::ids::CardId;
use crate::layout::{Layout, Queue, Small};
use crate::relayout::{Relayout, card, queue};
use crate::state::GRANTS;

/// The rows the layers assign to borrowers, with an optional index of the abilities of each
/// lending row. Positions compare and hash by the rows because the index can be rebuilt from
/// them and the rest of the state.
#[derive(Clone, Debug, Default)]
pub(crate) struct Grants<L: Layout> {
    pub(crate) rows: L::Queue<GrantRow<L>, GRANTS>,
    pub(crate) lent: L::Queue<LentAbility<L>, CACHED_LENT>,
    pub(crate) spans: L::Queue<LentSpan, GRANTS>,
    /// The rows that may change a borrower's mana abilities.
    pub(crate) mana: L::AbilityMask,
    /// Kinds of unconditional single mana that all mana grants produce, or zero when varied.
    pub(crate) fixed_kinds: u8,
    /// Whether all rows lend abilities, so the iterator can begin with the lent rows.
    pub(crate) only_lent: bool,
    /// Whether a row says that an ability was lost ([`GrantRow::is_loss`]).
    pub(crate) any_loss: bool,
}

/// Typical lending rows fit here. The cache does not limit how many abilities may be lent.
pub(crate) const CACHED_LENT: usize = 16;

impl Copy for Grants<Small> {}

impl<L: Layout> Relayout for Grants<L> {
    type In<M: Layout> = Grants<M>;

    fn relayout<M: Layout>(&self) -> Grants<M> {
        let mut result = Grants {
            rows: queue(self.rows.as_slice(), GrantRow::relayout),
            mana: M::AbilityMask::from_bits(self.mana.bits()),
            only_lent: self.only_lent,
            any_loss: self.any_loss,
            fixed_kinds: self.fixed_kinds,
            ..Grants::default()
        };
        // A shrink may fit the grants but have less room for their index. In that case the
        // queries can read the donors from the zones until the next refresh.
        if self.lent.len() <= M::Queue::<LentAbility<M>, CACHED_LENT>::CAPACITY
            && self.spans.len() <= M::Queue::<LentSpan, GRANTS>::CAPACITY
        {
            result.lent = queue(self.lent.as_slice(), |&a| LentAbility {
                card: card(a.card),
                face_ability: a.face_ability,
            });
            result.spans = queue(self.spans.as_slice(), |&span| span);
        }
        result
    }
}

impl<L: Layout> PartialEq for Grants<L> {
    fn eq(&self, other: &Self) -> bool {
        self.rows == other.rows
    }
}

impl<L: Layout> Eq for Grants<L> {}

impl<L: Layout> Grants<L> {
    /// The ability at `k` of a lending row, if the row has a cached result.
    #[inline]
    pub(crate) fn cached_lent(&self, row: usize, k: u8) -> CachedLent<L> {
        let Some(span) = self.spans.as_slice().get(row) else {
            return CachedLent::Uncached;
        };
        let end = span.end & !LentSpan::MANA;
        if end == LentSpan::UNCACHED {
            return CachedLent::Uncached;
        }
        let at = usize::from(span.start) + usize::from(k);
        if at < usize::from(end) {
            CachedLent::Found(self.lent.as_slice()[at])
        } else {
            CachedLent::Exhausted
        }
    }

    #[inline]
    pub(crate) fn lent_may_make_mana(&self, row: usize) -> bool {
        self.spans
            .as_slice()
            .get(row)
            .is_none_or(|span| span.end & LentSpan::MANA != 0)
    }
}

pub(crate) enum CachedLent<L: Layout> {
    Uncached,
    Exhausted,
    Found(LentAbility<L>),
}

/// A cached ability printed on a donor's face, in the order a lending effect grants it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LentAbility<L: Layout> {
    card: L::Card,
    /// Two bits for the face and six for the ability's index within it.
    face_ability: u8,
}

const _: () = assert!(size_of::<LentAbility<Small>>() == 2);

impl<L: Layout> LentAbility<L> {
    pub(crate) fn new(card: L::Card, face: FaceIx, index: AbilityIx) -> Option<Self> {
        let face = match face {
            FaceIx::FRONT => 0,
            FaceIx::BACK => 1,
            FaceIx::FUSED => 2,
            FaceIx::DOWN => 3,
            _ => return None,
        };
        // Other faces and ability indices can still be read directly from the donor.
        (index.get() < 64).then_some(Self {
            card,
            face_ability: (face << 6) | index.get(),
        })
    }

    #[inline]
    pub(crate) fn identity(self) -> (L::Card, FaceIx, AbilityIx) {
        let faces = [FaceIx::FRONT, FaceIx::BACK, FaceIx::FUSED, FaceIx::DOWN];
        let face = faces[usize::from(self.face_ability >> 6)];
        let index = AbilityIx::new(self.face_ability & 0x3f);
        (self.card, face, index)
    }
}

impl<L: Layout> Default for LentAbility<L> {
    fn default() -> Self {
        Self {
            card: L::Card::FIRST,
            face_ability: 0,
        }
    }
}

/// Where one row's abilities lie in [`Grants::lent`]. The high bit tracks whether the row
/// may grant mana. An uncached row always may.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LentSpan {
    start: u8,
    end: u8,
}

impl LentSpan {
    const MANA: u8 = 0x80;
    const UNCACHED: u8 = 0x7f;
    pub(crate) const MAX_END: usize = Self::UNCACHED as usize - 1;

    pub(crate) fn new(start: usize, end: usize, mana: bool) -> Self {
        debug_assert!(start <= end && end <= Self::MAX_END);
        Self {
            start: u8::try_from(start).expect("a cached start fits in u8"),
            end: u8::try_from(end).expect("a cached end fits in u8")
                | if mana { Self::MANA } else { 0 },
        }
    }
}

impl Default for LentSpan {
    fn default() -> Self {
        Self {
            start: 0,
            end: Self::UNCACHED | Self::MANA,
        }
    }
}

/// An ability one card grants to other objects: the card's game index and the index into its
/// [`vellum_card::Face::grants`] across all faces in order (§9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GrantRef<L: Layout = Small> {
    pub card: L::Card,
    pub grant: GrantIx,
}

impl<L: Layout> GrantRef<L> {
    /// Store the grant's place across the card's faces so two faces can both
    /// grant ability zero without enlarging a row. The high bit marks lent rows.
    pub fn on_face(
        t: &crate::table::GameTable,
        card: L::Card,
        face: FaceIx,
        grant: GrantIx,
    ) -> Self {
        let def = t.def(card);
        debug_assert!(grant.index() < def.face(face).grants.len());
        let preceding: usize = def.faces[..usize::from(face.get())]
            .iter()
            .map(|f| f.grants.len())
            .sum();
        let index = preceding + grant.index();
        assert!(index < usize::from(LENT_BIT), "at most 128 grants per card");
        Self {
            card,
            grant: GrantIx::new(u8::try_from(index).expect("seven bits")),
        }
    }

    /// Synthetic grant ref for [`vellum_card::GRANTED_ENCORE_FOR_MANA_VALUE`].
    #[inline]
    pub const fn encore_for_mana_value(card: L::Card) -> Self {
        Self {
            card,
            grant: vellum_card::GRANTED_ENCORE_IX,
        }
    }

    /// The face that printed the grant and its index on that face.
    #[inline]
    pub fn printed(self, t: &crate::table::GameTable) -> (FaceIx, GrantIx) {
        if self.grant == vellum_card::GRANTED_ENCORE_IX {
            return (FaceIx::FRONT, self.grant);
        }
        if self.grant.index() < t.def(self.card).front().grants.len() {
            return (FaceIx::FRONT, self.grant);
        }
        self.printed_past_front(t)
    }

    /// [`GrantRef::printed`] for a grant that the front face does not print.
    #[cold]
    #[inline(never)]
    fn printed_past_front(self, t: &crate::table::GameTable) -> (FaceIx, GrantIx) {
        let def = t.def(self.card);
        let mut index = self.grant.index();
        for face in def.face_ixs() {
            let count = def.face(face).grants.len();
            if index < count {
                return (
                    face,
                    GrantIx::new(u8::try_from(index).expect("a grant index")),
                );
            }
            index -= count;
        }
        unreachable!("the card has the grant named by its row")
    }

    /// The ability printed on the face that supplied the grant.
    #[inline]
    pub fn ability(self, t: &crate::table::GameTable) -> &'static vellum_card::Ability {
        if self.grant == vellum_card::GRANTED_ENCORE_IX {
            return &vellum_card::GRANTED_ENCORE_FOR_MANA_VALUE;
        }
        // Nearly every grant is printed on a front face.
        if let Some(ability) = t.def(self.card).front().grants.get(self.grant.index()) {
            return ability;
        }
        let (face, grant) = self.printed_past_front(t);
        &t.def(self.card).face(face).grants[grant.index()]
    }
}

/// One row of the state's table of grants ([`crate::state::State::grant_rows`]): one effect
/// in effect that grants an ability, which the layers wrote as its layer 6 change applied. The
/// permanents it grants the ability to have its bit in their [`Derived::granted`]. Two
/// permanents whose static abilities grant the same ability are two rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GrantRow<L: Layout = Small> {
    /// The game index of the card the ability is printed on.
    pub card: L::Card,
    /// The index of the ability across its card's faces in [`vellum_card::Face::grants`].
    pub grant: GrantIx,
    /// Where the effect that grants it comes from.
    pub source: GrantSource<L>,
}

/// Bit in [`GrantRow::grant`] that marks a row as lending abilities from other cards
/// ([`vellum_card::Modification::Lend`]) rather than granting one from [`vellum_card::Face::grants`].
const LENT_BIT: u8 = 0x80;

/// Bit beside [`LENT_BIT`] that marks a row that lends no ability and gives the protection with
/// the place in the bits below ([`GrantRow::protection`]). Every reader of lent rows finds no
/// lending part with so high a place, so it finds nothing to lend.
const PROTECTION_BIT: u8 = 0x40;

/// Bit beside [`LENT_BIT`], with no [`PROTECTION_BIT`], that marks a row that lends only the mana
/// abilities of those its lending part gives: the permanent lost the others after it was lent them.
const MANA_BIT: u8 = 0x20;

/// The place, beside [`LENT_BIT`] in a row of a resolved effect, that marks a row that lends nothing
/// and says which ability the permanents with it lost ([`GrantRow::is_loss`]). A row of a resolved
/// effect that lends has place zero.
const LOSS: u8 = 1;

impl<L: Layout> GrantRow<L> {
    /// A row for a resolved effect by which a permanent lost one ability that no bit of its own
    /// stands for ([`crate::effects::LayerChange::LoseThisAbility`]), which says itself which one.
    /// `card` prints that ability.
    pub fn loss(card: L::Card, source: GrantSource<L>) -> Self {
        debug_assert!(matches!(source, GrantSource::Effect(_)));
        GrantRow {
            card,
            grant: GrantIx::new(LENT_BIT | LOSS),
            source,
        }
    }

    /// Whether the row lends nothing and says which ability was lost ([`GrantRow::loss`]).
    #[inline]
    pub fn is_loss(self) -> bool {
        self.grant.get() == LENT_BIT | LOSS && matches!(self.source, GrantSource::Effect(_))
    }

    /// A row for an effect of `source`, printed on `card`, that gives the protection at `place`
    /// among those that static abilities of the card give ([`crate::protection::row`]).
    #[inline]
    pub(crate) fn protecting(card: L::Card, place: u8, source: GrantSource<L>) -> Self {
        assert!(place < PROTECTION_BIT, "at most 64 protections per card");
        GrantRow {
            card,
            grant: GrantIx::new(LENT_BIT | PROTECTION_BIT | place),
            source,
        }
    }

    /// The place of the protection the row gives on its card, if it gives one: zero for a stored
    /// effect, which says itself what it gives ([`crate::effects::LayerChange::Protect`]).
    #[inline]
    pub fn protection(self) -> Option<u8> {
        let marks = LENT_BIT | PROTECTION_BIT;
        (self.grant.get() & marks == marks).then_some(self.grant.get() & !marks)
    }

    /// A row for a static ability of `lender`, printed on `card`, that lends abilities from
    /// other cards: `lent_ix` is its zero-based place among `card`'s [`vellum_card::Modification::Lend`]
    /// parts across all faces.
    #[inline]
    pub fn lent(card: L::Card, lender: L::Slot, lent_ix: u8) -> Self {
        debug_assert!(lent_ix < MANA_BIT, "at most 32 lending parts per card");
        GrantRow {
            card,
            grant: GrantIx::new(LENT_BIT | lent_ix),
            source: GrantSource::Permanent(lender),
        }
    }

    /// A row for a resolved effect that lends abilities of `card`
    /// ([`crate::effects::LayerChange::LendCard`]), which says itself which ones.
    #[inline]
    pub fn lent_by_effect(card: L::Card, source: GrantSource<L>) -> Self {
        debug_assert!(matches!(source, GrantSource::Effect(_)));
        GrantRow {
            card,
            grant: GrantIx::new(LENT_BIT),
            source,
        }
    }

    /// Whether this row lends abilities from other cards ([`vellum_card::Modification::Lend`])
    /// rather than granting one from [`vellum_card::Face::grants`]. A row that gives protection
    /// ([`GrantRow::protection`]) is one that lends nothing.
    #[inline]
    pub fn is_lent(self) -> bool {
        self.grant.get() & LENT_BIT != 0
    }

    /// For a lent row, the zero-based place of its [`vellum_card::Modification::Lend`] part
    /// among `self.card`'s faces.
    #[inline]
    pub fn lent_index(self) -> Option<usize> {
        self.is_lent()
            .then(|| usize::from(self.grant.get() & !(LENT_BIT | MANA_BIT)))
    }

    /// Whether this row lends only mana abilities ([`GrantRow::only_mana`]).
    #[inline]
    pub(crate) fn lends_only_mana(self) -> bool {
        self.grant.get() & (LENT_BIT | PROTECTION_BIT | MANA_BIT) == LENT_BIT | MANA_BIT
    }

    /// The row that lends only the mana abilities of those this lent row does
    /// ([`crate::State::mana_loans`]).
    #[inline]
    pub(crate) fn only_mana(self) -> Self {
        GrantRow {
            grant: GrantIx::new(self.grant.get() | MANA_BIT),
            ..self
        }
    }

    /// For a lent row, the permanent whose static ability lends the abilities, or none where a
    /// resolved effect does ([`GrantRow::lent_by_effect`]).
    #[inline]
    pub fn lender(self) -> Option<L::Slot> {
        match self.source {
            GrantSource::Permanent(slot) if self.is_lent() => Some(slot),
            GrantSource::Permanent(_)
            | GrantSource::Effect(_)
            | GrantSource::Counter
            | GrantSource::Sticker(_) => None,
        }
    }

    /// The ability the row grants, if it is a normal grant and not a lent row.
    #[inline]
    pub fn as_grant_ref(self) -> Option<GrantRef<L>> {
        (!self.is_lent()).then_some(GrantRef {
            card: self.card,
            grant: self.grant,
        })
    }

    /// The ability the row grants.
    #[inline]
    pub fn grant_ref(self) -> GrantRef<L> {
        debug_assert!(!self.is_lent(), "lent row has no GrantRef");
        GrantRef {
            card: self.card,
            grant: self.grant,
        }
    }

    /// The granted ability printed on its granting card, or `None` for a lent row.
    #[inline]
    pub fn ability(self, t: &crate::table::GameTable) -> Option<&'static vellum_card::Ability> {
        let grant = self.as_grant_ref()?;
        Some(grant.ability(t))
    }
}

const _: () = assert!(size_of::<GrantRow<Small>>() == 4);

/// Filler for the table's unused places.
impl<L: Layout> Default for GrantRow<L> {
    fn default() -> Self {
        GrantRow {
            card: L::Card::FIRST,
            grant: GrantIx::new(0),
            source: GrantSource::Effect(L::Index::default()),
        }
    }
}

/// Where the effect of a [`GrantRow`] comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GrantSource<L: Layout = Small> {
    /// A static ability of the permanent in this slot, or an exception of the copy effect
    /// that made its copiable values. An emblem's static ability names the emblem's slot in the
    /// command zone.
    Permanent(L::Slot),
    /// The zero-based index of a resolved effect from [`crate::state::State::layer_effects`].
    Effect(L::Index),
    /// Counters whose keyword is a triggered ability
    /// ([`vellum_card::CounterKind::grants_ability`]). Every permanent with one has the bit of
    /// the same row, so a game with many of them does not fill the table.
    Counter,
    /// An ability sticker on the permanent (see CR 123.7), by its zero-based place among the
    /// state's sticker effects ([`crate::State::sticker_timestamp`]).
    Sticker(L::Index),
}

impl<L: Layout> Grants<L> {
    /// Classifies mana grants once after the last layer pass.
    pub(crate) fn summarize_mana(&mut self, t: &crate::table::GameTable) {
        use crate::table::{
            has_dynamic_kinds, is_consumed, is_granted_with_life_price, is_granted_with_mana_price,
            is_restricted_grant, is_simple,
        };

        let mut rows = 0;
        let mut common = None;
        let mut only_lent = !self.rows.is_empty();
        for (i, &row) in self.rows.iter().enumerate() {
            let lent = row.is_lent();
            only_lent &= lent;
            let kinds = if lent {
                if !self.lent_may_make_mana(i) {
                    continue;
                }
                0
            } else {
                let a = row.ability(t).expect("a normal grant");
                if is_simple(a) {
                    let makes = a.produces();
                    if a.only_if_you_control().is_none()
                        && makes.amount == 1
                        && !has_dynamic_kinds(a)
                    {
                        makes.colors
                    } else {
                        0
                    }
                } else if is_consumed(a)
                    || is_granted_with_mana_price(a)
                    || is_granted_with_life_price(a)
                    || is_restricted_grant(a)
                {
                    0
                } else {
                    continue;
                }
            };
            rows |= 1 << i;
            common = Some(match common {
                None => kinds,
                Some(previous) if previous == kinds => kinds,
                Some(_) => 0,
            });
        }
        self.mana = L::AbilityMask::from_bits(rows);
        self.fixed_kinds = common.unwrap_or(0);
        self.only_lent = only_lent;
    }
}

/// The fields in order, as a derived `Hash` would, but that a permanent granted nothing
/// hashes its grants as the four empty slots they replaced did, so that a game with no
/// grant keeps the hash the benchmark pins. A permanent granted something hashes its mask,
/// and the state hashes the rows it names ([`crate::state::State`]'s `Hash`).
impl<L: Layout> Hash for Derived<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let Derived {
            power,
            toughness,
            types,
            supertypes,
            colors,
            controller,
            protection,
            keywords,
            subtypes,
            granted,
            lost,
        } = *self;
        power.hash(h);
        toughness.hash(h);
        types.hash(h);
        supertypes.hash(h);
        colors.hash(h);
        controller.hash(h);
        protection.hash(h);
        keywords.hash(h);
        subtypes.hash(h);
        if granted.is_empty() {
            [None::<GrantRef<L>>; 4].hash(h);
        } else {
            granted.bits().hash(h);
        }
        lost.hash(h);
    }
}
