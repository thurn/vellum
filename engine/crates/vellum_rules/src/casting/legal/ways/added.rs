//! The casts for a cost paid with objects beside a spell's other costs, which a permission to cast it
//! from a graveyard, the top of a library or among the cards a permanent exiled asks for ([`vellum_card::AddedGrant`]).
//!
//! Implements: none. Finds which permissions are open for the ways its parent module offers.

use vellum_card::{AddedBy, AddedGrant, Castings, Face, KeyedGrants};

use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

use super::super::super::costs::option_sets;
use super::super::super::{exiled, graveyard};

/// The ways to pay an added cost that a player may use for one card, a bit for each number a cast
/// names a way with ([`KeyedGrants::added`]).
#[derive(Clone, Copy)]
pub(in crate::casting::legal) struct Open(u16);

// Each way has a bit.
const _: () = assert!(KeyedGrants::MOST_ADDED <= u16::BITS as usize);

impl Open {
    pub(in crate::casting::legal) const NONE: Open = Open(0);

    #[inline]
    pub(in crate::casting::legal) const fn any(self) -> bool {
        self.0 != 0
    }

    /// Each open way with its grant, where that lets `face` be cast.
    fn accepting<'a>(
        self,
        face: &'a Face,
        grants: &'a KeyedGrants,
    ) -> impl Iterator<Item = (u8, AddedGrant)> + 'a {
        (grants.added()).filter_map(move |(number, grant, _)| {
            // Nothing in the filter turns on X (`vellum_kernel` checks it).
            (self.0 >> number & 1 != 0 && rule_change::accepts(grant.spells, face, 0))
                .then_some((number, grant))
        })
    }

    /// Whether one lets `face` be cast.
    pub(in crate::casting::legal) fn accepts(self, face: &Face, grants: &KeyedGrants) -> bool {
        self.accepting(face, grants).next().is_some()
    }

    /// The options `face` may be cast with, each open way joined to each set of the face's own
    /// additional and alternative costs whose condition `meets_condition` says holds.
    pub(super) fn casts<'a>(
        self,
        face: &'a Face,
        grants: &'a KeyedGrants,
        meets_condition: &'a dyn Fn(&crate::card::Condition) -> bool,
    ) -> impl Iterator<Item = Castings> + 'a {
        self.accepting(face, grants).flat_map(move |(number, _)| {
            option_sets::<false>(face, false, || false, meets_condition)
                .map(move |costs| costs.with_added_way(number))
        })
    }

    /// The casts of `face` for an alternative cost that another effect gives it, each open way joined
    /// to each set of the face's own additional costs, which `pay` joins to that alternative cost.
    /// None of the face's own alternative costs is paid with it (see CR 118.9a), but what a
    /// permission asks is an additional cost, which is (see CR 118.9d).
    pub(in crate::casting::legal) fn casts_paying<'a>(
        self,
        face: &'a Face,
        grants: &'a KeyedGrants,
        pay: &'a dyn Fn(Castings) -> Castings,
    ) -> impl Iterator<Item = Castings> + 'a {
        self.accepting(face, grants).flat_map(move |(number, _)| {
            option_sets::<false>(face, true, || false, |_| false)
                .map(move |costs| pay(costs).with_added_way(number))
        })
    }

    /// The same for a cast face down as `down`, which has no options of its own.
    pub(in crate::casting::legal) fn face_down<'a>(
        self,
        down: &'a Face,
        grants: &'a KeyedGrants,
    ) -> impl Iterator<Item = Castings> + 'a {
        (self.accepting(down, grants)).map(|(number, _)| Castings::NONE.with_added_way(number))
    }
}

/// The ways open to `player` for the card in `slot`, which is in a graveyard, a library or exile: those of
/// its zone's permissions that are in force and, where they are for one cast each turn, unused. One
/// test in a game with no such permission.
#[inline]
pub(in crate::casting::legal) fn open<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Open {
    if t.keyed_grants().added().next().is_none() {
        return Open::NONE;
    }
    open_in(s, t, player, slot)
}

#[cold]
#[inline(never)]
fn open_in<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> Open {
    let from = s.object(slot).zone();
    if from == Zone::Graveyard && !rule_change::plays_as_held(s, t, player, slot)
        || from == Zone::Library && s.library_cards_from_top(player).next() != Some(slot)
    {
        return Open::NONE;
    }
    let in_force = |kind, grant| {
        (rule_change::permissions(s, t, player, kind).iter())
            .any(|id| t.rule(id).what.added_grant() == Some(grant))
    };
    let open = (t.keyed_grants().added())
        .filter(|&(_, grant, _)| match (grant.by, from) {
            (AddedBy::GraveyardRule, Zone::Graveyard) => {
                t.can(Capability::CastsFromGraveyard)
                    && in_force(RuleKind::CastFromGraveyard, grant)
            }
            (AddedBy::EachTurn, Zone::Graveyard) => {
                graveyard::paying_permitter(s, player, t, grant).is_some()
            }
            (AddedBy::OwnAbility, Zone::Graveyard) => graveyard::own::has(s, t, slot, grant),
            (AddedBy::LibraryTop, Zone::Library) => in_force(RuleKind::CastFromLibraryTop, grant),
            (AddedBy::LinkedExile, Zone::Exile) => {
                exiled::paying(s, t, player, grant).contains(slot)
            }
            (
                AddedBy::GraveyardRule
                | AddedBy::EachTurn
                | AddedBy::OwnAbility
                | AddedBy::LibraryTop
                | AddedBy::LinkedExile,
                _,
            ) => false,
        })
        .fold(0, |open, (number, ..)| open | 1 << number);
    Open(open)
}
