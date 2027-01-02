//! What was settled earlier than the instruction or cost that reads it: what a spell counted as
//! it was cast, the damage a source has dealt this turn, and whether a source that shares a creature
//! type with this card has dealt combat damage.
//!
//! Implements: none. Reads what the kernel's stores keep.

use vellum_card::{Amount, Objects, Players, Subtype, Types};
use vellum_kernel::Number as _;
use vellum_kernel::filter::creature_types;
use vellum_kernel::subtypes::GameSubtypes;

use super::Scene;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// Whether `you` dealt combat damage to a player this turn with a source that had, as it dealt
/// the damage, a creature type in `types`
/// ([`vellum_card::Condition::DealtCombatDamageWithTypeOfThis`], see CR 702.76a). Noted as the
/// damage was dealt (`State::note_damager_kinds`). A spell or card that is every creature type
/// shares one with any source that had a creature type at all ([`Subtype::any_creature_type`]).
#[cold]
#[inline(never)]
pub(crate) fn dealt_damage_with_types<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    you: Seat,
    types: GameSubtypes,
) -> bool {
    let numbers = t.subtypes();
    let dealt = |kind| s.dealt_combat_damage_with_kind(t, kind, you);
    let every = types.every_creature_type();
    every && dealt(Subtype::any_creature_type())
        || (every || types.unnamed_creature_type())
            && s.dealt_combat_damage_with_unnamed_type(t, you)
        || (types.iter(numbers))
            .filter(|subtype| subtype.card_type().intersects(Types::CREATURE))
            .any(|subtype| dealt(subtype.filter()))
}

impl<L: Layout> Scene<'_, L> {
    /// Whether you dealt combat damage to a player this turn with a source that had, as it dealt
    /// the damage, a creature type that this card has now
    /// ([`vellum_card::Condition::DealtCombatDamageWithTypeOfThis`], see CR 702.76a). Noted as the
    /// damage was dealt (`State::note_damager_kinds`). A card that is every creature type shares one
    /// with any source that had a creature type at all ([`Subtype::any_creature_type`]).
    #[cold]
    #[inline(never)]
    pub(super) fn dealt_damage_with_own_type(&self) -> bool {
        self.objects(Objects::This).any(|slot| {
            dealt_damage_with_types(
                self.s,
                self.t,
                self.you(),
                creature_types(self.s, self.t, slot),
            )
        })
    }

    /// How much `amount` was as the resolving spell became cast. A copy of a spell remembers
    /// nothing, since it was not cast (see CR 707.10).
    #[cold]
    #[inline(never)]
    pub(super) fn amount_as_cast(&self, amount: &Amount) -> i64 {
        let of = &self.subject.of;
        self.source().map_or(0, |spell| {
            (self.s)
                .amount_as_cast(self.t, spell.slot, of.card, of.face, amount)
                .to_i64()
        })
    }

    /// How much damage the ability's source has dealt `players` this turn, all together: the
    /// source as it was, even once it has left (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn dealt_by_this(&self, players: Players) -> i64 {
        let Some(source) = self.subject.of.source else {
            return 0;
        };
        self.players(players)
            .in_seat_order()
            .map(|player| self.s.damage_dealt_to(source, player).to_i64())
            .sum()
    }

    /// How much damage the ability's source has dealt this turn to every player and permanent: the
    /// source as it was, even once it has left (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn dealt_by_this_in_all(&self) -> i64 {
        (self.subject.of.source).map_or(0, |source| self.s.damage_dealt_by(source).to_i64())
    }

    /// How much damage `victim` was dealt this turn by sources `by` controlled at damage time
    /// ([`vellum_card::Amount::DamageTakenFromThisTurn`]), also once `victim` has left
    /// (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn damage_taken_from(
        &self,
        victim: &'static vellum_card::Objects,
        by: Players,
    ) -> i64 {
        let Some(victim) = self.victim(victim) else {
            return 0;
        };
        self.players(by)
            .in_seat_order()
            .map(|player| self.s.damage_taken_from(victim, player).to_i64())
            .sum()
    }

    /// How much damage `victim` was dealt this turn by other sources that `sources` accepted as each
    /// dealt it ([`vellum_card::Amount::DamageTakenThisTurnFrom`]), also once `victim` has left
    /// (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn damage_from_others(
        &self,
        victim: &'static vellum_card::Objects,
        sources: &'static vellum_card::Filter,
    ) -> i64 {
        self.victim(victim).map_or(0, |victim| {
            let victim = crate::state::Subject::Object(victim);
            self.s.damage_from(self.t, victim, sources).to_i64()
        })
    }

    /// The one permanent an amount of damage dealt names: the ability's own, as the object it was, or
    /// the one that `victim` finds now.
    fn victim(&self, victim: &'static vellum_card::Objects) -> Option<ObjectRef<L>> {
        if *victim == vellum_card::Objects::This {
            self.subject.of.source
        } else {
            (self.sole(*victim)).map(|slot| self.s.object_ref(slot))
        }
    }
}
