//! The effects the layers apply and the order they apply in: each effect's place among the
//! others of its layer, packed into one integer key.
//!
//! Implements: none. Orders the effects that the parent module applies.

use crate::card::Layer;
use crate::ids::{CardId, Seat};
use crate::layout::Layout;
use crate::state::{GrantSource, LayerChange, LockedIn};

/// What one continuous effect changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Target<L: Layout> {
    /// The permanent at this battlefield position. The layout's index names every position
    /// of its battlefield, however many permanents that holds.
    Position(L::Index),
    /// Each permanent the effect locked in as it began that is still the object it was
    /// (see [CR 611.2c]): "the set of objects it affects is determined when that continuous effect
    /// begins. After that point, the set won't change."
    ///
    /// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
    Set(LockedIn<L>),
    /// The permanents a static ability of the permanent at this battlefield position
    /// applies to, the ability at [`Apply::order`] of its face: found as the effect's layer
    /// applies, against the results of the layers before it
    /// ([`apply::static_members`]). A static ability on any set but its own permanent and
    /// the one that permanent is attached to, or with an "as long as" that reads the layer
    /// results, is listed this way.
    Static(L::Index),
    /// The permanents a static ability of the emblem at place `at` among `player`'s emblems
    /// applies to, found as the effect's layer applies ([`emblems::members`]). An emblem's
    /// abilities work from the command zone (see [CR 114.4]): "Abilities of emblems function
    /// in the command zone."
    ///
    /// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
    Emblem { player: Seat, at: u8 },
    /// The permanents a static ability of the card in `slot`, in the graveyard of `you` or a spell
    /// that `you` control, applies to, found as the effect's layer applies ([`super::graveyards::members`]).
    Graveyard { you: Seat, slot: L::Slot },
    /// The permanents that the `at`th effect that goes on without its permanent applies to
    /// ([`super::lingering`]), `you` being that permanent's last controller. The part that `begins`
    /// it finds the set as its layer applies, and the later parts apply to the same one.
    Lingering { you: Seat, at: u8, begins: bool },
}

/// One continuous effect to apply in this recompute, whatever the number of permanents it
/// changes, or one part of one: a static ability whose effect has parts in several layers
/// is listed once for each part ([CR 613.6]).
///
/// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Apply<L: Layout> {
    pub(super) layer: Layer,
    pub(super) timestamp: u16,
    /// Static abilities on one object share its timestamp; their order on the card breaks
    /// the tie.
    pub(super) order: u8,
    /// The part of a static ability's effect this is, in the order the card says them: two
    /// parts in one layer apply in that order.
    pub(super) part: u8,
    pub(super) target: Target<L>,
    /// The game index of the effect's source card, which a granted ability is printed on.
    pub(super) source: L::Card,
    pub(super) change: LayerChange<L>,
    /// Of a static ability, the battlefield position of the permanent it is on, and whether
    /// this is the part in the ability's first layer, where the effect begins
    /// ([`Begun`]); none for a resolved spell's or ability's effect, which began as it
    /// resolved.
    pub(super) from: Option<(L::Index, bool)>,
    /// The effect that supplied a granted ability or supplies a resolving grant.
    pub(super) grant_source: Option<GrantSource<L>>,
    /// How many parts the effect has: a static ability with more than one carries the set
    /// it began on to its later parts.
    pub(super) parts: u8,
}

impl<L: Layout> Apply<L> {
    /// Where it comes among the effects (see [CR 613.7]): "Within a layer or sublayer, determining
    /// which order effects are applied in is usually done using a timestamp system." Static
    /// abilities of permanents that share a timestamp apply in the order of the permanents they
    /// change. An effect on a set needs no such order: it has a timestamp of its own, and one
    /// change to each member commutes.
    ///
    /// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
    ///
    /// The key is the layer, the timestamp, the order, the part and the position, packed into
    /// one integer in that order, so that comparing two keys is one comparison.
    ///
    /// "Can't have or gain [keywords]" ([`LayerChange::ForbidKeywords`]) comes after every
    /// other effect of layer 6, whatever its timestamp, as the "can't" effect takes precedence
    /// over every grant (see [CR 101.2]): "When a rule or effect allows or directs something to
    /// happen, and another effect states that it can't happen, the 'can't' effect takes
    /// precedence." It takes the timestamp `u16::MAX`, which no effect has: the state
    /// renumbers its timestamps before it would hand that one out.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    pub(super) fn key(&self) -> u64 {
        let position: u16 = match self.target {
            Target::Position(i) | Target::Static(i) => i.into(),
            Target::Set(_)
            | Target::Emblem { .. }
            | Target::Graveyard { .. }
            | Target::Lingering { .. } => 0,
        };
        let timestamp = if let LayerChange::ForbidKeywords(_) = self.change {
            u16::MAX
        } else {
            self.timestamp
        };
        (u64::from(self.layer as u8) << 48)
            | (u64::from(timestamp) << 32)
            | (u64::from(self.order) << 24)
            | (u64::from(self.part) << 16)
            | u64::from(position)
    }
}

/// Filler for the list's unused places: a change that changes nothing.
impl<L: Layout> Default for Apply<L> {
    fn default() -> Self {
        Apply {
            layer: Layer::PtModifying,
            timestamp: 0,
            order: 0,
            part: 0,
            target: Target::Position(L::Index::default()),
            source: L::Card::FIRST,
            change: LayerChange::ModifyPt(
                <L::Pt as vellum_kernel::Number>::ZERO,
                <L::Pt as vellum_kernel::Number>::ZERO,
            ),
            from: None,
            grant_source: None,
            parts: 1,
        }
    }
}
