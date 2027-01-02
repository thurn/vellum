//! Which symbols of a spell's cost its caster may pay with other mana than they name: "mana of any
//! type can be spent to cast those spells" and "you may spend mana as though it were mana of any
//! color to cast Case spells" (see [CR 609.4b]): "this affects only how the player may pay a cost. It
//! doesn't change that cost, and it doesn't change what mana was actually spent to pay that cost."
//!
//! A permission to cast the card may say so of the spell, and a rule change may say so of some
//! spells wherever they are cast from. It is read of the card before it moves, and noted on the
//! spell as it begins to be cast ([`Spends::begin_on_spell`]).
//!
//! Implements: none. Applies to spells the rule that the payment of activation costs declares.
//!
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b

use vellum_card::mana::SymbolCount;
use vellum_card::{Colors, Governed, ManaColor};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::reference::Spell;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{color_for_life, exiled, payment_keywords};
use crate::card::{Face, FaceIx, Keywords, ManaCost};
use crate::continuous::rule_change::{self, SpendsToActivate};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::Paying;
use crate::state::{Continuous, CostChange, Duration, ObjectRef, RuleKind, SpendAs, State};
use crate::table::{Capability, GameTable};

/// What mana a player may spend on the symbols of a spell's cost, the least freedom first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Spends {
    /// The mana each symbol names.
    AsPrinted,
    /// Mana of the color `from`, too, as though it were mana of any of the colors in `to`.
    ColorAs { from: ManaColor, to: Colors },
    /// Colorless mana, too, as though it were mana of any color.
    Colorless,
    /// Mana from snow sources, too, as though it were mana of any color. What made the mana says
    /// whether it pays, so the symbols stay as they are and the payment reads this ([`Spends::note`]).
    SnowAnyColor,
    /// Mana as though it were mana of any color: only `{C}` still asks for its own mana.
    AnyColor,
    /// Mana of this color as though it were mana of any color, and other mana only as though it were
    /// colorless mana. It limits the permissions before it (see CR 101.2), and not the one after it, since
    /// colorless mana is of a type too.
    OnlyAs(ManaColor),
    /// Mana of any type on the symbols of the spell's mana cost alone, as an effect that serves one
    /// spell says ([`super::one_spell`]): these many by the place of their kind, and the hybrid ones
    /// with `hybrid`. The symbols of its additional costs stay.
    OwnAnyType { symbols: [u8; 6], hybrid: bool },
    /// Mana of any type, for `{C}` too.
    AnyType,
}

impl Spends {
    /// What a permission to cast the spell says.
    pub(super) const fn permitted(spends: SpendAs) -> Spends {
        match spends {
            SpendAs::Itself => Spends::AsPrinted,
            SpendAs::ColorlessAsAnyColor => Spends::Colorless,
            SpendAs::AnyType => Spends::AnyType,
            SpendAs::AnyColor => Spends::AnyColor,
        }
    }

    /// What the spell `object` on the stack was begun with. One test of the table while no card
    /// of the game changes this.
    #[inline]
    pub(crate) fn of_spell<L: Layout>(s: &State<L>, t: &GameTable, object: ObjectRef<L>) -> Spends {
        if !t.can_either(Capability::AnyTypeMana, Capability::CastsExiled) {
            Spends::AsPrinted
        } else if s.paid_with_any_type(object) {
            Spends::AnyType
        } else if let Some(own) = super::one_spell::of_spell(s, t, object) {
            own
        } else if let Some(color) = s.paid_only_as(object) {
            Spends::OnlyAs(color)
        } else if s.paid_with_any_color(object) {
            Spends::AnyColor
        } else if s.paid_with_snow_as_any_color(object) {
            Spends::SnowAnyColor
        } else if s.paid_with_colorless(object) {
            Spends::Colorless
        } else if let Some((from, to)) = s.paid_with_color_as(object) {
            Spends::ColorAs { from, to }
        } else {
            Spends::AsPrinted
        }
    }

