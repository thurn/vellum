//! Whether a condition of a card's ability holds in the current scene, under the rules the
//! parent declares.
//!
//! Implements: none. Reads conditions under the rules the modules they cite declare.

use vellum_card::mana::devotion_symbols;
use vellum_card::{ColorWords, Colors, Condition, CounterKind, Filter, Objects, Players};
use vellum_kernel::Number as _;
use vellum_kernel::mana_memory::marks::ManaMark;
use vellum_kernel::memos::{AbilityKey, Met, ObjectMarks};

use crate::casting;
use crate::filter::matches_outside;
use crate::fixed::Full;
use crate::interpret::keyword;
use crate::layout::Layout;
use crate::state::{AttackTarget, Count, State};

use super::Scene;

mod as_cast;
mod cast_another;
mod clash;
mod has_granted;
mod helpers;
mod opponents;
mod past_controllers;
mod share_color;
mod spell_targets;

impl<L: Layout> Scene<'_, L> {
    /// Whether `condition` holds.
    pub(crate) fn holds(&self, condition: &Condition) -> bool {
        self.try_holds(condition).unwrap_or(false)
    }

    /// Reads a resolving condition, where an unrepresentable quantity stalls the layout.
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
            Condition::SharesProducedColor(objects) => self.shares_produced_color(objects),
            Condition::WonClash => self.won_clash(),
            Condition::CycledThisNameAtLeast(n) => {
                let of = &self.subject.of;
                self.s.times_cycled(self.t, of.controller.seat(), of.card) >= n
            }
            Condition::OneSourceDealtAtLeast(n) => {
                let you = self.subject.of.controller.seat();
                self.s.one_source_dealt(you, n.into())
            }
            Condition::CastAnotherOfThisName => self.cast_another_of_this_name(),
            Condition::CastAnother(filter) => self.cast_another(filter),
            Condition::RolledAtLeast(n) => self.triggered_die_result() >= i64::from(n),
            Condition::RemovedLoyaltyAtLeast(n) => {
                self.subject.info.amount.to_i64() >= i64::from(n)
            }
            // Answered as the cost was paid (`casting::parts::source`).
            Condition::UnattachedFrom(_) => self.x != L::Count::ZERO,
            Condition::ActivationCostHasX => self.triggering_cost_has_x(),
            Condition::ActivationCostHasTap => self.triggering_cost_has_tap(),
            // The trigger on your cast recorded the player who helped (`entered::cast_player`).
            Condition::AnotherPlayerSpentManaToCast => self.event_player() != self.you(),
            // The exploit ability noted it on the trigger (`State::note_exploited`).
            Condition::ExploitedByThis => self.subject.info.by_own_exploit(),
            // Noted as the permanent left (`stack::trigger::look_back`).
            Condition::Sacrificed(_) => self.subject.info.was_sacrificed(),
            // Noted on arrival (`arrive::arrive`), before enters triggers check their condition.
            Condition::EnteredWithThisAbility => self
                .subject
                .info
                .object
                .filter(|&entered| self.s.is_current(entered))
                .zip(self.subject.of.source)
                .zip(self.subject.of.ability.face_ability())
                .is_some_and(|((entered, source), ability)| {
                    self.s.entered_with_ability(
                        entered,
                        source,
                        self.subject.of.card,
                        ability.number(),
                    )
                }),
            Condition::DealtDamageToPlayer => self.registers.player_damaged,
            Condition::PowerBecameThisWay(n) => self.power_became(n.into()),
            Condition::PlacedSticker(kind) => {
                self.subject.info.amount == L::Count::from(kind as u8)
            }
            Condition::SearchedLibraryThisWay => self.registers.searched_library,
            Condition::Paid(kind) => self.paid(kind),
            // See CR 732.1: the game has day or night, or neither.
            Condition::GuessedInDraft(card) => self.t.draft_notes(self.you(), card).guessed,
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
            Condition::StartedTurnUntapped(names) => {
                let objects = self.objects(names);
                !objects.is_empty()
                    && objects.all(|slot| {
                        self.s.object(slot).on_battlefield() && self.s.began_turn_untapped(slot)
                    })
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
            // "If it was cast", by any player: a spell another player took was still cast. A
            // source or a triggering permanent that has left is asked of its row, as above.
            Condition::WasCast(Objects::This) if self.source().is_none() => {
                (self.subject.of.source)
                    .and_then(|source| self.s.last_known(source))
                    .is_some_and(vellum_kernel::state::LastKnown::was_cast_by_anyone)
            }
            Condition::WasCast(Objects::TriggeredOn)
                if self.objects(Objects::TriggeredOn).is_empty() =>
            {
                (self.subject.info.object)
                    .and_then(|object| self.s.last_known(object))
                    .is_some_and(vellum_kernel::state::LastKnown::was_cast_by_anyone)
            }
            Condition::WasCast(names) => {
                let objects = self.objects(names);
                !objects.is_empty() && objects.all(|slot| self.was_cast_by_anyone(slot))
            }
            // "If you cast it from your hand", of a creature of yours that has left before the
            // ability resolves (see CR 603.4).
            Condition::CastFrom(Objects::TriggeredOn, zone)
                if self.objects(Objects::TriggeredOn).is_empty() =>
            {
                self.departed_triggered_on_cast_from(zone)
            }
            Condition::Is(Objects::TriggeredOn, filter)
                if let Some(holds) = self.departed_triggered_on_counters_pass(&filter) =>
            {
                holds
            }
            Condition::Is(Objects::TriggeredOn, Filter::Owned(players))
                if self.objects(Objects::TriggeredOn).is_empty() =>
            {
                self.departed_triggered_on_owned_by(players)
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
            // "If it wasn't cast", by any player. See CR 707.10: "a copy of a spell isn't cast".
            // What has left since held this as the ability triggered, and how it entered does not
            // change (see CR 603.4: "it checks the stated condition again as it resolves").
            Condition::EnteredUncast => {
                let entered = self.objects(Objects::TriggeredOn);
                entered.all(|slot| !self.s.was_cast_by_anyone(slot))
            }
            // "If it entered from your graveyard or you cast it from your graveyard": the
            // permanent remembers where it came from, in a game with a card that asks
            // (`vellum_kernel`'s `Capability::RemembersEntryZone`), and who cast its spell
            // (`Capability::RemembersCast`), even when another player took control of the spell
            // or permanent. Read as the ability triggers; what has left since held then, and how
            // it entered does not change (see CR 603.4: "it checks the stated condition again as
            // it resolves").
            Condition::EnteredOrCastFromYour(zone) => {
                let you = self.you();
                self.objects(Objects::TriggeredOn).all(|slot| {
                    self.s.object(slot).owner() == Some(you)
                        && (self.s.entered_from(slot) == Some(zone)
                            || self.s.cast_from(slot) == Some(zone)
                                && self.s.caster_of_permanent(slot) == Some(you))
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
            Condition::HasGranted { object, ability } => self.has_granted(object, ability),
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
            // The creature that died, as it last was (see CR 608.2h): "the effect uses the object's
            // last known information." Asked as it triggers and as it resolves (see CR 603.4).
            Condition::WasBlockingAtDeath => self
                .departed_triggered_on_row()
                .is_some_and(vellum_kernel::state::LastKnown::was_blocking),
            // A permanent stays monstrous until it leaves the battlefield (see CR 701.37b). A
            // source that has left is asked of its last known information (see CR 608.2h).
            Condition::Monstrous(Objects::This) if self.source().is_none() => {
                (self.subject.of.source)
                    .and_then(|source| self.s.last_known(source))
                    .is_some_and(vellum_kernel::state::LastKnown::is_monstrous)
            }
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
            Condition::AttackingThatPlayerAlone(names) => self.attacks_that_player_alone(names),
            Condition::DefenderAtMaxOpponentLife => self.defender_at_max_opponent_life(),
            // See CR 506.5 and see CR 603.10a. Asked only as the ability triggers, while everything
            // that dies with the creature is still on the battlefield.
            Condition::FoughtAlone(names) => {
                let objects = self.objects(names);
                !objects.is_empty()
                    && objects.all(|slot| {
                        self.s.is_attacking_alone(slot) || self.s.is_blocking_alone(slot)
                    })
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
            // Asked of the creature that triggered the ability by its reference, which its note
            // names still once it has left (see CR 608.2h).
            Condition::HadToAttackThisCombat(Objects::TriggeredOn) => {
                (self.subject.info.object).is_some_and(|object| self.s.had_to_attack(object))
            }
            Condition::HadToAttackThisCombat(names) => {
                let objects = self.objects(names);
                !objects.is_empty()
                    && objects.all(|slot| self.s.had_to_attack(self.s.object_ref(slot)))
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
            Condition::FoughtThisTurn(names) => {
                (self.objects(names)).any(|slot| self.s.has_met_for_all(self.t, slot, Met::Fought))
            }
            Condition::ReceivedExcessThisTurn(names) => (self.objects(names))
                .any(|slot| self.s.has_met_for_all(self.t, slot, Met::ReceivedExcess)),
            // A permanent stays renowned until it leaves the battlefield (see CR 702.112b). A
            // source that has left is asked of its last known information (see CR 608.2h).
            Condition::Renowned(Objects::This) if self.source().is_none() => {
                let row = (self.subject.of.source).and_then(|source| self.s.last_known(source));
                row.is_some_and(vellum_kernel::state::LastKnown::was_renowned)
            }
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
            // "If it enlisted a creature this combat", asked again as the ability resolves (see CR
            // 603.4). What is noted names the attacker as it was, so it answers for one that has left
            // too (see CR 608.2h).
            Condition::Is(
                names @ (Objects::This | Objects::TriggeredOn),
                filter @ (Filter::EnlistedThisCombat | Filter::Not(&Filter::EnlistedThisCombat)),
            ) => {
                let attacker = if names == Objects::This {
                    self.subject.of.source
                } else {
                    self.subject.info.object
                };
                attacker.is_some_and(|attacker| {
                    self.s.enlisted_this_combat(attacker) == (filter == Filter::EnlistedThisCombat)
                })
            }
            // "If it was turned face up this turn", which is noted of the permanent as it was.
            Condition::Is(
                names @ (Objects::This | Objects::TriggeredOn),
                filter @ (Filter::TurnedUpThisTurn | Filter::Not(&Filter::TurnedUpThisTurn)),
            ) => {
                let permanent = if names == Objects::This {
                    self.subject.of.source
                } else {
                    self.subject.info.object
                };
                permanent.is_some_and(|permanent| {
                    self.s.turned_up_this_turn(permanent) == (filter == Filter::TurnedUpThisTurn)
                })
            }
            // "If it was blocked this turn", which is noted of the creature as it was.
            Condition::Is(
                names @ (Objects::This | Objects::TriggeredOn),
                filter @ (Filter::WasBlockedThisTurn | Filter::Not(&Filter::WasBlockedThisTurn)),
            ) => self.was_blocked(names) == Some(filter == Filter::WasBlockedThisTurn),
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
            // "If it's controlled by the chosen player and if it targets you", of a target spell or
            // ability.
            Condition::Is(names @ Objects::Target(_), filter) if filter.reads_spell_targets() => {
                self.on_stack_is(names, filter)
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
            // "Whenever you discard a card, if it has madness": of the card as it was in the hand.
            Condition::Is(Objects::TriggeredOn, Filter::HasMadness)
                if let Some(had) = self.discarded_card_had_madness() =>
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
            // "If it has counters on it", asked of a source that has left the battlefield: the
            // counters it last had there (see CR 608.2h).
            Condition::Is(Objects::This, Filter::WithCounter(kind))
                if self.departed_permanent(Objects::This).is_some() =>
            {
                (CounterKind::ALL.iter())
                    .filter(|&&each| kind.is_none_or(|kind| kind == each))
                    .any(|&each| self.departed_source_counters(each) > 0)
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
            Condition::ReturnedLandHadNonbasicType => self.returned_land_had_nonbasic_type(),
            Condition::Is(Objects::Sacrificed, filter) => self.sacrificed_are(filter),
            // "If a land was destroyed this way": last-known battlefield characteristics of the
            // permanents that left the battlefield due to destruction (see CR 608.2h).
            Condition::Is(Objects::DestroyedBySpell, filter) => {
                self.any_was(&self.registers.destroyed_refs, filter)
            }
            Condition::RolledDoubles => {
                self.registers.die_group.distinct < self.registers.die_group.results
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
                // "Shares a card type with" reads the other objects' types as X.
                let x = (filter.shares_card_type_with())
                    .map_or(0, |others| u32::from(self.types_among(others).0));
                !objects.is_empty()
                    && objects.all(|slot| {
                        (self.s.card_def(self.t, slot)).is_some_and(|card| {
                            matches_outside(&filter, card, you, &self.words(), x)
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
            Condition::TargetsControlledCommander(names) => {
                self.targets_controlled_commander(names)
            }
            Condition::WouldDestroy { spell, objects } => self.would_destroy(spell, objects)?,
            Condition::ControlsNoneOf(names) => self.controls_none_of(names),
            Condition::EnteredThisTurn(names) => self.entered_this_turn(names),
            Condition::StrictlyGreatestPower(names) => self.strictly_greatest_power(names),
            Condition::CameUnderControlThisTurn => self.came_under_control_this_turn(),
            // See CR 302.6: the mark is on each permanent, creature or not, from when it enters or
            // changes controller until its controller's next turn begins.
            Condition::ControlledSinceYourTurnBegan => {
                self.sole(Objects::This).is_some_and(|slot| {
                    let object = self.s.object(slot);
                    object.on_battlefield() && !object.is_summoning_sick()
                })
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
            Condition::DrewInDrawStep(players) => self.drew_in_draw_step(players),
            // Whether each of the players has done every way of bending this turn, noted in a
            // game with a card that asks (`vellum_kernel`'s `Count::Bends`).
            Condition::BentAll(players) => self.every(players, |s, player| {
                s.counted(self.t, Count::Bends, vellum_card::Span::ThisTurn, player)
                    .to_i64()
                    == i64::from(vellum_card::Act::ALL_BENDS)
            }),
            Condition::DealtExcessDamage(players) => self.dealt_excess_damage(players),
            Condition::FaceDownPlay(players) => self.face_down_play(players),
            // See CR 102.1: whether the active player is one of `players`.
            Condition::TurnOf(players) => self.players(players).contains(self.s.turn().active()),
            // Noted as the turn began (`State::begin_turn`).
            Condition::HadNoCardsInHandAtTurnStart(players) => self.every(players, |s, player| {
                s.turn_flagged(vellum_kernel::trackers::TurnFlag::BeganEmptyHanded, player)
            }),
            Condition::BeganAsMonarch(players) => self.every(players, |s, player| {
                s.turn_flagged(vellum_kernel::trackers::TurnFlag::BeganAsMonarch, player)
            }),
            Condition::DamageHistory(damage) => self.dealt_damage_by(damage),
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
            // See CR 103.2a: what "you" had left after setting aside the sideboard.
            Condition::CardsAboveInGraveyard(objects, filter, n) => {
                self.cards_above_in_graveyard(objects, *filter, n)
            }
            Condition::CardDirectlyAboveInGraveyard(objects, filter) => {
                self.card_directly_above_in_graveyard(objects, *filter)
            }
            Condition::StartingDeckAtLeast(n) => {
                self.s.starting_deck_len(self.t, self.you()) >= usize::from(n)
            }
            Condition::ChosenColorMostCommon => (self.subject.of.source)
                .is_some_and(|source| self.s.chosen_color_most_common(self.t, source)),
            // See CR 105.2: a permanent of several colors counts for each.
            Condition::MostCommonColor(color) => {
                self.s.most_common_colors(self.t).intersects(color)
            }
            // See CR 500.7: whether an effect gave the active player this turn.
            Condition::IsExtraTurn => self.s.turn().is_extra_turn(),
            Condition::BeenAttackedThisStep(players) => self.been_attacked_this_step(players),
            Condition::DeclareAttackersWithMultipleDefenders => self.attacking_several_opponents(),
            // See CR 508.6. Noted as attackers were declared (`State::note_attacked_players`).
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                let defenders = self.players(defender);
                (self.players(attacker))
                    .any(|p| defenders.any(|d| self.s.attacked_player(self.t, p, d)))
            }
            Condition::AttackedYouLastTurn(_)
            | Condition::AttackedPlayerThisTurnWith { .. }
            | Condition::AttackedYouThisCombat(_)
            | Condition::HigherLifeThanAnotherOpponent(_) => self.of_opponents(*condition),
            Condition::During { turn, point } => self.is_during(turn, point),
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
            // See CR 508.6: an attack on the player, not on a permanent of theirs.
            Condition::AttackingDesignation(designation) => self.attacking_holder(designation),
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
            Condition::SameColors(objects) => self.same_colors(objects),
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
}
