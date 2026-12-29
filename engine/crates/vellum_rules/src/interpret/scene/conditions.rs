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
use crate::interpret::keyword;
use crate::layout::Layout;
use crate::state::{AbilityTarget, AttackTarget, Count, State};

use super::Scene;

mod as_cast;
mod cast_another;
mod clash;
mod opponents;
mod past_controllers;
mod share_color;
mod spell_targets;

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

    /// Whether this permanent's current power exceeds every other creature's power (see
    /// [CR 608.2h]). A departed permanent uses its last known power, and a negative power compares
    /// as a negative number (see [CR 107.1b]).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    #[cold]
    #[inline(never)]
    fn strictly_greatest_power(&self, names: Objects) -> bool {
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
            Condition::Did | Condition::DidEach | Condition::WonFlip => self.registers.outcome.did,
            Condition::WonClash => self.won_clash(),
            Condition::CycledThisNameAtLeast(n) => {
                let of = &self.subject.of;
                self.s.times_cycled(self.t, of.controller.seat(), of.card) >= n
            }
            Condition::CastAnotherOfThisName => self.cast_another_of_this_name(),
            Condition::CastAnother(filter) => self.cast_another(filter),
            Condition::RolledAtLeast(n) | Condition::RemovedLoyaltyAtLeast(n) => {
                self.subject.info.amount.to_i64() >= i64::from(n)
            }
            // Answered as the cost was paid (`casting::parts::source`).
            Condition::UnattachedFrom(_) => self.x != L::Count::ZERO,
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
            // CR 107.1b: "If a calculation or comparison needs to use a negative value, it does so."
            // A tally kept as yes or no is read from its flag (`scene::amounts::tally`).
            Condition::Compare(left, comparison, right)
                if let Some(holds) = self.tally_flag_test(left, comparison, right) =>
            {
                holds
            }
            Condition::Compare(left, comparison, right) => {
                comparison.holds_wide(self.value(left)?, self.value(right)?)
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
                !objects.is_empty() && objects.all(|slot| self.s.cast_from_own(slot) == Some(zone))
            }
            // "If it entered from your graveyard or you cast it from your graveyard": the
            // permanent remembers where it came from, in a game with a card that asks
            // (`vellum_kernel`'s `Capability::RemembersEntryZone`). Read as the ability triggers;
            // what has left since held then, and how it entered does not change (see CR 603.4:
            // "it checks the stated condition again as it resolves"). "You cast it": the permanent
            // of a spell enters under its caster's control (see CR 608.3a), and a card of yours
            // that an opponent cast from your graveyard is not one you cast.
            Condition::EnteredOrCastFromYour(zone) => {
                let you = self.you();
                self.objects(Objects::TriggeredOn).all(|slot| {
                    self.s.object(slot).owner() == Some(you)
                        && (self.s.entered_from(slot) == Some(zone)
                            || self.s.was_cast(slot)
                                && self.s.cast_from(slot) == Some(zone)
                                && self.s.controller(slot) == you)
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
            Condition::AttackedAlongside(names, others) => self.attacked_alongside(names, others),
            Condition::AttackedBattleThisTurn(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.s.attacked_battle_this_turn(slot))
            }
            Condition::DealtCombatDamageToCreatureThisTurn(names) => self
                .objects(names)
                .any(|slot| self.s.combat_damaged_creature(slot)),
            Condition::DamagedAnotherCreatureThisTurn(names) => self
                .objects(names)
                .any(|slot| self.s.damaged_another_creature(slot)),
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
            Condition::PairedWithSoulbond(names) => {
                let objects = self.objects(names);
                !objects.is_empty()
                    && objects.all(|slot| keyword::with_soulbond(self.s, self.t, slot))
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
            // "If it's attacking the player with the most life", asked again of a source that has
            // left: it was attacking the player its trigger recorded (see CR 508.5).
            Condition::Is(Objects::This, Filter::AttackingPlayer(&players @ Players::MostLife))
                if self.source().is_none() =>
            {
                self.gone_source_attacked(players)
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
            // "If that spell targets only this creature", asked as a cast trigger triggers and
            // again as it resolves (see CR 603.4). A spell that has left the stack is read as
            // it last was (see CR 608.2h).
            Condition::Is(Objects::TriggeredOn, Filter::Targets { what, only }) => {
                self.triggering_spell_targets(what, only)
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
            // See CR 608.2h: "including the source of the ability itself ... the effect
            // uses the object's last known information." Only test characteristics here:
            // an effect cannot act on the card in its new zone (see CR 400.7).
            Condition::Is(names @ (Objects::This | Objects::TriggeredOn), filter)
                if vellum_kernel::last_known::reads_characteristics(&filter)
                    && let Some(object) = self.departed_permanent(names)
                    && let Some(row) = self.s.last_known(object) =>
            {
                crate::departed::departed_matches(
                    self.s,
                    self.t,
                    filter,
                    (object.slot, row),
                    self.you(),
                    &self.words(),
                )
            }
            // "If the sacrificed permanent was a Vehicle". See CR 608.2h: "the effect uses the
            // object’s last known information."
            Condition::Is(Objects::Paid(_), filter) if self.paid_gone() => self.paid_was(filter),
            Condition::Is(Objects::Sacrificed, filter) => self.sacrificed_are(filter),
            // "If a land was destroyed this way": last-known battlefield characteristics of the
            // permanents that left the battlefield due to destruction (see CR 608.2h).
            Condition::Is(Objects::DestroyedBySpell, filter) => {
                self.any_was(&self.registers.destroyed_refs, filter)
            }
            Condition::ExiledMatching(filter) => {
                self.any_was(&self.registers.exiled_permanents, filter)
            }
            Condition::Is(names @ (Objects::Discarded | Objects::DiscardedBy(_)), filter) => {
                self.discarded_is(names, filter)
            }
            Condition::Is(names, filter) => {
                // The definition check rejects filters on moved targets (`Malformed::LastKnown`).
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
                casting::have_a_single_target(self.s, self.objects(names), self.abilities(names))
            }
            Condition::EnteredThisTurn(names) => self.entered_this_turn(names),
            Condition::StrictlyGreatestPower(names) => self.strictly_greatest_power(names),
            Condition::CameUnderControlThisTurn => self
                .objects(Objects::This)
                .sole()
                .is_some_and(|slot| self.s.came_under_control_this_turn(slot)),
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
            Condition::ReceivedCounterThisTurn(names) => self.received_counter(names),
            // Noted after the triggers of the tap are matched, as counters are.
            Condition::FirstTimeTappedThisTurn(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && !objects.any(|slot| self.s.became_tapped(self.t, slot))
            }
            Condition::PutCounterThisTurn(players, names, _) => self.lore_put(players, names),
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
            // Noted as the turn began (`State::begin_turn`).
            Condition::HadNoCardsInHandAtTurnStart(players) => self.every(players, |s, player| {
                s.turn_flagged(vellum_kernel::trackers::TurnFlag::BeganEmptyHanded, player)
            }),
            // See CR 201.2a: "Two or more objects have the same name if they have at least one name
            // in common".
            Condition::PlayerCastSameNameThisTurn(players, objects) => {
                let objects = self.objects(*objects);
                self.every(players, |s, player| {
                    objects.any(|slot| s.player_cast_name(self.t, player, s.names_of(self.t, slot)))
                })
            }
            // See CR 305.2a: the lands "you" have played this turn.
            Condition::PlayedLandThisTurn => self.s.player(self.you()).lands_played() > 0,
            // See CR 500.7: whether an effect gave the active player this turn.
            Condition::IsExtraTurn => self.s.turn().is_extra_turn(),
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
            Condition::AttackedYouLastTurn(_)
            | Condition::AttackedYouThisCombat(_)
            | Condition::HigherLifeThanAnotherOpponent(_) => self.of_opponents(*condition),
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
            Condition::IsPlayer(who, of) => self.every(who, |_, p| self.players(of).contains(p)),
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
            Condition::BegunExtraTurnThisGame(players) => {
                self.every(players, State::has_begun_extra_turn)
            }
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
            Condition::AttackedWithThis(players) => self.attacked_with_this(players),
            // Counted as the attack was declared (`State::note_attackers_matching`), and noted as
            // each counter was put (`State::note_countered_kinds`). A player who has left the game
            // since still did it (see CR 800.4i).
            Condition::AttackedWithAtLeast(players, filter, least) => {
                let named = self.players(players);
                (self.s.with_departed_actors(players, named).in_seat_order())
                    .any(|p| (self.s).attacked_with_at_least(self.t, filter, least, p))
            }
            Condition::PutCounterOnThisTurn(players, filter) => {
                let named = self.players(players);
                (self.s.with_departed_actors(players, named).in_seat_order())
                    .any(|p| self.s.put_counter_on_kind(self.t, filter, p))
            }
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
            Condition::DealtCombatDamageByThis(players) => self.dealt_combat_damage_to(players),
            Condition::DealtCombatDamageWithTypeOfThis => self.dealt_damage_with_own_type(),
            // Noted as each permanent entered (`State::note_entry_kinds`).
            Condition::EnteredThisTurnUnder {
                players,
                filter,
                another,
            } => self
                .players(players)
                .any(|p| self.entered_under(p, vellum_card::Span::ThisTurn, filter, another)),
            // The same, kept as the turn ended (`State::begin_turn`).
            Condition::EnteredLastTurnUnder {
                players,
                filter,
                another,
            } => self
                .players(players)
                .any(|p| self.entered_under(p, vellum_card::Span::LastTurn, filter, another)),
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
            Condition::AllShareCardType(objects) => self.all_share_card_type(objects),
            Condition::ShareColor(objects) => self.share_color(objects),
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

    /// Whether the object the cost took was what `filter` asks for as it last existed where the cost
    /// took it from, the battlefield or, for a discarded card, the hand (its card types and subtypes, with those that effects gave it then, and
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

    /// Whether a permanent that `filter` accepted entered under `player`'s control in the turn
    /// `span` names, with `another` one that is not the ability's source: a second one entered, or the one
    /// that did is not the source. A source that has left remembers nothing, and the answer
    /// was true as the ability triggered.
    fn entered_under(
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
        !objects.is_empty() && objects.all(|slot| self.s.object(slot).is_token_permanent())
    }
}