    /// What the rule changes in force let `player` spend on the card in `slot`, cast as `face`
    /// ([`Governed::SpendAnyTypeToCast`], [`Governed::SpendAsAnyColorToCast`]), whatever zone or
    /// permission they cast it from.
    #[inline]
    pub(super) fn by_rule<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: &Face,
    ) -> Spends {
        if says_so(s, t, player, slot, face, RuleKind::SpendAnyTypeToCast) {
            return Spends::AnyType;
        }
        let anything = rule_change::spends_for_anything(s, t, player);
        if let SpendsToActivate::OnlyAs(color) = anything {
            Spends::OnlyAs(color)
        } else if anything == SpendsToActivate::AnyColor
            || says_so(s, t, player, slot, face, RuleKind::SpendAsAnyColorToCast)
        {
            Spends::AnyColor
        } else if let SpendsToActivate::ColorAs { from, to } = anything {
            Spends::ColorAs { from, to }
        } else {
            Spends::AsPrinted
        }
    }

    /// What a permanent that lets the card in `slot` be cast from exile says
    /// ([`exiled::permission_as`], for the spell of `face`), or an effect that lets it be cast from an
    /// opponent's library
    /// ([`super::legal::their_library::permission`]) or from a player's graveyard for one spell
    /// ([`super::graveyard::theirs::any_color`]).
    #[inline]
    fn from_exile<'a, L: Layout>(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: impl Fn() -> &'a Face,
    ) -> Spends {
        if super::legal::their_library::permission(s, t, player, slot) == Some(true)
            || super::graveyard::theirs::any_color(s, t, player, slot, &face)
        {
            return Spends::AnyColor;
        }
        match exiled::permission_as(s, t, player, slot, face) {
            Some(permission) if permission.any_mana => Spends::AnyType,
            Some(permission) if permission.any_color => Spends::AnyColor,
            Some(permission) if permission.snow_as_any_color => Spends::SnowAnyColor,
            Some(_) | None => Spends::AsPrinted,
        }
    }

    /// What the card in `slot`, about to be cast as `face`, begins as a spell with: as the
    /// permanent that lets it be cast from exile says, where it is cast under such a `standing`
    /// permission, or as a rule change says of such spells.
    #[inline]
    #[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
    pub(super) fn beginning<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: FaceIx,
        standing: bool,
    ) -> Spends {
        let exiled = if standing {
            Spends::from_exile(s, t, player, slot, || {
                s.copiable(slot).turned(t, face).face(t)
            })
        } else {
            Spends::AsPrinted
        };
        if exiled == Spends::AnyType {
            return exiled;
        }
        if t.rules_of(RuleKind::SpendAnyTypeToCast).is_empty()
            && t.rules_of(RuleKind::SpendAsAnyColorToCast).is_empty()
            && t.rules_of(RuleKind::SpendAsAnyColorForAnything).is_empty()
        {
            return exiled;
        }
        Spends::by_rule(s, t, player, slot, s.copiable(slot).turned(t, face).face(t)).max(exiled)
    }

    /// Notes this on `spell`, just put on the stack. It was read of the card, which the spell no
    /// longer is, so it was read before the card moved. `card` is the spell's.
    pub(super) fn begin_on_spell<L: Layout>(
        self,
        s: &mut State<L>,
        spell: Spell<L>,
        card: L::Card,
    ) -> Result<(), Full> {
        let change = match self {
            Spends::AsPrinted => return Ok(()),
            Spends::ColorAs { from, to } => CostChange::ColorAs { from, to },
            Spends::Colorless => CostChange::ColorlessAnyColor,
            Spends::SnowAnyColor => CostChange::SnowAnyColor,
            Spends::AnyColor => CostChange::AnyColor,
            Spends::OnlyAs(color) => CostChange::OnlyAs(color),
            Spends::AnyType => CostChange::AnyType,
            // Its caster has yet to choose it, as they pay.
            Spends::OwnAnyType { .. } => CostChange::AnyTypeOnce { used: false },
        };
        if !s.has_cost_change(spell.into(), change) {
            s.start_effect(card, Continuous::Cost(spell, change), Duration::Indefinite)?;
        }
        Ok(())
    }

    /// This, or what an effect that serves one spell lets the caster spend, if that is more.
    #[inline]
    pub(super) fn or_once(self, once: Option<Spends>) -> Spends {
        match once {
            Some(once) if self < Spends::AnyColor => once,
            Some(_) | None => self,
        }
    }

    /// `cost`, a total cost, as a player pays it who may spend this. A cost whose Phyrexian
    /// symbols are not yet chosen keeps them, to be paid with life or with mana (see CR 107.4f).
    /// So does every cost of a game where life may pay for the symbols of a color
    /// ([`color_for_life`]), until it has ([`left_as_paid`]).
    #[inline]
    pub(crate) fn on<L: Layout, S: SymbolCount>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        cost: ManaCost<u64, S>,
    ) -> ManaCost<u64, S> {
        if self == Spends::AsPrinted || cost.phyrexian() != 0 || color_for_life::possible(t) {
            return cost;
        }
        match self {
            Spends::AnyType => cost.as_any_type(),
            Spends::OwnAnyType { symbols, hybrid } => {
                let (more, left) = cost.with_own_symbols_of_any_type(symbols, hybrid);
                left.map_generic(|generic| generic.saturating_add(more))
            }
            Spends::ColorAs { from, to } => {
                rule_change::color_as::way_to_pay(s, t, player, cost, from, to, Paying::NOTHING)
            }
            Spends::Colorless => cost.paid_with_colorless(),
            Spends::OnlyAs(color) => cost.paid_only_as(color),
            Spends::AnyColor => {
                let (colored, left) = cost.in_any_color();
                left.map_generic(|generic| generic.saturating_add(colored))
            }
            Spends::AsPrinted | Spends::SnowAnyColor => cost,
        }
    }

    /// `paying`, a payment for a spell on which its caster may spend this.
    #[inline]
    pub(super) fn note<L: Layout>(self, t: &GameTable, paying: Paying<L>) -> Paying<L> {
        paying.spending_snow_as_any_color(t, self == Spends::SnowAnyColor)
    }

    /// [`Spends::note`] in place.
    #[inline]
    pub(super) fn note_in<L: Layout>(self, t: &GameTable, paying: &mut Paying<L>) {
        paying.set_snow_as_any_color(t, self == Spends::SnowAnyColor);
    }

    /// Whether [`Spends::on`] turns colored symbols into generic mana or into symbols of another
    /// color, which hides them from the
    /// creatures and cards that pay for the spell too ([`super::for_objects`]).
    pub(super) fn hides_symbols(self) -> bool {
        self.hides_only_colors()
            || matches!(
                self,
                Spends::AnyColor | Spends::AnyType | Spends::OwnAnyType { .. }
            )
    }

    /// Whether [`Spends::on`] turns colored symbols into symbols of other colors alone, so that the
    /// cost keeps its colored symbols.
    pub(super) fn hides_only_colors(self) -> bool {
        matches!(self, Spends::ColorAs { .. } | Spends::OnlyAs(_))
    }

    /// How many symbols of `cost` [`Spends::on`] turns into generic mana.
    pub(super) fn hidden<N, S: SymbolCount>(self, cost: ManaCost<N, S>) -> u64 {
        match self {
            Spends::AsPrinted
            | Spends::ColorAs { .. }
            | Spends::Colorless
            | Spends::SnowAnyColor
            | Spends::OnlyAs(_) => 0,
            Spends::AnyColor => cost.in_any_color().0,
            Spends::OwnAnyType { symbols, hybrid } => {
                cost.with_own_symbols_of_any_type(symbols, hybrid).0
            }
            // {S} is no type of mana, so it still asks for mana of a snow source.
            Spends::AnyType => {
                let snow = u64::from(cost.snow());
                cost.payment_symbols() - snow
            }
        }
    }

    /// [`Spends::on`] for a cost as `player` pays it, of the layout's own numbers, Phyrexian symbols
    /// and all. `paying` is the payment, asked for only where several costs would do.
    #[inline]
    pub(super) fn on_payment<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        cost: PaymentCost<L>,
        paying: impl FnOnce() -> Paying<L>,
    ) -> Result<PaymentCost<L>, Full> {
        let mut paying = Some(paying);
        self.on_payment_dyn(s, t, player, cost, &mut || {
            paying.take().expect("the payment is read once")()
        })
    }

    #[cold]
    #[inline(never)]
    fn on_payment_dyn<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        cost: PaymentCost<L>,
        paying: &mut dyn FnMut() -> Paying<L>,
    ) -> Result<PaymentCost<L>, Full> {
        let (symbols, left) = match self {
            Spends::AsPrinted | Spends::SnowAnyColor => return Ok(cost),
            // As for a total cost, one whose Phyrexian symbols are not yet chosen keeps them.
            Spends::ColorAs { .. } | Spends::Colorless | Spends::OnlyAs(_)
                if cost.phyrexian() != 0 =>
            {
                return Ok(cost);
            }
            Spends::ColorAs { from, to } => {
                let way = rule_change::color_as::way_to_pay;
                return Ok(way(s, t, player, cost, from, to, paying()));
            }
            Spends::Colorless => return Ok(cost.paid_with_colorless()),
            Spends::OnlyAs(color) => return Ok(cost.paid_only_as(color)),
            Spends::AnyColor => cost.in_any_color(),
            Spends::OwnAnyType { symbols, hybrid } => {
                cost.with_own_symbols_of_any_type(symbols, hybrid)
            }
            Spends::AnyType => (
                self.hidden(cost),
                L::Mana::from_printed(ManaCost::NONE.map_generic(|_| cost.generic))
                    .with_snow(cost.snow()),
            ),
        };
        let generic = cost.generic.to_u64().saturating_add(symbols);
        let generic = L::Mana::try_from_u64(generic).ok_or(Full::here())?;
        Ok(left.map_generic(|_| generic))
    }
}

