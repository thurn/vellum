//! What it costs a payment to activate the mana abilities of artifacts while "The first activated
//! ability of an artifact you activate each turn costs {2} less to activate."
//! ([`vellum_card::CostedAbilities::FirstEachTurn`]) applies to one of them. The reduction is
//! part of the ability's total cost (see CR 601.2f), so the first has to be activated for the lower
//! price and every later one for its own.
//!
//! A mana ability whose price is lowered is planned as two activations, [`FirstUse::First`] and
//! [`FirstUse::Later`], and [`Firsts`] says which of them may come next. Where each price lowered
//! is then {0}, as "{1}, {T}: Add {U}{B}." is, nothing has to be activated before the first, so the
//! artifacts that only tap for mana stay in the classes of [`super::sources`], and a plan makes the
//! first before it taps them. Where one still takes mana ([`FirstPrices::ordered`]), no artifact
//! may make that mana, so each artifact is planned in sequence, as [`FirstUse::Plain`].
//!
//! Implements: none. Finds which price an activation planned by `mana::rich` has.

use vellum_card::{AbilityKind, CostAction, INTRINSIC_MANA, ManaCost, Span, Types};
use vellum_kernel::Number as _;
use vellum_kernel::trackers::Count;

use super::remembered::Paying;
use super::sources::controlled;
use crate::continuous::ability_cost::{Begins, reduced_mana_at};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::profile::Payment;
use crate::state::{Derived, State};
use crate::table::{GameTable, announces_x};

/// Whether a card of the game asks which activated ability of an artifact is the first of a turn.
#[inline]
pub(super) fn reads_first(t: &GameTable) -> bool {
    t.tally_place(Count::ArtifactActivations, Span::ThisTurn)
        .is_some()
}

/// What an activation is among those of artifacts this turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum FirstUse {
    /// Its place among them does not matter, or it is of no artifact.
    #[default]
    None,
    /// Of an artifact, with one price whether it is the first or not. `conditional` is whether it
    /// has an "Activate only if" condition.
    Plain { conditional: bool },
    /// The first, for a lower price. `sacrifices` is whether a permanent is sacrificed before it is
    /// done, for its cost or the mana of its price, so that a condition may no longer hold.
    First { sacrifices: bool },
    /// The same ability after another of an artifact, for its own price.
    Later { conditional: bool },
}

impl FirstUse {
    pub(super) fn is_first(self) -> bool {
        matches!(self, FirstUse::First { .. })
    }

    pub(super) fn is_later(self) -> bool {
        matches!(self, FirstUse::Later { .. })
    }

    pub(super) fn is_plain(self) -> bool {
        matches!(self, FirstUse::Plain { .. })
    }
}

/// Which activations of artifacts a payment may make next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Firsts {
    /// The first of the turn was activated, or none costs less for being it.
    #[default]
    Settled,
    /// The next one is the first.
    Open,
    /// The first was activated, and a permanent was sacrificed for it. The conditions of the other
    /// mana abilities were read before that, so a payment makes none that has one.
    Sacrificed,
}

impl Firsts {
    /// What is left after an activation that is `first`, `None` where it can't be made now.
    pub(super) fn after(self, first: FirstUse) -> Option<Firsts> {
        match (self, first) {
            (_, FirstUse::None) => Some(self),
            (Firsts::Open, FirstUse::First { sacrifices: true }) => Some(Firsts::Sacrificed),
            (Firsts::Open, FirstUse::First { .. } | FirstUse::Plain { .. }) => {
                Some(Firsts::Settled)
            }
            (Firsts::Open, FirstUse::Later { .. }) | (_, FirstUse::First { .. }) => None,
            (Firsts::Settled, _) => Some(Firsts::Settled),
            (
                Firsts::Sacrificed,
                FirstUse::Plain { conditional } | FirstUse::Later { conditional },
            ) => (!conditional).then_some(self),
        }
    }

    /// Whether an activation that is `first` can be made now.
    pub(super) fn allows(self, first: FirstUse) -> bool {
        self.after(first).is_some()
    }
}

/// The prices of an activation, each with what it then is among those of artifacts.
pub(super) type Prices = [Option<(ManaCost, FirstUse)>; 2];

/// Whether a payment may activate the first ability of an artifact this turn for less.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct FirstPrices {
    live: bool,
    /// Whether the order of every artifact's activation matters, not only which is the first.
    ordered: bool,
}

impl FirstPrices {
    pub(super) const NONE: FirstPrices = FirstPrices {
        live: false,
        ordered: false,
    };

