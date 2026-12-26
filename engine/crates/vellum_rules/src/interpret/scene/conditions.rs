//! Whether a condition of a card's ability holds in the current scene, under the rules the
//! parent declares.
//!
//! Implements: none. Reads conditions under the rules the modules they cite declare.

use std::cmp::Ordering;

use vellum_card::mana::devotion_symbols;
use vellum_card::{
    ColorWords, Colors, Condition, Filter, Objects, Players, TurnPhase, TurnPoint, Zone,
};
use vellum_kernel::Number as _;
use vellum_kernel::mana_memory::marks::ManaMark;
use vellum_kernel::memos::{AbilityKey, ObjectMarks};

use crate::casting;
use crate::filter::{mana_cost_has_x, matches_outside};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityTarget, AttackTarget, Count, State, Tracker};

use super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// Echo's "if this permanent came under your control since the beginning of your last
    /// upkeep" (see CR 702.30a), a mark kept in a game with a card that has echo.
    fn echo_due(&self) -> bool {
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
    fn triggering_cost_has_x(&self) -> bool {
        let info = self.subject.info;
        match info.stack_entry() {
            Some(AbilityTarget::At(place)) => (self.s.stack().get(place))
                .and_then(|entry| entry.ability_in(self.t))
                .is_some_and(|ability| ability.cost().has_x_symbol()),
            Some(AbilityTarget::Gone) => (self.s.departed_ability(info))
                .and_then(|row| row.entry.ability_in(self.t))
                .is_some_and(|ability| ability.cost().has_x_symbol()),
            None => (info.object.filter(|&spell| self.s.is_current(spell)))
                .is_some_and(|spell| mana_cost_has_x(self.s, self.t, spell.slot)),
        }
    }

    /// Whether some of the mana spent to activate this ability was made by a permanent of the
    /// subtype `from`, by the marks its entry keeps where it would keep its X
    /// (`StackEntry::activation_spent`).
    #[cold]
    #[inline(never)]
    fn activation_spent_from(&self, from: vellum_card::Subtype) -> bool {
        let mark = self.t.mana_mark(ManaMark::Subtype(from));
        mark.is_some_and(|mark| self.x.to_i64() & (1 << mark) != 0)
    }

    /// How much of the mana spent to cast `objects`, this spell or permanent or the spell the
    /// ability triggered on, was made by what `mark` says. The enters ability of a permanent that
    /// has left, and the ability of a spell that has, carry the number (`stack::trigger`'s
    /// `entered`; see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn mana_spent_from(&self, objects: Objects, mark: ManaMark) -> i64 {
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

    /// Whether the last instruction to modify the source changed its power to `n`.
    #[cold]
    #[inline(never)]
    fn power_became(&self, n: i64) -> bool {
        (self.source().zip(self.registers.power_before)).is_some_and(|(of, was)| {
            was.to_i64() != n && self.s.power(self.t, of.slot).to_i64() == n
        })
    }

    /// Whether `condition` holds.
    pub(crate) fn holds(&self, condition: &Condition) -> bool {
        self.try_holds(condition).unwrap_or(false)
    }

    /// Reads a resolving condition, where an unrepresentable quantity stalls the layout.
    #[allow(clippy::too_many_lines, reason = "one arm for each kind of condition")]
    pub(crate) fn try_holds(&self, condition: &Condition) -> Result<bool, Full> {
        Ok(match *condition {
            Condition::AbilityNotUsedThisTurn => self
                .source()
                .zip(self.subject.of.ability.face_ability())
                .is_none_or(|(source, ability)| {
                    !self
                        .s
                        .ability_used_this_turn(source.slot, AbilityKey::numbered(ability.number()))
                }),
            // Noted as each activation began (`State::note_activation`).
            Condition::ActivatedAtLeastThisTurn(n) => self
                .source()
                .zip(self.subject.of.ability.face_ability())
                .is_some_and(|(source, ability)| {
                    let card = self.subject.of.card;
                    (self.s).triggered_this_turn(source.slot, card, ability.number())
                        >= u64::from(n)
                }),
            // A coin flip did something when its player won it (`coins::instruction`).
            Condition::Did | Condition::DidEach | Condition::WonFlip | Condition::WonClash => {
                self.registers.outcome.did
            }
            Condition::CycledThisNameAtLeast(n) => {
                let of = &self.subject.of;
                self.s.times_cycled(self.t, of.controller.seat(), of.card) >= n
            }
            // This spell is one of the casts counted, unless it is a copy or another player cast it.
            Condition::CastAnotherOfThisName => {
                let (you, card) = (self.you(), self.subject.of.card);
                let own = self.objects(Objects::This).any(|slot| self.was_cast(slot));
                self.s.named_casts(self.t, you, card) > u8::from(own)
            }
            Condition::RolledAtLeast(n) => self.subject.info.amount.to_i64() >= i64::from(n),
            Condition::ActivationCostHasX => self.triggering_cost_has_x(),
            // The exploit ability noted it on the trigger (`State::note_exploited`).
            Condition::ExploitedByThis => self.subject.info.by_own_exploit(),
            Condition::DealtDamageToPlayer => self.registers.player_damaged,
            Condition::PowerBecameThisWay(n) => self.power_became(n.into()),
            Condition::Paid(kind) => self.paid(kind),
            // See CR 732.1: the game has day or night, or neither.
            Condition::ItIs(time) => self.s.day_night() == crate::turn::day_night::of_time(time),
            Condition::SpentMana(cost) => self.spent_mana(cost),
            Condition::ActivationSpentFrom(from) => self.activation_spent_from(from),
            Condition::SpentSnowMana => self.mana_spent_from(Objects::This, ManaMark::Snow) > 0,
            Condition::SpentSnowManaOfSpellsColor => {
                self.mana_spent_from(Objects::TriggeredOn, ManaMark::SnowOfSpellsColor) > 0
            }
            // Each side is never less than zero (CR 107.1b).
            // A tally kept as yes or no is read from its flag (`scene::amounts::tally`).
            Condition::Compare(left, comparison, right)
                if let Some(holds) = self.tally_flag_test(left, comparison, right) =>
            {
                holds
            }
            Condition::Compare(left, comparison, right) => {
                comparison.holds_wide(self.value(left)?.max(0), self.value(right)?.max(0))
            }
            Condition::Token(names) => self.is_a_token(names),
            Condition::WasControlledBy(names, players) => self.was_controlled_by(names, players),
            Condition::AnyWasControlledBy(names, players) => {
                self.any_was_controlled_by(names, players)
            }
            // "If it's on the battlefield": of the ability's source, still the object it was
            // (see CR 400.7).
            Condition::OnBattlefield(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.s.object(slot).on_battlefield())
            }
            // "If you cast it": a permanent remembers it was a spell its controller cast, in
            // a game with a card that asks (`vellum_kernel`'s `Capability::RemembersCast`).
            // See CR 608.2h: "if it's no longer in that zone ... the effect uses the object's
            // last known information." A source that has left is asked of the row kept as it
            // left (`look_back::keep_marked_sources`), and one with no row was not cast.
            Condition::Cast(Objects::This) if self.source().is_none() => (self.subject.of.source)
                .and_then(|source| self.s.last_known(source))
                .is_some_and(vellum_kernel::state::LastKnown::was_cast),
            // The same of "that Aura", which an enters trigger names and which has left since.
            Condition::Cast(Objects::TriggeredOn)
                if self.objects(Objects::TriggeredOn).is_empty() =>
            {
                (self.subject.info.object)
                    .and_then(|object| self.s.last_known(object))
                    .is_some_and(vellum_kernel::state::LastKnown::was_cast)
            }
            Condition::Cast(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.was_cast(slot))
            }
            // "If you cast it from your hand": a spell remembers the zone, and so does the
            // permanent it becomes, in a game with a card that asks (`vellum_kernel`'s
            // `Capability::RemembersCastZone`). A source that has left is asked of its row, as
            // `Cast` is.
            Condition::CastFrom(Objects::This, zone) if self.source().is_none() => {
                (self.subject.of.source)
                    .and_then(|source| self.s.last_known(source))
                    .is_some_and(|row| row.was_cast_from(zone))
            }
            Condition::CastFrom(names, zone) => {
                let objects = self.objects(names);
                // "You cast it from your hand" is false of a spell taken from the player who
                // did. What was cast from elsewhere is asked of the spell, whoever cast it.
                !objects.is_empty()
                    && objects.all(|slot| {
                        self.s.cast_from(slot) == Some(zone)
                            && (zone != Zone::Hand || self.s.spell_taken_from(slot).is_none())
                    })
            }
            // "If it entered from your graveyard or you cast it from your graveyard": the
            // permanent remembers where it came from, in a game with a card that asks
            // (`vellum_kernel`'s `Capability::RemembersEntryZone`). Read as the ability triggers;
            // what has left since held then, and how it entered does not change (see CR 603.4:
            // "it checks the stated condition again as it resolves").
            Condition::EnteredOrCastFromYour(zone) => {
                let you = self.you();
                self.objects(Objects::TriggeredOn).all(|slot| {
                    self.s.object(slot).owner() == Some(you)
                        && (self.s.entered_from(slot) == Some(zone)
                            || self.s.was_cast(slot) && self.s.cast_from(slot) == Some(zone))
                })
            }
            // "You discarded it this turn": a discarded card remembers its discarder while it
            // stays in the graveyard (see CR 702.187b), in a game with a card that asks
            // (`vellum_kernel`'s `Capability::Mayhem`).
            Condition::YouDiscarded(names) => {
                let (objects, you) = (self.objects(names), self.you());
                !objects.is_empty()
                    && objects.all(|slot| self.s.discarded_this_turn_by(slot) == Some(you))
            }
            Condition::EchoDue => self.echo_due(),
            // The ability that asks is one of them (see CR 602.1).
            Condition::HasAnotherActivatedAbility => self
                .source()
                .is_some_and(|source| self.s.has_several_activated_abilities(self.t, source.slot)),
            // See CR 701.54a. The trigger's object is the creature chosen, if there was one. One
            // that came back since it left is a new object (see CR 400.7).
            Condition::ChoseOtherRingBearer => (self.subject.info.object)
                .is_some_and(|bearer| self.subject.of.source != Some(bearer)),
            // See CR 702.104b: true unless the source entered with its tribute counters. A
            // source that has left the battlefield remembers nothing, and its trigger still
            // resolves.
            Condition::TributeNotPaid => !self
                .objects(Objects::This)
                .any(|slot| self.s.tribute_paid(slot)),
            // A permanent stays monstrous until it leaves the battlefield (see CR 701.37b).
            Condition::Monstrous(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.s.is_monstrous(slot))
            }
            Condition::AttackingBattle(names) => {
                let objects = self.objects(names);
                !objects.is_empty()
                    && objects.all(|slot| {
                        matches!(
                            self.s.object(slot).attack_target(),
                            Some(AttackTarget::Battle(_))
                        )
                    })
            }
            // See CR 506.5. Two objects can't both be the only attacking creature.
            Condition::AttackingAlone(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.s.is_attacking_alone(slot))
            }
            // See CR 603.4 and see CR 608.2h. The second check reads the same object,
            // including its last known information if it left in response.
            Condition::AttackedOrBlockedThisCombat(Objects::This) if self.source().is_none() => {
                self.subject
                    .of
                    .source
                    .and_then(|source| self.s.last_known(source))
                    .is_some_and(crate::state::LastKnown::declared_this_combat)
            }
            Condition::AttackedOrBlockedThisCombat(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.s.declared_this_combat(slot))
            }
            Condition::AttackedBattleThisTurn(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.s.attacked_battle_this_turn(slot))
            }
            Condition::DealtCombatDamageToCreatureThisTurn(names) => self
                .objects(names)
                .any(|slot| self.s.combat_damaged_creature(slot)),
            // A permanent stays renowned until it leaves the battlefield (see CR 702.112b).
            Condition::Renowned(names) => {
                let objects = self.objects(names);
                !objects.is_empty()
                    && objects.all(|slot| self.s.marks(slot).contains(ObjectMarks::RENOWNED))
            }
            // See CR 702.95e: paired while both are creatures one player controls.
            Condition::Paired(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.s.paired_with(slot).is_some())
            }
            // See CR 608.2h: a source that has left the battlefield is asked whether it was
            // saddled from the row kept as it left (`look_back::keep_marked_sources`), and one
            // with no row was not.
            Condition::Is(
                Objects::This,
                filter @ (Filter::Saddled | Filter::Not(&Filter::Saddled)),
            ) if self.source().is_none() => {
                let saddled = (self.subject.of.source)
                    .and_then(|source| self.s.last_known(source))
                    .is_some_and(vellum_kernel::state::LastKnown::is_saddled);
                saddled == (filter == Filter::Saddled)
            }
            // So is whether it was suspected, as "if this creature is suspected" asks again as
            // its ability resolves (see CR 603.4).
            Condition::Is(
                Objects::This,
                filter @ (Filter::Suspected | Filter::Not(&Filter::Suspected)),
            ) if self.source().is_none() => {
                let suspected = (self.subject.of.source)
                    .and_then(|source| self.s.last_known(source))
                    .is_some_and(vellum_kernel::state::LastKnown::was_suspected);
                suspected == (filter == Filter::Suspected)
            }
            // So is whether a source that has left had attacked in this combat, as "if this
            // creature attacked this combat" asks again as its ability resolves (see CR 603.4).
            Condition::Is(
                Objects::This,
                filter @ (Filter::AttackedThisCombat | Filter::Not(&Filter::AttackedThisCombat)),
            ) if self.source().is_none() => {
                let attacked = (self.subject.of.source)
                    .and_then(|source| self.s.last_known(source))
                    .is_some_and(vellum_kernel::state::LastKnown::attacked_this_combat);
                attacked == (filter == Filter::AttackedThisCombat)
            }
            // "If this creature is tapped", of a source that has left: whether it was tapped as
            // it last existed, as Rip, Spawn Hunter's ruling says (see CR 608.2h): "if it's no
            // longer in that zone ... the effect uses the object's last known information." A
            // tapped permanent keeps a row as it leaves, so one with no row was untapped.
            Condition::Is(
                Objects::This,
                filter @ (Filter::Tapped | Filter::Not(&Filter::Tapped)),
            ) if self.source().is_none() => {
                let row = (self.subject.of.source).and_then(|source| self.s.last_known(source));
                row.is_some_and(vellum_kernel::state::LastKnown::was_tapped)
                    == (filter == Filter::Tapped)
            }
            // See CR 608.2h: "the effect uses the object’s last known information."
            Condition::Is(names, Filter::DealtDamageThisTurn) => {
                let objects = self.objects(names);
                let mut moved = self.moved(names).peekable();
                (!objects.is_empty() || moved.peek().is_some())
                    && objects.all(|slot| self.s.was_damaged(slot))
                    && moved.all(|known| known.damaged)
            }
            // "If it was attacking", asked of a permanent the effect has since moved
            // (see [CR 506.4]): "A permanent is removed from combat if it leaves the battlefield".
            // See CR 608.2h: "the effect uses the object’s last known information."
            //
            // [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
            Condition::Is(Objects::TriggeredOn, Filter::Attacking)
                if let Some(known) = self.departed_triggered_on_row() =>
            {
                known.was_attacking()
            }
            Condition::Is(names, Filter::Attacking) => {
                let objects = self.objects(names);
                let mut moved = self.moved(names).peekable();
                (!objects.is_empty() || moved.peek().is_some())
                    && self.passing(objects, Filter::Attacking) == objects
                    && moved.all(|known| known.attacking)
            }
            // Whether the permanent the ability triggered on had counters as it last existed is
            // read from the row kept as it left the battlefield (see CR 608.2h).
            Condition::Is(Objects::TriggeredOn, Filter::WithCounter(kind))
                if let Some(known) = self.departed_triggered_on_row() =>
            {
                kind.map_or_else(
                    || known.counters.any(),
                    |kind| !known.counters.get(kind).is_zero(),
                )
            }
            // "When it dies, if it was a creature", asked again as the ability resolves, when the
            // card in the graveyard may have other types than the permanent had: a noncreature
            // card that was a copy of a creature. See CR 608.2h: "the effect uses the object’s
            // last known information."
            Condition::Is(Objects::TriggeredOn, Filter::Types(types))
                if let Some(known) = self.departed_triggered_on_row() =>
            {
                known.derived.types.intersects(types)
            }
            // "If that spell is a Lesson", asked after the spell left the stack: its
            // subtypes are read from the row kept as it left. See CR 608.2h: "the effect uses
            // the object’s last known information."
            Condition::Is(Objects::TriggeredOn, Filter::SubtypeWord(word))
                if let Some(spell) =
                    (self.subject.info.object).and_then(|object| self.s.departed_spell(object)) =>
            {
                (spell.copiable.excepted_subtypes(self.t))
                    .contains(self.t.subtypes(), word.read(&self.words()))
            }
            // "If it has mutate", asked again after the spell was countered (see CR 608.2h).
            Condition::Is(Objects::TriggeredOn, Filter::HasMutate)
                if let Some(had) = self.departed_spell_had_mutate() =>
            {
                had
            }
            // "If it shares a card type with the exiled card", asked again after the spell cast or
            // the land played has left (see CR 603.4). See CR 608.2h: "the effect uses the
            // object’s last known information."
            Condition::Is(Objects::TriggeredOn, Filter::SharesCardTypeWith(others))
                if let Some(types) = self.departed_triggered_on_types() =>
            {
                types.intersects(self.types_among(*others))
            }
            // "If it wasn't a Demon", asked after the creature died. See CR 608.2h: "the effect
            // uses the object’s last known information."
            Condition::Is(Objects::TriggeredOn, Filter::SubtypeWord(word))
                if let Some(known) = self.departed_triggered_on_row() =>
            {
                (known.derived.subtypes).contains(self.t.subtypes(), word.read(&self.words()))
            }
            // "If the sacrificed permanent was a Vehicle". See CR 608.2h: "the effect uses the
            // object’s last known information."
            Condition::Is(Objects::Paid(_), filter) if self.paid_gone() => self.paid_was(filter),
            // "If a land was destroyed this way": last-known battlefield characteristics of the
            // permanents that left the battlefield due to destruction (see CR 608.2h).
            Condition::Is(Objects::DestroyedBySpell, filter) => {
                self.registers.destroyed_refs.iter().any(|&object| {
                    self.s
                        .last_known(object)
                        .is_some_and(|row| self.was_kind(row, filter))
                })
            }
            Condition::Is(names, filter) => {
                // Except for its damage history, what a target was is not kept (`Known` holds
                // no characteristics), so "if it was a [filter]" cannot be asked of one: a
                // definition that would is refused as it compiles (`vellum_card`'s
                // `Malformed::LastKnown`).
                debug_assert!(
                    self.moved(names).next().is_none(),
                    "the last known characteristics of a target the effect moved"
                );
                let objects = self.objects(names);
                !objects.is_empty() && self.passing(objects, filter) == objects
            }
            // The card behind each, whichever way up it is (see CR 708.2). A token has none.
            Condition::CardIs(names, filter) => {
                let (objects, you) = (self.objects(names), self.you());
                !objects.is_empty()
                    && objects.all(|slot| {
                        (self.s.card_def(self.t, slot)).is_some_and(|card| {
                            matches_outside(&filter, card, you, &self.words(), 0)
                        })
                    })
            }
            // See CR 709.4b: the mana cost of a split card off the stack is both halves'.
            Condition::ColoredManaSymbolsAtLeast(names, least) => {
                let objects = self.objects(names);
                !objects.is_empty()
                    && objects.all(|slot| {
                        let values = self.s.copiable(slot);
                        let cost = values.mana_cost(self.t);
                        !values.lacks_mana_cost(self.t)
                            && devotion_symbols(cost, Colors::ALL) >= u32::from(least)
                    })
            }
            Condition::HasSingleTarget(names) => {
                casting::have_a_single_target(self.s, self.objects(names))
            }
            // A permanent is tracked from the turn it enters to that turn's end, in a game
            // with a card that asks (`vellum_kernel`'s `Capability::EnteredThisTurn`).
            Condition::EnteredThisTurn(names) => {
                let objects = self.objects(names);
                !objects.is_empty()
                    && objects.all(|slot| self.s.tracked(Tracker::EnteredThisTurn, slot))
            }
            // A permanent is marked once the triggers of the placement are matched, in a game with
            // a card that asks (`vellum_kernel`'s `Capability::FirstCounters`), so as a trigger
            // reads it the mark tells of an earlier placement.
            Condition::FirstCountersThisTurn(names) => {
                self.none_marked(names, ObjectMarks::COUNTERS_PUT)
            }
            // The definition check admits no kind but +1/+1.
            Condition::FirstCountersOfKindThisTurn(names, _) => {
                self.none_marked(names, ObjectMarks::PLUS_ONE_PUT)
            }
            // A Saga remembers each player who put a lore counter on it this turn, and so does
            // each card exiled with it, in a game with a card that asks (`vellum_kernel`'s
            // `Capability::LorePutBy`). The definition check admits no other kind of counter.
            Condition::PutCounterThisTurn(players, names, _) => {
                let objects = self.objects(names);
                let mut who = self.players(players).in_seat_order();
                !objects.is_empty()
                    && who.any(|by| objects.all(|slot| self.s.lore_put_by(slot, by)))
            }
            // See CR 702.33d: a permanent remembers each kind of cost its spell paid, and one that
            // no spell became remembers none.
            Condition::WasCastWith(names, kind) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.s.paid(slot, kind))
            }
            // See CR 504.1: whether each of the players has drawn a card in their own draw step
            // this turn, counted in a game with a card that asks
            // (`vellum_kernel`'s `Capability::DrewInDrawStep`).
            Condition::DrewInDrawStep(players) => {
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
            // Whether each of the players has done every way of bending this turn, noted in a
            // game with a card that asks (`vellum_kernel`'s `Count::Bends`).
            Condition::BentAll(players) => self.every(players, |s, player| {
                s.counted(self.t, Count::Bends, vellum_card::Span::ThisTurn, player)
                    .to_i64()
                    == i64::from(vellum_card::Act::ALL_BENDS)
            }),
            // Noted as the damage was dealt (`combat::damage::excess_this_turn`).
            Condition::DealtExcessDamage(players) => {
                let named = self.players(players);
                (self.s.with_departed_actors(players, named).in_seat_order()).any(|p| {
                    let span = vellum_card::Span::ThisTurn;
                    let noted = self.s.counted(self.t, Count::ExcessDamaged, span, p);
                    !noted.is_zero()
                })
            }
            // Noted as a permanent entered face down or was turned face up, in a game with a card
            // that asks (`vellum_kernel`'s `Count::FaceDownPlays`).
            Condition::FaceDownPlay(players) => {
                let span = vellum_card::Span::ThisTurn;
                let named = self.players(players);
                (self.s.with_departed_actors(players, named).in_seat_order()).any(|p| {
                    !self
                        .s
                        .counted(self.t, Count::FaceDownPlays, span, p)
                        .is_zero()
                })
            }
            // See CR 102.1: whether the active player is one of `players`.
            Condition::TurnOf(players) => self.players(players).contains(self.s.turn().active()),
            // See CR 506.2: "that player, planeswalkers they control, and battles they
            // protect may be attacked". Read the attackers of this combat only.
            Condition::BeenAttackedThisStep(players) => {
                self.s.turn().step() == vellum_card::TurnStep::DeclareAttackers
                    && self.every(players, |s, player| {
                        s.battlefield()
                            .iter()
                            .any(|&slot| s.defending_player(slot) == Some(player))
                    })
            }
            // See CR 508.6. Noted as attackers were declared (`State::note_attacked_players`).
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                let defenders = self.players(defender);
                (self.players(attacker))
                    .any(|p| defenders.any(|d| self.s.attacked_player(self.t, p, d)))
            }
            // See CR 500.1: where in the turn the game is, and of whose turn.
            Condition::During { turn, point } => {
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
                    }
            }
            Condition::FirstOfTurn(step) => self.s.is_first_of_turn(step),
            // See CR 103.1: "The player chosen to take the first turn is the starting player."
            Condition::StartingPlayer(players) => self
                .players(players)
                .contains(self.s.turn().starting_player()),
            // See CR 726.3: whether each of the players holds the designation.
            Condition::Holds(players, designation) => {
                crate::game::designations::hold(self.s, self.players(players), designation)
            }
            // See CR 701.54c: the Ring emblem's level counts the temptations up to four.
            Condition::RingTempted { players, at_least } => {
                self.every(players, |s, p| s.ring_level(self.t, p) >= at_least)
            }
            // See CR 500.7: an extra turn is one the player begins.
            Condition::TurnsBegun(players, comparison, n) => self.every(players, |s, p| {
                comparison.holds_wide(i64::from(s.turns_begun(p)), i64::from(n))
            }),
            // See CR 309.7: whether each of the players has completed a dungeon.
            Condition::CompletedDungeon(players) => {
                crate::game::dungeon::completed(self.s, self.players(players))
            }
            Condition::CompletedDungeonNamed(players, name) => {
                self.t.dungeon_named(name).is_some_and(|dungeon| {
                    self.every(players, |s, p| s.dungeon_place(p).has_completed(dungeon))
                })
            }
            Condition::CastSpellOfColor(players, colors) => {
                let colors = ColorWords::new(colors).read(&self.words());
                self.players(players)
                    .any(|p| self.s.colors_cast(p).intersects(colors))
            }
            // Noted as each spell became cast (`State::note_spell_kinds`).
            Condition::CastSpellThisTurn(players, filter) => self
                .players(players)
                .any(|p| self.s.cast_spell_kind(self.t, filter, p)),
            // Noted as each attacker was declared (`State::note_attacker_kinds`).
            Condition::AttackedWith(players, filter) => self
                .players(players)
                .any(|p| self.s.attacked_with_kind(self.t, filter, p)),
            Condition::AttackedWithThisCombat(players, filter) => self
                .players(players)
                .any(|p| self.s.attacked_with_kind_this_combat(self.t, filter, p)),
            // Noted as the attack was declared (`State::note_attacked_power`).
            Condition::AttackedWithTotalPower(players, least) => self
                .players(players)
                .any(|p| self.s.attacked_with_total_power(self.t, p, least)),
            // Noted as the damage was dealt (`State::note_damager_kinds`), so a player who has
            // left the game since still counts (see CR 800.4i).
            Condition::DealtCombatDamageBy { players, sources } => {
                let named = self.players(players);
                (self.s.with_departed_actors(players, named).in_seat_order())
                    .any(|p| self.s.dealt_combat_damage_by_kind(self.t, sources, p))
            }
            Condition::DealtCombatDamageWith { players, sources } => {
                let named = self.players(players);
                (self.s.with_departed_actors(players, named).in_seat_order())
                    .any(|p| self.s.dealt_combat_damage_with_kind(self.t, sources, p))
            }
            // Noted as each permanent entered (`State::note_entry_kinds`).
            Condition::EnteredThisTurnUnder {
                players,
                filter,
                another,
            } => self
                .players(players)
                .any(|p| self.entered_under(p, filter, another)),
            // Noted as each was sacrificed (`State::note_sacrificed_kinds`).
            Condition::SacrificedThisTurn(players, filter) => self
                .players(players)
                .any(|p| self.s.sacrificed_kind(self.t, filter, p)),
            // Noted as each creature was tapped (`vellum_kernel`'s `Memo::CrewedByKinds`), and
            // asked of a Vehicle that has left as it last existed (see CR 608.2h).
            Condition::CrewedThisTurnBy(filter) => {
                let kinds = match self.source() {
                    Some(vehicle) => self.s.crewer_kinds(vehicle.slot),
                    None => (self.subject.of.source)
                        .and_then(|vehicle| self.s.last_known(vehicle))
                        .map_or(L::Count::ZERO, |row| row.crewer_kinds),
                };
                State::<L>::crewed_by_kind(self.t, filter, kinds)
            }
            Condition::ShareNameAtLeast { among, count } => self.share_name_at_least(*among, count),
            Condition::ShareCardType(objects) => self.share_card_type(objects),
            Condition::FirstCastThisTurn {
                filters,
                besides_this,
            } => self.first_cast(filters, besides_this),
            // Remembered by the spell as it became cast (`casting::steps::counts`).
            Condition::AsCast(condition) => self.held_as_cast(condition),
            // See CR 701.42a (`actions::meld`).
            Condition::MeldPair(partner) => self.meld_pair(partner).is_some(),
            Condition::HasChosenName(names) => self.has_chosen_name(names),
            Condition::Not(condition) => !self.try_holds(condition)?,
            Condition::All(conditions) => {
                for condition in conditions {
                    if !self.try_holds(condition)? {
                        return Ok(false);
                    }
                }
                true
            }
            Condition::Any(conditions) => {
                for condition in conditions {
                    if self.try_holds(condition)? {
                        return Ok(true);
                    }
                }
                false
            }
        })
    }

    /// Whether `condition` held as the resolving spell became cast, or the spell that became the
    /// permanent whose enters ability this is. A copy of a spell remembers nothing, since it was
    /// not cast (see CR 707.10). The answer never changes, and an ability with it as its
    /// intervening "if" triggered only because it held, so it still does once the permanent has
    /// left (see CR 603.4).
    #[cold]
    #[inline(never)]
    fn held_as_cast(&self, condition: &Condition) -> bool {
        let of = &self.subject.of;
        let Some(source) = self.source() else {
            let ability = crate::stack::trigger::ability(self.t, of);
            return ability.kind() == crate::card::AbilityKind::Triggered
                && matches!(ability.condition(), Some(Condition::AsCast(asked)) if *asked == condition);
        };
        (self.s).held_as_cast(self.t, source.slot, of.card, of.face, condition)
    }

    /// Whether two of the objects `names` names have a card type in common. Each token of a
    /// stack is an object like the others.
    fn share_card_type(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        let types = |slot| self.s.types(self.t, slot);
        objects.any(|slot| self.s.multiplicity(slot) > 1)
            || objects
                .any(|one| objects.any(|other| other != one && types(one).intersects(types(other))))
    }

    /// Whether the object the cost took was what `filter` asks for as it last existed on the
    /// battlefield (its card types and subtypes, with those that effects gave it then, and
    /// whether it was modified or suspected): the row kept as
    /// it left ([CR 608.2h]). A definition asks nothing else of it (`vellum_card`'s check).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    fn paid_was(&self, filter: Filter) -> bool {
        let Some(row) = self.paid_object().and_then(|paid| self.s.last_known(paid)) else {
            return false;
        };
        self.was_kind(row, filter)
    }

    /// Whether `row` says of its permanent what `filter` asks: its card types, supertypes and
    /// subtypes, and whether it was modified or suspected.
    fn was_kind(&self, row: &vellum_kernel::state::LastKnown<L>, filter: Filter) -> bool {
        if let Filter::Types(types) = filter {
            row.derived.types.intersects(types)
        } else if let Filter::Supertypes(supertypes) = filter {
            row.derived.supertypes.intersects(supertypes)
        } else if let Filter::SubtypeWord(word) = filter {
            (row.derived.subtypes).contains(self.t.subtypes(), word.read(&self.words()))
        } else if matches!(filter, Filter::Modified) {
            row.was_modified()
        } else if matches!(filter, Filter::Suspected) {
            row.was_suspected()
        } else if let Filter::Not(filter) = filter {
            !self.was_kind(row, *filter)
        } else if let Filter::All(filters) = filter {
            filters.iter().all(|&f| self.was_kind(row, f))
        } else if let Filter::AnyOf(filters) = filter {
            filters.iter().any(|&f| self.was_kind(row, f))
        } else {
            unreachable!("the card's check refuses another filter of what a cost took")
        }
    }

    /// Whether a permanent that `filter` accepted entered under `player`'s control this turn,
    /// with `another` one that is not the ability's source: a second one entered, or the one
    /// that did is not the source. A source that has left remembers nothing, and the answer
    /// was true as the ability triggered.
    fn entered_under(&self, player: Seat, filter: &Filter, another: bool) -> bool {
        let (once, again) = self.s.entry_kind(self.t, filter, player);
        if !another {
            return once;
        }
        again
            || once
                && self.source().is_none_or(|source| {
                    !self.s.first_to_enter(self.t, source.slot, player, filter)
                })
    }

    /// Whether the spell the ability triggered on was, for one of `filters`, the first its
    /// caster cast this turn, or with `besides_this` the second where the first became the
    /// ability's source.
    fn first_cast(&self, filters: &[Filter], besides_this: bool) -> bool {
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
    fn every(&self, players: Players, test: impl Fn(&State<L>, Seat) -> bool) -> bool {
        let who = self.players(players);
        let mut each = who.in_seat_order().peekable();
        each.peek().is_some() && each.all(|p| test(self.s, p))
    }

    /// "If you controlled it" uses the same controller as "its controller".
    /// A moved target has a saved row. For the objects the last instruction
    /// moved, the controller is in the resolution's registers. After exile the
    /// owner can be a different player ([CR 608.2h]): "if it’s no longer in
    /// that zone ... the effect uses the object’s last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    fn was_controlled_by(&self, names: Objects, players: &Players) -> bool {
        let who = self.players(*players);
        let mut moved = self.moved(names).peekable();
        if moved.peek().is_some() {
            return moved.all(|known| who.contains(known.controller));
        }
        let objects = self.objects(names);
        !objects.is_empty()
            && objects.all(|slot| who.contains(self.controller(slot, names == Objects::Those)))
    }

    /// [`Condition::AnyWasControlledBy`](vellum_card::Condition::AnyWasControlledBy): one of
    /// the objects was, read as [`Self::was_controlled_by`] reads each (see CR 608.2h).
    fn any_was_controlled_by(&self, names: Objects, players: &Players) -> bool {
        let who = self.players(*players);
        let mut moved = self.moved(names).peekable();
        if moved.peek().is_some() {
            return moved.any(|known| who.contains(known.controller));
        }
        self.objects(names)
            .any(|slot| who.contains(self.controller(slot, names == Objects::Those)))
    }

    /// Whether the object in `slot` was cast: a permanent remembers it, and a spell on the stack
    /// that is no copy was, which "enters with eight counters on it if you cast it" asks of a
    /// permanent that has yet to enter (see
    /// [CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)). A copy of a spell
    /// "isn't cast" (see [CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)), but
    /// a copy of a card that was cast remembers that it was (see
    /// [CR 707.12](https://yawgatog.com/resources/magic-rules/#R70712)). A spell taken from
    /// the player who cast it was not cast by its controller.
    fn was_cast(&self, slot: L::Slot) -> bool {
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
    fn is_a_token(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        if objects.is_empty() && names == Objects::This {
            let source = self.subject.of.source;
            return source
                .and_then(|r| self.s.last_known(r))
                .is_some_and(vellum_kernel::state::LastKnown::is_token);
        }
        !objects.is_empty() && objects.all(|slot| self.s.object(slot).is_token())
    }
}
