//! Recovering amounts from the last known information of sources and objects that
//! triggered abilities (see the rules on the individual queries).
//! Implements: none. Reads the snapshots kept for resolving abilities.

use vellum_card::{Amount, Colors, Filter, Objects, Players, Stat};
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::last_known::asks_of_attackers;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::state::{LastKnown, Zone};

use super::{Layout, Scene, color_count};
use crate::bitboard::Bitboard;
use crate::departed::departed_matches_x;
use crate::layout::Queue as _;
use crate::query::Copiable;
use crate::table::Capability;

impl<L: Layout> Scene<'_, L> {
    /// [`vellum_card::Amount::BasePower`]: the base power of `objects`, or, of the ability's own
    /// source or the object it triggered on once that has left, the one it had as it last existed on
    /// the battlefield (see CR 208.4b, see CR 608.2h).
    pub(super) fn base_power_of(&self, objects: Objects) -> i64 {
        if objects == Objects::This && self.objects(Objects::This).is_empty() {
            self.departed_this(|row| row.base_power.to_i64())
        } else if objects == Objects::TriggeredOn && self.reads_departed(objects) {
            self.departed_triggered_on(|row| row.base_power.to_i64())
        } else {
            self.total(
                objects,
                |scene, slot| scene.s.base_power(scene.t, slot).to_i64(),
                |_| 0,
            )
        }
    }

    /// The permanent that a "put into a graveyard from the battlefield" ability asks about, as it
    /// last existed there. The ability carries the card the permanent became (see CR 400.7e), so
    /// "that artifact's mana value" is read from the permanent's row and not from the card
    /// (see [CR 603.10a]): "Some zone-change triggers look back in time." `None` for any other
    /// ability and any other objects. A delayed ability carries the permanent itself.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    #[cold]
    #[inline(never)]
    pub(super) fn of_what_left_for_the_graveyard(
        &self,
        objects: Objects,
    ) -> Option<&vellum_kernel::state::LastKnown<L>> {
        if objects != Objects::TriggeredOn || self.subject.info.carries_group() {
            return None;
        }
        let trigger = crate::stack::trigger::ability(self.t, &self.subject.of).trigger()?;
        if trigger.delayed || !trigger.event.to_graveyard_from_battlefield() {
            return None;
        }
        self.s.last_known_before(self.subject.info.object?)
    }

    /// The value of `amount`, one of those [`Scene::of_what_left_for_the_graveyard`] is asked
    /// for, read from the permanent's row. Zero for any other.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "the caller's arm names the amounts that a permanent's row answers"
    )]
    pub(super) fn left_for_the_graveyard_number(&self, amount: Amount) -> i64 {
        let Some(row) = self.of_what_left_for_the_graveyard(Objects::TriggeredOn) else {
            return 0;
        };
        match amount {
            Amount::Power(_) => row.derived.power.to_i64(),
            Amount::Toughness(_) => row.derived.toughness.to_i64(),
            Amount::BasePower(_) => row.base_power.to_i64(),
            Amount::ManaValue(_) => row.mana_value.to_i64(),
            Amount::ColorsOf(_) => color_count(row.derived.colors),
            Amount::Counters(_, kind) => row.counters.get(kind).to_i64(),
            Amount::AllCounters(_) => row.counters.total().to_i64(),
            _ => 0,
        }
    }

    /// [`vellum_card::Amount::ChosenColorsOf`]: how many of the two colors the source chose as
    /// it entered `objects` are, a spell that has left the stack as it last was there
    /// (see CR 608.2h). The source is read even once it has left ([`vellum_kernel::State::chosen_by`]).
    #[cold]
    #[inline(never)]
    pub(super) fn chosen_colors_of(&self, objects: Objects) -> i64 {
        let Some(ChosenValue::Color(chosen)) = (self.subject.of.source)
            .and_then(|source| self.s.chosen_by(source, vellum_card::ChosenKind::Color))
        else {
            return 0;
        };
        let count = |colors: Colors| color_count(Colors(colors.0 & chosen.0));
        if matches!(objects, Objects::TriggeredOn) && self.triggered_on().is_none() {
            return count(self.departed_triggered_on_colors());
        }
        self.total(
            objects,
            |scene, slot| count(scene.s.colors(scene.t, slot)),
            // See CR 608.2h: a moved target's colors are the ones it last had.
            |known| count(known.colors),
        )
    }

    /// How many tokens of the stack that the ability triggered on `objects` names as "others": all
    /// but one, where each token triggered the ability for itself and the rest of the filter
    /// accepts them. [`Scene::objects`] leaves out the whole stack. An intervening "if" counts
    /// them before the ability resolves (see CR 603.4), while the stack is still whole.
    fn rest_of_triggering_stack(&self, objects: &Objects) -> i64 {
        if !L::Multiplicity::SUPPORTED || !self.s.has_stacks() {
            return 0;
        }
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(parts),
        } = objects
        else {
            return 0;
        };
        if !parts.iter().any(Filter::is_other_than_triggered_on) {
            return 0;
        }
        let Some(one) = self.triggered_on().filter(|&one| {
            self.s.permanent(one).is_some()
                && crate::stack::batch::each_token_triggers(crate::stack::trigger::ability(
                    self.t,
                    &self.subject.of,
                ))
        }) else {
            return 0;
        };
        let accepted = (parts.iter())
            .filter(|part| !part.is_other_than_triggered_on())
            .fold(Bitboard::single(one.slot), |left, &part| {
                self.passing(left, part)
            });
        if accepted.is_empty() {
            return 0;
        }
        self.s.each_token(accepted).count().to_i64() - 1
    }

    /// While the source remains, count at resolution. Once it leaves, even an Aura
    /// already in the graveyard counts (see CR 608.2h): "the effect uses the object's
    /// last known information."
    pub(super) fn count_named(&self, objects: &vellum_card::Objects) -> i64 {
        if self.source().is_none()
            && let Some(what) = vellum_kernel::counters::Attachments::of_source(objects)
        {
            return self.departed_this(|row| what.count(&row.counters));
        }
        let slots = self.objects(*objects);
        // A proposed target of a spell or ability stands for one token (see CR 115.1).
        let current = if matches!(objects, Objects::Target(_)) {
            i64::from(slots.one_per_stack().count())
        } else if let Objects::Other(_) = objects
            && let Some(source) = self.source()
        {
            self.s.each_other_token(slots, source.slot).count().to_i64()
        } else {
            let present = self.s.each_token(slots).count();
            let departed = self.departed_stack_tokens(slots);
            i64::try_from(present.saturating_add(departed)).unwrap_or(i64::MAX)
        };
        let current = current.saturating_add(self.rest_of_triggering_stack(objects));
        if self.t.can(Capability::CarriesEntrants)
            && let Objects::Matching(Objects::Carried, filter) = objects
        {
            return current.saturating_add(self.departed_attackers(filter));
        }
        if self.registers.revealed_discards.is_empty() {
            return current;
        }
        self.revealed_discards(*objects)
            .fold(current, |n, _| n.saturating_add(1))
    }

    /// [`vellum_card::Amount::Power`]: the total power of `objects`. Of the attackers that a
    /// "whenever one or more creatures attack" ability carries ("their total power"), one that has
    /// left the battlefield counts with the power it last had there ([CR 608.2h]): "if it's no
    /// longer in that zone ... the effect uses the object's last known information." One still
    /// there counts whether or not it is attacking.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub(super) fn total_power(&self, objects: Objects) -> i64 {
        let here = self.total(
            objects,
            |scene, slot| scene.s.power(scene.t, slot).to_i64(),
            |known| known.power.to_i64(),
        );
        if objects == Objects::Carried && self.t.can(Capability::CarriesEntrants) {
            here.saturating_add(self.gone_attackers_power())
        } else {
            here
        }
    }

    /// The `stat` that each attacker of [`Scene::gone_attackers`] last had, for "the greatest
    /// power among those creatures" (see CR 608.2h). Empty for any other `objects`.
    pub(super) fn gone_attackers_stats(
        &self,
        stat: Stat,
        objects: Objects,
    ) -> impl Iterator<Item = i64> + '_ {
        let gone = (objects == Objects::Carried).then(|| self.gone_attackers());
        gone.into_iter().flatten().map(move |(row, ..)| {
            let power = row.derived.power.to_i64();
            let toughness = row.derived.toughness.to_i64();
            match stat {
                Stat::Power => power,
                Stat::BasePower => row.base_power.to_i64(),
                // The definition check refuses an amount of base toughness.
                Stat::Toughness | Stat::BaseToughness => toughness,
                Stat::ManaValue => row.mana_value.to_i64(),
                Stat::PowerPlusToughness => power.saturating_add(toughness),
                Stat::PowerParity => power.rem_euclid(2),
            }
        })
    }

    /// The total power that the attackers of [`Scene::gone_attackers`] last had.
    #[cold]
    #[inline(never)]
    fn gone_attackers_power(&self) -> i64 {
        self.gone_attackers().fold(0, |sum: i64, (row, _, n)| {
            let each = row.derived.power.to_i64();
            sum.saturating_add(each.saturating_mul(i64::try_from(n).unwrap_or(i64::MAX)))
        })
    }

    /// The attackers that a "whenever one or more creatures attack" ability carries and that have
    /// left the battlefield since, each as it last existed there, its X and how many tokens it was.
    /// None for an ability that asks nothing of them that a row keeps ([`asks_of_attackers`]).
    fn gone_attackers(
        &self,
    ) -> impl Iterator<Item = (&vellum_kernel::state::LastKnown<L>, L::Count, u64)> {
        let kept = self.subject.info.carries_group()
            && asks_of_attackers(crate::stack::trigger::ability(self.t, &self.subject.of));
        (kept.then(|| self.s.departed_entrants(self.subject.info)))
            .into_iter()
            .flatten()
    }

    /// How many of the attackers that a "whenever one or more creatures attack" ability carries have
    /// left the battlefield since and passed `filter` as they last existed there ([CR 608.2h]): "if
    /// it's no longer in that zone ... the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    fn departed_attackers(&self, filter: &Filter) -> i64 {
        let (words, x) = (self.words(), self.chosen_x(*filter));
        self.gone_attackers()
            .filter(|(row, ..)| {
                let source = (row.object().slot, *row);
                departed_matches_x(self.s, self.t, *filter, source, self.you(), &words, x)
            })
            .fold(0, |sum: i64, (.., n)| {
                sum.saturating_add(i64::try_from(n).unwrap_or(i64::MAX))
            })
    }

    /// The mana value of current objects, moved targets and discards revealed into a library
    /// (see CR 608.2h, see CR 701.9c). In hand, X is zero (see CR 107.3g). [`Objects::Each`]
    /// that the instruction before moved off the battlefield counts what the permanent was, not
    /// what its card is now.
    pub(super) fn mana_value_named(&self, objects: Objects) -> i64 {
        let value = self.total(
            objects,
            |scene, slot| match scene.moved_permanent(objects, slot) {
                Some(row) => row.mana_value.to_i64(),
                None => i64::try_from(scene.s.mana_value(scene.t, slot)).unwrap_or(i64::MAX),
            },
            |known| i64::from(known.mana_value),
        );
        self.revealed_discards(objects)
            .fold(value, |sum, (_, card)| {
                let mana = card.mana_cost(self.t).mana_value_with_x(0);
                sum.saturating_add(i64::try_from(mana).unwrap_or(i64::MAX))
            })
    }

    /// The permanent that became the card in `slot`, as it last was (see CR 608.2h), if `objects`
    /// is [`Objects::Each`] and the instruction before moved it off the battlefield.
    #[cold]
    #[inline(never)]
    fn moved_permanent(
        &self,
        objects: Objects,
        slot: L::Slot,
    ) -> Option<&vellum_kernel::state::LastKnown<L>> {
        if objects != Objects::Each
            || matches!(self.s.object(slot).zone(), Zone::Battlefield | Zone::Stack)
            || !self.registers.outcome.objects.contains(slot)
        {
            return None;
        }
        self.s.last_known_before(self.s.object_ref(slot))
    }

    /// Reads the source as it last existed on the battlefield, or zero without a snapshot.
    #[cold]
    #[inline(never)]
    pub(super) fn departed_this(
        &self,
        read: impl Fn(&vellum_kernel::state::LastKnown<L>) -> i64,
    ) -> i64 {
        (self.subject.of.source)
            .and_then(|object| self.s.last_known(object))
            .map_or(0, read)
    }

    /// The mana value the source last had: of the spell it was, or else of the permanent or card
    /// it was ([`Scene::departed_this`]).
    #[cold]
    #[inline(never)]
    pub(super) fn departed_this_mana_value(&self) -> i64 {
        let spell = (self.subject.of.source).and_then(|source| self.s.departed_spell(source));
        if let Some(spell) = spell {
            return i64::try_from(vellum_kernel::query::spell_mana_value(self.t, &spell.entry))
                .unwrap_or(i64::MAX);
        }
        self.departed_this(|row| row.mana_value.to_i64())
    }

    /// The mana value of the object the ability's cost took, as it last was. A spell exiled from the
    /// stack had the X announced for it there (see [CR 202.3e]): "X is treated as the number chosen
    /// for it while the object is on the stack."
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    #[cold]
    #[inline(never)]
    pub(super) fn departed_paid_mana_value(&self) -> i64 {
        let spell = (self.paid_object()).and_then(|paid| self.s.departed_spell(paid));
        if let Some(spell) = spell {
            return i64::try_from(vellum_kernel::query::spell_mana_value(self.t, &spell.entry))
                .unwrap_or(i64::MAX);
        }
        self.departed_paid(|row| row.mana_value.to_i64())
    }

    /// The counters of `kind` that the source last had: as an instruction of this effect took it
    /// out of exile, or on the battlefield (see [CR 608.2h]): "if it's no longer in that zone ...
    /// the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(in crate::interpret::scene) fn departed_source_counters(
        &self,
        kind: vellum_card::CounterKind,
    ) -> i64 {
        match &self.registers.source_counters {
            Some(counters) => counters.get(kind).to_i64(),
            None => self.departed_this(|row| row.counters.get(kind).to_i64()),
        }
    }

    /// Whether the permanent the ability triggered on, which has left since, was cast from
    /// `zone`. See CR 608.2h: "if it's no longer in that zone ... the effect uses the object's
    /// last known information."
    #[cold]
    #[inline(never)]
    pub(crate) fn departed_triggered_on_cast_from(&self, zone: Zone) -> bool {
        self.departed_triggered_on_row()
            .is_some_and(|row| row.was_cast_from(zone))
    }

    /// Whether `players` own the card of the permanent the ability triggered on, which has left
    /// since. See CR 108.3: "The owner of a card in the game is the player who started the game
    /// with it in their deck." Moving it does not change that.
    #[cold]
    #[inline(never)]
    pub(crate) fn departed_triggered_on_owned_by(&self, players: &Players) -> bool {
        (self.subject.info.object)
            .and_then(|object| {
                // A token that ceased to exist has left its slot (see CR 704.5d).
                (self.s.last_known(object))
                    .and_then(LastKnown::token_owner)
                    .or_else(|| self.s.object(object.slot).owner())
            })
            .is_some_and(|owner| self.s.is_for(players, owner, self.you()))
    }

    /// The last known information of the object the ability triggered on, once it has left its
    /// zone and is a new object (see CR 400.7), or while it is phased out (see CR 702.26b).
    pub(crate) fn departed_triggered_on_row(&self) -> Option<&vellum_kernel::state::LastKnown<L>> {
        let object = self.subject.info.object?;
        (!self.s.is_present(object))
            .then(|| self.s.last_known(object))
            .flatten()
    }

    /// Whether the counters of the permanent the ability triggered on or carries, which has left
    /// since, pass `filter`, or `None` for a filter about anything else. The card it became has
    /// none of them (see CR 122.2), so they are read from the row kept as it left. See CR 603.4:
    /// "it checks the stated condition again as it resolves", and CR 608.2h: "if it's no longer
    /// in that zone ... the effect uses the object's last known information."
    #[cold]
    #[inline(never)]
    pub(crate) fn departed_triggered_on_counters_pass(&self, filter: &Filter) -> Option<bool> {
        if let Filter::Not(inner) = filter {
            return (self.departed_triggered_on_counters_pass(inner)).map(|holds| !holds);
        }
        if let Filter::WithCounter(kind) = *filter {
            let row = self.departed_triggered_on_row()?;
            return Some(kind.map_or_else(
                || !row.counters.total().is_zero(),
                |kind| !row.counters.get(kind).is_zero(),
            ));
        }
        if let Filter::CountersAtLeast(kind, count) = *filter {
            let row = self.departed_triggered_on_row()?;
            return Some(row.counters.get(kind).to_i64() >= i64::from(count));
        }
        None
    }

    /// Whether the spell the ability triggered on had mutate, where it has left the stack without
    /// resolving. `None` while it is there.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "a spell has the one face it was cast with"
    )]
    pub(crate) fn departed_spell_had_mutate(&self) -> Option<bool> {
        let spell = self.s.departed_spell(self.subject.info.object?)?;
        Some(spell.copiable.face(self.t).has_mutate())
    }

    /// Whether the card whose discard the ability triggered on had madness in the hand, which it
    /// prints or a rule change gave it. The discard may have led to its cast and to it being a
    /// permanent, which are other objects (see [CR 608.2h]): "the effect uses the object's last known
    /// information." So the printed face of the card is read, and that a rule change gave it madness
    /// is the amount the trigger carries. `None` for an ability that triggers on anything else.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "a card in a hand has the casting options of its printed face"
    )]
    pub(crate) fn discarded_card_had_madness(&self) -> Option<bool> {
        let object = self.subject.info.object?;
        let trigger = crate::stack::trigger::ability(self.t, &self.subject.of).trigger()?;
        if trigger.batched || trigger.event != vellum_card::TriggerEvent::Discards {
            return None;
        }
        let printed =
            (self.s.card_def(self.t, object.slot)).is_some_and(|card| card.front().has_madness());
        Some(printed || self.subject.info.amount.to_i64() != 0)
    }

    /// Whether `that` names the object the ability triggered on, or the one object it carries,
    /// and it has left, so that its amounts are read as it last existed. A reflexive ability
    /// carries one object where a trigger keeps what it triggered on.
    #[cold]
    #[inline(never)]
    pub(super) fn reads_departed(&self, that: Objects) -> bool {
        if that == Objects::TriggeredOn {
            self.triggered_on().is_none()
        } else {
            that == Objects::Carried && self.departed(that).is_some()
        }
    }

    pub(super) fn departed_triggered_on(
        &self,
        read: impl Fn(&vellum_kernel::state::LastKnown<L>) -> i64,
    ) -> i64 {
        (self.subject.info.object)
            .and_then(|object| self.s.last_known(object))
            .map_or(0, read)
    }

    /// The number of colors of the object the ability triggered on, which has left its zone,
    /// as it last existed: a spell from the row kept as it left the stack, a permanent from
    /// its last-known row, and zero with neither.
    #[cold]
    #[inline(never)]
    pub(super) fn departed_triggered_on_colors(&self) -> Colors {
        let Some(object) = self.subject.info.object else {
            return Colors::NONE;
        };
        if let Some(spell) = self.s.departed_spell(object) {
            return spell.colors_and_gift.colors();
        }
        self.s
            .last_known(object)
            .map_or(Colors::NONE, |row| row.derived.colors)
    }

    /// The copiable values of the object the ability triggered on, which has left its zone, as it
    /// last existed: a spell's from the row kept as it left the stack, and a permanent's from its
    /// last-known row (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(crate) fn departed_triggered_on_copiable(&self) -> Option<Copiable<L>> {
        let object = self.subject.info.object?;
        (self.s.departed_spell(object).map(|spell| spell.copiable))
            .or_else(|| self.s.last_known(object).map(|row| row.copiable))
    }

    /// Whether the one object the ability carries is a spell that has left the stack.
    pub(super) fn carries_departed_spell(&self) -> bool {
        let info = self.subject.info;
        !info.carries_group()
            && self.triggered_on().is_none()
            && (info.object).is_some_and(|spell| self.s.departed_spell(spell).is_some())
    }

    /// The mana value of the object the ability triggered on, which has left its zone, as it last
    /// existed: a spell from the row kept as it left the stack, with the X it was cast for, a
    /// permanent from its last-known row, and zero with neither ([CR 608.2h]): "if it's no longer
    /// in that zone ... the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(super) fn departed_triggered_on_mana_value(&self) -> i64 {
        let Some(object) = self.subject.info.object else {
            return 0;
        };
        if let Some(spell) = self.s.departed_spell(object) {
            return i64::try_from(vellum_kernel::query::spell_mana_value(self.t, &spell.entry))
                .unwrap_or(i64::MAX);
        }
        self.departed_triggered_on_row()
            .map_or(0, |row| row.mana_value.to_i64())
    }

    /// The X of the spell the ability triggered on, as it is on the stack or as it was when it left
    /// without resolving ([CR 608.2h]): "if it's no longer in that zone ... the effect uses the
    /// object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(super) fn triggering_spells_x(&self) -> i64 {
        let Some(object) = self.subject.info.object else {
            return 0;
        };
        (self.s.spell(object))
            .and_then(|spell| self.s.spell_entry(spell))
            .or_else(|| self.s.departed_spell(object).map(|row| &row.entry))
            .map_or(0, |entry| entry.x.to_i64())
    }

    /// Number of targets of the spell the ability triggered on, as it is on the stack or as it was
    /// when it left without resolving (see [CR 115.1] and [CR 608.2h]).
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(super) fn triggering_spells_targets(&self) -> i64 {
        let Some(object) = self.subject.info.object else {
            return 0;
        };
        (self.s.spell(object))
            .and_then(|spell| self.s.spell_entry(spell))
            .or_else(|| self.s.departed_spell(object).map(|row| &row.entry))
            .map_or(0, |entry| {
                i64::try_from(entry.targets.len()).unwrap_or(i64::MAX)
            })
    }

    /// The number of times the spell the ability triggered on was kicked: read of the spell while it
    /// is on the stack, and otherwise from the row kept as it left without resolving (see
    /// [CR 608.2h]). A sticker kicker is a kicker cost of the spell too, which only the spell's own
    /// abilities leave out (see CR 702.33e).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the casting options printed on the face the spell was cast as"
    )]
    pub(super) fn triggering_spells_kicks(&self) -> i64 {
        let Some(object) = self.subject.info.object else {
            return 0;
        };
        let on_stack = (self.s.spell(object)).and_then(|spell| self.s.spell_entry(spell));
        let (entry, repeated) = if let Some(entry) = on_stack {
            (entry, self.s.times_kicked(object.slot))
        } else if let Some(row) = self.s.departed_spell(object) {
            (&row.entry, row.times_kicked)
        } else {
            return 0;
        };
        let face = self.t.def(entry.card()).face(entry.face());
        let (costs, grants) = (entry.costs(), self.t.keyed_grants());
        crate::casting::kicks::<L>(repeated, costs.kinds(face, grants)).to_i64()
            + i64::from(costs.sticker_kicks(face, grants))
    }

    /// The mana spent to cast the spell the ability triggered on, which has left the stack,
    /// from the row kept as it left; zero with no such row.
    #[cold]
    #[inline(never)]
    pub(super) fn departed_triggered_on_mana_spent(&self) -> i64 {
        (self.subject.info.object)
            .and_then(|object| self.s.departed_spell(object))
            .map_or(0, |spell| spell.mana_spent.to_i64())
    }

    /// The number of colors of mana spent to cast the spell(s) `objects` names: for a triggering
    /// spell that has left the stack, read from the row kept as it left (see [CR 608.2h]): "if
    /// it's no longer in that zone ... the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(super) fn colors_spent_of(&self, objects: Objects) -> i64 {
        if objects == Objects::TriggeredOn && self.triggered_on().is_none() {
            return (self.subject.info.object)
                .and_then(|object| self.s.departed_spell(object))
                .map_or(0, |spell| {
                    i64::from(spell.colors_and_gift.colors_spent().count_ones())
                });
        }
        self.total(
            objects,
            |scene, slot| scene.s.colors_spent(slot).count_ones().into(),
            |_| 0,
        )
    }

    /// The mana cost of the one permanent `objects` names, or of what that was as it left the
    /// battlefield (see CR 608.2h). None for a permanent without one, such as a land or most tokens
    /// (see CR 202.1b).
    #[cold]
    #[inline(never)]
    pub(crate) fn mana_cost_of(&self, objects: Objects) -> vellum_card::ManaCost {
        let values = if let Some(slot) = self.sole(objects) {
            Some(self.s.copiable(slot))
        } else {
            (self.departed_permanent(objects))
                .and_then(|left| self.s.last_known(left))
                .map(|row| row.copiable)
        };
        values.map_or(vellum_card::ManaCost::NONE, |values| {
            values.mana_cost(self.t)
        })
    }
}