/// Whether a rule change of `kind`, one of the two that let other mana be spent on spells, is in
/// force for `player` and about the card in `slot`, cast as `face`.
#[inline]
fn says_so<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    kind: RuleKind,
) -> bool {
    !t.rules_of(kind).is_empty() && in_force(s, t, player, slot, face, kind)
}

/// [`says_so`] in a game with such a rule change.
#[cold]
#[inline(never)]
fn in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    kind: RuleKind,
) -> bool {
    rule_change::permissions(s, t, player, kind)
        .iter()
        .any(|id| {
            let (Governed::SpendAnyTypeToCast(spells) | Governed::SpendAsAnyColorToCast(spells)) =
                t.rule(id).what
            else {
                unreachable!("a rule change of a kind that lets other mana be spent on spells");
            };
            rule_change::accepts_cast(s, t, player, slot, spells, face, 0)
        })
}

/// `cost`, the total cost for `player` to cast the card in `slot` as `face`, as they may pay it:
/// with mana of any type where a permanent that lets the card be cast from exile says so
/// ([`exiled::permission_as`]), or as a rule change says of such spells ([`Spends::by_rule`]). A
/// spell that objects may pay for keeps its symbols, which they read: `legal::permitted` then says
/// what mana pays. `once` is what an effect that serves one spell would let them spend
/// ([`super::one_spell::offered`]).
#[inline]
pub(super) fn as_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    cost: ManaCost<u64>,
    once: Option<Spends>,
) -> ManaCost<u64> {
    if !t.can_either(Capability::AnyTypeMana, Capability::CastsExiled)
        || cost.phyrexian() != 0
        || objects_pay(s, t, player, slot, face)
    {
        return cost;
    }
    (to_cast(s, t, player, slot, face).or_once(once)).on(s, t, player, cost)
}

