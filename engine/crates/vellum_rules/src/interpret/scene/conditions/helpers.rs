//! Helpers for evaluating individual conditions in [`Scene`].
//!
//! Implements: none. Each method cites the rules it follows.

use vellum_card::{Filter, Objects, Players, Zone};
use vellum_kernel::Number as _;

use super::Scene;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

impl<L: Layout> Scene<'_, L> {
    /// Whether this permanent's current power exceeds every other creature's power (see
    /// [CR 608.2h]). A departed permanent uses its last known power, and a negative power compares
    /// as a negative number (see [CR 107.1b]).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    #[cold]
    #[inline(never)]
    pub(super) fn strictly_greatest_power(&self, names: Objects) -> bool {
        let (slot, power) = if let Some(slot) = self.objects(names).sole() {
            (Some(slot), self.s.power(self.t, slot).to_i64())
        } else if names == Objects::TriggeredOn
            && let Some(row) = self.departed_triggered_on_row()
        {
            (None, row.derived.power.to_i64())
        } else if names == Objects::This
            && let Some(row) = self
                .subject
                .of
                .source
                .and_then(|obj| self.s.last_known(obj))
        {
            (None, row.derived.power.to_i64())
        } else if let Some(known) = self.moved(names).next() {
            (None, known.power.to_i64())
        } else {
            return false;
        };
        let creatures = self.objects(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(vellum_card::Types::CREATURE),
        });
        creatures.all(|other| Some(other) == slot || self.s.power(self.t, other).to_i64() < power)
    }

    /// Whether the object the cost took was what `filter` asks for as it last existed where the cost
    /// took it from, the battlefield or, for a discarded card, the hand (its card types and subtypes, with those that effects gave it then, and
    /// whether it was modified or suspected): the row kept as
    /// it left ([CR 608.2h]). A definition asks nothing else of it (`vellum_card`'s check).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(super) fn paid_was(&self, filter: Filter) -> bool {
        let Some(row) = self.paid_object().and_then(|paid| self.s.last_known(paid)) else {
            return false;
        };
        self.was_kind(row, filter)
    }

    /// Whether the land that the ability's cost returned to a hand had a nonbasic land type (see
    /// CR 205.3i) as it last existed on the battlefield, with the types that effects gave it then:
    /// the row kept as the cost was paid ([CR 608.2h]). "If it's no longer in that zone, or if the
    /// effect has moved it from a public zone to a hidden zone, the effect uses the object's last
    /// known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(super) fn returned_land_had_nonbasic_type(&self) -> bool {
        (self.paid_object())
            .and_then(|paid| self.s.last_known(paid))
            .is_some_and(|row| (row.derived.subtypes).has_nonbasic_land_type(self.t.subtypes()))
    }

    /// Whether a permanent that `filter` accepted entered under `player`'s control in the turn
    /// `span` names, with `another` one that is not the ability's source: a second one entered, or the one
    /// that did is not the source. A source that has left remembers nothing, and the answer
    /// was true as the ability triggered.
    pub(super) fn entered_under(
        &self,
        player: Seat,
        span: vellum_card::Span,
        filter: &Filter,
        another: bool,
    ) -> bool {
        let (once, again) = self.s.entry_kind(self.t, span, filter, player);
        if !another {
            return once;
        }
        again
            || once
                && self.source().is_none_or(|source| {
                    !(self.s).first_to_enter(self.t, source.slot, span, player, filter)
                })
    }

    /// Whether the spell the ability triggered on was, for one of `filters`, the first its
    /// caster cast this turn, or with `besides_this` the second where the first became the
    /// ability's source.
    pub(super) fn first_cast(&self, filters: &[Filter], besides_this: bool) -> bool {
        let you = self.you();
        self.objects(Objects::TriggeredOn).any(|spell| {
            filters.iter().any(|filter| {
                let (first, second) = self.s.cast_rank(self.t, spell, filter);
                first
                    || besides_this
                        && second
                        && self.source().is_some_and(|source| {
                            self.s.first_cast_was(self.t, source.slot, you, filter)
                        })
            })
        })
    }

    /// Whether there is such a player and `test` holds of every one.
    pub(super) fn every(&self, players: Players, test: impl Fn(&State<L>, Seat) -> bool) -> bool {
        let who = self.players(players);
        let mut each = who.in_seat_order().peekable();
        each.peek().is_some() && each.all(|p| test(self.s, p))
    }

    /// Whether the object in `slot` was cast: a permanent remembers it, and a spell on the stack
    /// that is no copy was, which "enters with eight counters on it if you cast it" asks of a
    /// permanent that has yet to enter (see
    /// [CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)). A copy of a spell
    /// "isn't cast" (see [CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)), but
    /// a copy of a card that was cast remembers that it was (see
    /// [CR 707.12](https://yawgatog.com/resources/magic-rules/#R70712)). A spell taken from
    /// the player who cast it was not cast by its controller.
    pub(super) fn was_cast(&self, slot: L::Slot) -> bool {
        let object = self.s.object(slot);
        if object.zone() != Zone::Stack {
            return self.s.was_cast(slot);
        }
        (!object.is_token() || self.s.was_cast(slot)) && self.s.spell_taken_from(slot).is_none()
    }

    /// Whether there is an object `names` names and every one is a token. The ability's own
    /// source that has left the battlefield is read as it last was there, from the last-known
    /// information an ability that triggered on its leaving kept ([`State::last_known`])
    /// (see [CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)): "Some zone-change
    /// triggers look back in time."
    pub(super) fn is_a_token(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        if objects.is_empty() && names == Objects::This {
            let source = self.subject.of.source;
            return source
                .and_then(|r| self.s.last_known(r))
                .is_some_and(vellum_kernel::state::LastKnown::is_token);
        }
        !objects.is_empty() && objects.all(|slot| self.s.object(slot).is_token_permanent())
    }
}