    /// Those of a payment by `player` of what `paying` is for. One load of the table in a game
    /// with no card about the first.
    #[inline]
    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        paying: Paying<L>,
    ) -> Self {
        if reads_first(t) && !paying.begins_artifact {
            Self::find(s, t, player)
        } else {
            Self::NONE
        }
    }

    #[cold]
    #[inline(never)]
    fn find<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Self {
        let before = s.counted(t, Count::ArtifactActivations, Span::ThisTurn, player);
        let mut found = Self::NONE;
        if before.to_i64() != 0 {
            return found;
        }
        let (mut sacrifices, mut conditional) = (false, false);
        for (slot, d) in controlled(s, player) {
            if !d.types.intersects(Types::ARTIFACT) {
                continue;
            }
            let tapped = s.object(slot).is_tapped();
            let intrinsic = (s.intrinsic_mana(t, slot) != 0).then_some(&INTRINSIC_MANA[0]);
            for a in (s.abilities(t, slot).map(|(_, a)| a)).chain(intrinsic) {
                if a.kind() != AbilityKind::Mana || (tapped && a.cost().does(CostAction::Tap)) {
                    continue;
                }
                conditional |= a.condition().is_some();
                // An X of 2 or less may cost nothing where a larger one costs mana.
                let x = if announces_x(a) { 100 } else { 0 };
                let price = |begins| reduced_mana_at(s, t, player, slot, a, x, begins);
                let first = price(Begins::Now);
                if first != price(Begins::Later) {
                    found.live = true;
                    found.ordered |= !first.is_zero();
                    sacrifices |= a.consumes_permanent();
                }
            }
        }
        // A player who taps each source by hand may tap an artifact before the first that costs
        // less, and is offered only what leaves the rest payable.
        let by_hand = s.profile().payment == Payment::Manual;
        found.ordered = found.live && (found.ordered || by_hand || (sacrifices && conditional));
        found
    }

    #[inline]
    pub(super) fn is_live(self) -> bool {
        self.live
    }

    /// Whether the permanent whose derived characteristics are `d` is planned in sequence for being
    /// an artifact.
    #[inline]
    pub(super) fn plans<L: Layout>(self, d: &Derived<L>) -> bool {
        self.ordered && d.types.intersects(Types::ARTIFACT)
    }

    /// The prices of a mana ability of the permanent in `slot`, which has a condition if
    /// `conditional`: what `price` says it costs.
    pub(super) fn prices<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        conditional: bool,
        price: &dyn Fn(Begins) -> ManaCost,
    ) -> Prices {
        let later = price(Begins::Later);
        if !self.live || !s.types(t, slot).intersects(Types::ARTIFACT) {
            return [Some((later, FirstUse::None)), None];
        }
        let first = price(Begins::Now);
        if first != later {
            return [
                Some((first, FirstUse::First { sacrifices: false })),
                Some((later, FirstUse::Later { conditional })),
            ];
        }
        let place = if self.ordered {
            FirstUse::Plain { conditional }
        } else {
            FirstUse::None
        };
        [Some((later, place)), None]
    }
}

/// Puts the activation of `order` that is the first of an artifact this turn before the others, each
/// as `read` says it: its use, whether it has a condition and whether it sacrifices its source.
/// Where the first sacrifices its source, a source with a condition that is no artifact goes
/// before it, while the condition holds.
pub(super) fn put_first<T>(order: &mut [T], read: impl Fn(&T) -> (FirstUse, bool, bool)) {
    let Some(at) = order.iter().position(|op| read(op).0.is_first()) else {
        return;
    };
    let sacrifices = read(&order[at]).2;
    order.sort_by_key(|op| {
        let (first, conditional, _) = read(op);
        if first.is_first() {
            1
        } else if sacrifices && conditional && first == FirstUse::None {
            0
        } else {
            2
        }
    });
}

impl<L: Layout> Paying<L> {
    /// The same payment, for an ability of the object in `slot`, before that begins. One of an
    /// artifact has begun by the time mana abilities are activated to pay for it (see CR 602.2a), so
    /// none of those is the first activated ability of an artifact this turn. One load of the table
    /// in a game with no card about the first.
    #[inline]
    pub(crate) fn beginning(self, s: &State<L>, t: &GameTable, slot: L::Slot) -> Self {
        let artifact = reads_first(t)
            && s.object(slot).on_battlefield()
            && s.types(t, slot).intersects(Types::ARTIFACT);
        self.with_artifact_begun(artifact)
    }

    /// The same payment, made once an ability of an artifact has begun if `begun`.
    #[inline]
    pub(crate) fn with_artifact_begun(mut self, begun: bool) -> Self {
        self.begins_artifact = begun;
        self
    }
}