/// Whether creatures, artifacts or cards in a graveyard may pay for the spell of `face` that
/// `player` would cast from `slot`.
#[inline]
fn objects_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    const KEYWORDS: Keywords =
        (Keywords::DELVE.union(Keywords::CONVOKE)).union(Keywords::IMPROVISE);
    t.can(Capability::PaysWithObjects)
        && payment_keywords::of(s, t, player, slot, face).intersects(KEYWORDS)
}

/// What `player` may spend to cast the card in `slot` as `face`, as [`as_paid`] says.
#[inline]
fn to_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Spends {
    let exiled = Spends::from_exile(s, t, player, slot, || face);
    if exiled == Spends::AnyType {
        exiled
    } else {
        Spends::by_rule(s, t, player, slot, face).max(exiled)
    }
}

/// [`as_paid`] in a game where life may pay for the symbols of a color, which has to see them:
/// `cost` is what is left of the total cost once life has.
#[inline]
pub(super) fn left_as_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    cost: PaymentCost<L>,
    once: Option<Spends>,
) -> PaymentCost<L> {
    if color_for_life::possible(t)
        && t.can_either(Capability::AnyTypeMana, Capability::CastsExiled)
        && cost.phyrexian() == 0
        && !objects_pay(s, t, player, slot, face)
    {
        let spends = to_cast(s, t, player, slot, face).or_once(once);
        (spends.on_payment(s, t, player, cost, || Paying::NOTHING)).unwrap_or(cost)
    } else {
        cost
    }
}
