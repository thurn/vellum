//! Helpers for evaluating individual conditions in [`Scene`].
//!
//! Implements: none. Each method cites the rules it follows.

use std::cmp::Ordering;

use vellum_card::{
    Ability, Colors, CostAction, Filter, Objects, Players, TurnPhase, TurnPoint, Zone,
};
use vellum_kernel::Number as _;
use vellum_kernel::mana_memory::marks::ManaMark;
use vellum_kernel::memos::ObjectMarks;

use super::Scene;
use crate::bitboard::Bitboard;
use crate::filter::mana_cost_has_x;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityTarget, AttackTarget, Count, StackItem, State};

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
        let (slot, power) = if let Some(slot) = self.objects(names).one_per_stack().sole() {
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
        // The other tokens of the permanent's own stack are other creatures with its power.
        creatures.all(|other| {
            (Some(other) == slot && self.s.multiplicity(other) <= 1)
                || self.s.power(self.t, other).to_i64() < power
        })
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
        if self.s.object(slot).zone() != Zone::Stack {
            return self.s.was_cast(slot);
        }
        self.was_cast_by_anyone(slot) && self.s.spell_taken_from(slot).is_none()
    }

    /// [`Self::was_cast`] by any player, as "if it was cast" asks: true of a spell another player
    /// took, and of the permanent it becomes.
    pub(super) fn was_cast_by_anyone(&self, slot: L::Slot) -> bool {
        let object = self.s.object(slot);
        if object.zone() != Zone::Stack {
            return self.s.was_cast_by_anyone(slot);
        }
        !object.is_token() || self.s.was_cast(slot)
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
        // What a "sacrifice" ability triggered on has left as well: a token that was
        // sacrificed has ceased to exist by the time the ability resolves.
        if objects.is_empty() && names == Objects::TriggeredOn {
            return (self.subject.info.object)
                .and_then(|r| (self.s.last_known(r)).or_else(|| self.s.last_known_before(r)))
                .is_some_and(vellum_kernel::state::LastKnown::is_token);
        }
        !objects.is_empty() && objects.all(|slot| self.s.object(slot).is_token_permanent())
    }

    /// Echo's "if this permanent came under your control since the beginning of your last
    /// upkeep" (see CR 702.30a), a mark kept in a game with a card that has echo.
    pub(super) fn echo_due(&self) -> bool {
        let objects = self.objects(Objects::This);
        !objects.is_empty()
            && objects.all(|slot| self.s.marks(slot).contains(ObjectMarks::ECHO_DUE))
    }

    /// Whether {X} is in the activation cost of the ability whose activation this one triggered on,
    /// or in the mana cost of the spell whose casting it did. The trigger names the ability by its
    /// place on the stack, so a later activation of the same permanent is never read for it (see
    /// [CR 107.3k]): "If an object's activated ability has an {X}, [-X], or X in its activation
    /// cost, the value of X for that ability is independent of any other values of X chosen for
    /// that object or for other instances of abilities of that object."
    ///
    /// [CR 107.3k]: https://yawgatog.com/resources/magic-rules/#R1073k
    #[cold]
    #[inline(never)]
    pub(super) fn triggering_cost_has_x(&self) -> bool {
        let info = self.subject.info;
        if info.stack_entry().is_some() {
            return (self.triggering_ability())
                .is_some_and(|ability| ability.cost().has_x_symbol());
        }
        (info.object.filter(|&spell| self.s.is_current(spell)))
            .is_some_and(|spell| mana_cost_has_x(self.s, self.t, spell.slot))
    }

    /// Whether {T} is in the activation cost of the ability whose activation this one triggered
    /// on (see [CR 107.5]): "The tap symbol is {T}."
    ///
    /// [CR 107.5]: https://yawgatog.com/resources/magic-rules/#R1075
    #[cold]
    #[inline(never)]
    pub(super) fn triggering_cost_has_tap(&self) -> bool {
        (self.triggering_ability()).is_some_and(|ability| ability.cost().does(CostAction::Tap))
    }

    /// The ability whose activation this one triggered on, on the stack or gone from it. `None`
    /// when the trigger recorded no place on the stack.
    pub(super) fn triggering_ability(&self) -> Option<&Ability> {
        let info = self.subject.info;
        match info.stack_entry()? {
            AbilityTarget::At(place) => {
                (self.s.stack().get(place)).and_then(|entry| entry.ability_in(self.t))
            }
            AbilityTarget::Gone => {
                (self.s.departed_ability(info)).and_then(|row| row.entry.ability_in(self.t))
            }
        }
    }

    /// [`vellum_card::PaidAmount::LifePaidToActivate`]: the life paid to activate the ability this one
    /// triggered on, read from its entry on the stack or as it left (see CR 608.2h). 0 of any
    /// objects but the triggering ability.
    #[cold]
    #[inline(never)]
    pub(in super::super) fn life_paid_to_activate(&self, objects: Objects) -> i64 {
        let info = self.subject.info;
        let entry = match info.stack_entry() {
            Some(AbilityTarget::At(place)) => self.s.stack().get(place),
            Some(AbilityTarget::Gone) => self.s.departed_ability(info).map(|row| &row.entry),
            None => None,
        };
        entry
            .filter(|_| objects == Objects::TriggeredOn)
            .filter(|entry| matches!(entry.item, StackItem::Activated { .. }))
            .map_or(0, |entry| {
                i64::try_from(crate::casting::owed::life_paid(self.t, entry)).unwrap_or(i64::MAX)
            })
    }

    /// Whether some of the mana spent to activate this ability was made by a permanent of the
    /// subtype `from`, by the marks its entry keeps where it would keep its X
    /// (`StackEntry::activation_spent`).
    #[cold]
    #[inline(never)]
    pub(super) fn activation_spent_from(&self, from: vellum_card::Subtype) -> bool {
        let mark = self.t.mana_mark(ManaMark::Subtype(from));
        mark.is_some_and(|mark| self.x.to_i64() & (1 << mark) != 0)
    }

    /// How much of the mana spent to cast `objects`, this spell or permanent or the spell the
    /// ability triggered on, was made by what `mark` says. The enters ability of a permanent that
    /// has left, and the ability of a spell that has, carry the number (`stack::trigger`'s
    /// `entered`; see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(in super::super) fn mana_spent_from(&self, objects: Objects, mark: ManaMark) -> i64 {
        let of = if objects == Objects::TriggeredOn {
            self.triggered_on()
        } else {
            self.source()
        };
        let Some(of) = of else {
            return self.subject.info.amount.to_i64();
        };
        (self.t.mana_mark(mark)).map_or(0, |mark| self.s.mana_spent_from(of.slot, mark).to_i64())
    }

    /// Whether one of `objects` has a color among the mana that the tap for mana the ability
    /// triggered on produced, which the trigger carries as its amount.
    #[cold]
    #[inline(never)]
    pub(super) fn shares_produced_color(&self, objects: Objects) -> bool {
        let made = vellum_kernel::UnsignedNumber::to_u64(self.subject.info.amount);
        self.objects(objects).any(|slot| {
            let colors = self.s.colors(self.t, slot);
            // The first five kinds of mana are the colors, in the same order.
            (Colors::EACH.iter().enumerate())
                .any(|(k, &color)| made & (1_u64 << k) != 0 && colors.contains(color))
        })
    }

    /// Whether the last instruction to modify the source changed its power to `n`.
    #[cold]
    #[inline(never)]
    pub(super) fn power_became(&self, n: i64) -> bool {
        (self.source().zip(self.registers.power_before)).is_some_and(|(of, was)| {
            was.to_i64() != n && self.s.power(self.t, of.slot).to_i64() == n
        })
    }

    /// See CR 504.1: whether each of the players has drawn a card in their own draw step
    /// this turn, counted in a game with a card that asks
    /// (`vellum_kernel`'s `Capability::DrewInDrawStep`).
    #[cold]
    #[inline(never)]
    pub(super) fn drew_in_draw_step(&self, players: Players) -> bool {
        let who = self.players(players);
        let mut each = who.in_seat_order().peekable();
        each.peek().is_some()
            && each.all(|p| {
                !self
                    .s
                    .counted(
                        self.t,
                        Count::DrewInDrawStep,
                        vellum_card::Span::ThisTurn,
                        p,
                    )
                    .is_zero()
            })
    }

    /// Noted as the damage was dealt (`combat::damage::excess_this_turn`).
    #[cold]
    #[inline(never)]
    pub(super) fn dealt_excess_damage(&self, players: Players) -> bool {
        let named = self.players(players);
        (self.s.with_departed_actors(players, named).in_seat_order()).any(|p| {
            let span = vellum_card::Span::ThisTurn;
            let noted = self.s.counted(self.t, Count::ExcessDamaged, span, p);
            !noted.is_zero()
        })
    }

    /// Noted as a permanent entered face down or was turned face up, in a game with a card
    /// that asks (`vellum_kernel`'s `Count::FaceDownPlays`).
    #[cold]
    #[inline(never)]
    pub(super) fn face_down_play(&self, players: Players) -> bool {
        let span = vellum_card::Span::ThisTurn;
        let named = self.players(players);
        (self.s.with_departed_actors(players, named).in_seat_order()).any(|p| {
            !self
                .s
                .counted(self.t, Count::FaceDownPlays, span, p)
                .is_zero()
        })
    }

    /// See CR 506.2: "that player, planeswalkers they control, and battles they
    /// protect may be attacked". Read the attackers of this combat only.
    #[cold]
    #[inline(never)]
    pub(super) fn been_attacked_this_step(&self, players: Players) -> bool {
        self.s.turn().step() == vellum_card::TurnStep::DeclareAttackers
            && self.every(players, |s, player| {
                s.battlefield()
                    .iter()
                    .any(|&slot| s.defending_player(slot) == Some(player))
            })
    }

    /// Whether it is the declare attackers step and creatures of yours are attacking two or
    /// more players (see CR 508.1b): "the active player announces which player, planeswalker, or
    /// battle each of the chosen creatures is attacking". Only the active player has attacking
    /// creatures, and a creature attacking a planeswalker or battle attacks no player.
    #[cold]
    #[inline(never)]
    pub(super) fn attacking_several_opponents(&self) -> bool {
        let now = self.s.turn();
        now.step() == vellum_card::TurnStep::DeclareAttackers
            && self.players(Players::You).contains(now.active())
            && (self.s.players())
                .filter(|player| {
                    self.s.battlefield().iter().any(|&slot| {
                        self.s.object(slot).attack_target() == Some(AttackTarget::Player(player))
                    })
                })
                .count()
                >= 2
    }

    /// See CR 500.1: where in the turn the game is, and of whose turn.
    #[cold]
    #[inline(never)]
    pub(super) fn is_during(&self, turn: Option<Players>, point: TurnPoint) -> bool {
        let now = self.s.turn();
        turn.is_none_or(|players| self.players(players).contains(now.active()))
            && match point {
                TurnPoint::Step(step) => now.step() == step,
                TurnPoint::Phase(phase) => TurnPhase::of(now.step()) == phase,
                // The first such step of the turn has not begun: with several combat
                // phases, "before attackers are declared" ends at the first.
                TurnPoint::BeforeStep(step) => {
                    self.s.compare_named_step(now.number(), step) == Ordering::Less
                }
                TurnPoint::InPhaseBefore(step) => now.step().is_in_phase_before(step),
                TurnPoint::AfterStep(step) => {
                    self.s.compare_named_step(now.number(), step) == Ordering::Greater
                }
                TurnPoint::AfterBlockersDeclared => now.after_blockers_declared(),
            }
    }

    /// Whether the one card `objects` names lies in its owner's graveyard with at least `n` cards
    /// matching `filter` above it ([`vellum_card::Condition::CardsAboveInGraveyard`]). A card is
    /// above another if it was put there later
    /// (see [CR 404.2](https://yawgatog.com/resources/magic-rules/#R4042)): "Each graveyard is kept
    /// in a single face-up pile."
    #[cold]
    #[inline(never)]
    pub(super) fn cards_above_in_graveyard(&self, objects: Objects, filter: Filter, n: u8) -> bool {
        let Some(slot) = self.sole(objects) else {
            return false;
        };
        let object = self.s.object(slot);
        let Some(owner) = (object.zone() == Zone::Graveyard)
            .then(|| object.owner())
            .flatten()
        else {
            return false;
        };
        let above: Bitboard<L::Slot> = (self.s.graveyard(owner).iter().rev().copied())
            .take_while(|&other| other != slot)
            .filter(|&other| self.s.card_behind(other).is_some())
            .collect();
        self.s.unstacked(self.passing(above, filter)).count() >= u32::from(n)
    }

    /// Whether the card lying on the first of `objects` in its owner's graveyard, the next one put
    /// there, passes `filter` (see CR 404.2). False for anything not in a graveyard.
    pub(super) fn card_directly_above_in_graveyard(
        &self,
        objects: Objects,
        filter: Filter,
    ) -> bool {
        let Some(slot) = self.sole(objects) else {
            return false;
        };
        let object = self.s.object(slot);
        let Some(owner) = (object.zone() == Zone::Graveyard)
            .then(|| object.owner())
            .flatten()
        else {
            return false;
        };
        // Listed bottom first, so the card above is the next one after it.
        (self.s.graveyard(owner).iter().copied())
            .skip_while(|&other| other != slot)
            .skip(1)
            .find(|&other| self.s.card_behind(other).is_some())
            .is_some_and(|above| !self.passing(Bitboard::single(above), filter).is_empty())
    }
}
