//! Records what an oracle exporter needs about the position before each scripted action.

use std::collections::BTreeMap;

use vellum_card::{FlashbackCost, PermitStatus};
use vellum_engine::card::{Keywords, Prompt, Purpose, Types};
use vellum_engine::chance::{Chance, Random};
use vellum_engine::event::Event;
use vellum_engine::layout::Queue as _;
use vellum_engine::state::{
    CastStep, Controlling, CounterKind, Payload, Pending, StackEntry, StackItem,
};
use vellum_engine::{
    Choice, DecisionKind, GameTable, Layout, Opt, State, Step, Zone, ZoneKey, view,
};

use super::{Runner, answer};
use crate::report::{RandomActivation, RandomTarget};
use crate::{
    CoinFlip, Combatant, CountersPut, DieRoll, DoorOffer, GivesUp, ManaMade, ManaTapPayment, Offer,
    Position,
};

#[derive(Default)]
struct PositionEvents {
    flips: Vec<CoinFlip>,
    rolls: Vec<DieRoll>,
    random_activation: Option<RandomActivation>,
    taps: Vec<&'static str>,
    mana: Vec<ManaMade>,
    tap_payments: Vec<ManaTapPayment>,
    counters: Vec<CountersPut>,
}

impl<L: Layout> Runner<L> {
    /// The coin flips, the die rolls, the taps and the mana made since the last position, from
    /// the recorded events and outcomes, for [`Self::describe_position`].
    fn take_events(&mut self) -> PositionEvents {
        let mut events = PositionEvents::default();
        let mut taps = Vec::new();
        let mut made = Vec::new();
        let mut counters = Vec::new();
        let mut activation = None;
        let mut ability_count = 0;
        let mut rolled_die = false;
        self.note_mana_sources();
        self.events_read = 0;
        for e in self.events.drain() {
            match e {
                Event::Tap { object, .. } => taps.push(object),
                Event::Ability { entry } => {
                    ability_count += 1;
                    if matches!(entry.item, StackItem::Activated { .. }) {
                        activation = Some(entry);
                    }
                }
                Event::DieRolled { .. } => rolled_die = true,
                Event::CountersAdded { object, amount, .. } => counters.push((object, amount)),
                Event::ManaTapPayment { source, spent } => {
                    if let Some(tap) = taps.iter().rposition(|&object| object == source) {
                        events.tap_payments.push(ManaTapPayment { tap, spent });
                    }
                }
                Event::Mana {
                    source: Some(object),
                    color,
                    amount,
                    restricted,
                    ..
                } => {
                    let tap = taps.iter().rposition(|&source| source == object);
                    made.push((object, tap, color, amount, restricted));
                }
                _ => {}
            }
        }
        if let Some(chance) = self.events.chance.as_deref() {
            let happened = chance
                .happened()
                .get(self.outcomes_read..)
                .unwrap_or_default();
            self.outcomes_read = chance.happened().len();
            // A flip an effect decides throws no coin (see CR 705.3), and the oracles ask for no
            // result of it either.
            events.flips = (happened.iter())
                .filter_map(|&outcome| match outcome {
                    Random::Flip { player, won } => Some(CoinFlip { player, won }),
                    _ => None,
                })
                .collect();
            events.rolls = (happened.iter())
                .filter_map(|&outcome| match outcome {
                    Random::Roll {
                        player,
                        sides,
                        result,
                    } => Some(DieRoll {
                        player,
                        sides,
                        result,
                    }),
                    _ => None,
                })
                .collect();
        }
        // A draw for a target appears in the chance trace as a roll, but the game never rolled
        // a die. Only associate the draw with an activation when it is the only possible one.
        if ability_count == 1
            && !rolled_die
            && let [roll] = events.rolls.as_slice()
            && let Some(entry) = activation.filter(|entry| entry.controller() == roll.player)
        {
            events.random_activation = self.random_activation(&entry);
        }
        // A permanent by the name it had when the previous action began, should it have left
        // the battlefield since, as a source that sacrifices itself for mana.
        let named = |object| {
            let was = self.permanents.iter().find(|&&(r, _)| r == object);
            match was {
                Some(&(_, name)) if !self.s.is_current(object) => name,
                _ => self.name(object.slot),
            }
        };
        events.counters = (counters.into_iter())
            .map(|(object, amount)| CountersPut {
                card: named(object),
                count: u32::try_from(vellum_engine::UnsignedNumber::to_u64(amount))
                    .unwrap_or(u32::MAX),
            })
            .collect();
        (events.counters).sort_unstable_by_key(|put| (put.card, put.count));
        events.taps = taps.into_iter().map(named).collect();
        let indexed = !events.tap_payments.is_empty();
        events.mana = made
            .into_iter()
            .map(|(object, tap, color, amount, restricted)| ManaMade {
                source: named(object),
                tap: tap.filter(|_| indexed),
                color,
                amount: vellum_engine::UnsignedNumber::to_u8_saturating(amount),
                restricted: restricted && !self.only_asked_about(object.slot),
            })
            .collect();
        events
    }

    fn random_activation(&self, entry: &StackEntry<L>) -> Option<RandomActivation> {
        let [spec] = entry.ability_in(&self.t)?.targets() else {
            return None;
        };
        let [target] = entry.targets.as_slice() else {
            return None;
        };
        if !spec.random {
            return None;
        }
        let target = if let Some(player) = target.as_player() {
            RandomTarget::Player { player }
        } else {
            let object = target.as_object()?;
            if !self.s.is_current(object) || self.s.object(object.slot).zone() != Zone::Battlefield
            {
                return None;
            }
            RandomTarget::Permanent {
                object: self.snapshot_ref(object.slot),
            }
        };
        Some(RandomActivation {
            source: self.name(entry.source()?.slot),
            player: entry.controller(),
            target,
        })
    }

    /// Whether the mana that the permanent in `slot` makes is plain mana to an oracle, though the
    /// pool remembers what made it (`ManaRestriction::only_asked_about`).
    fn only_asked_about(&self, slot: L::Slot) -> bool {
        let card = self.s.definition(slot).record(&self.t).0;
        (self.t.def(card).faces.iter())
            .flat_map(|face| face.abilities)
            .filter_map(vellum_engine::card::Ability::spend)
            .any(vellum_card::ManaRestriction::only_asked_about)
    }

    /// The cards in graveyards an effect gives flashback now, for a while or as a static ability
    /// says, and the costs of those whose flashback cost is not their mana cost.
    fn flashback_cards(&self) -> (Vec<&'static str>, Vec<(&'static str, String)>) {
        let mut costs = Vec::new();
        let state = &self.s;
        let mut cards: Vec<_> = (state.cast_permissions())
            .filter(|p| p.terms.is_flashback())
            .map(|p| {
                let name = self.name(p.card.slot);
                if let PermitStatus::FlashbackFor(place) = p.terms.status {
                    let grant = self.t.keyed_grants().get(place.number());
                    costs
                        .extend(grant.map(|grant| (name, vellum_card_text::mana_text(grant.cost))));
                } else if p.terms.is_free() {
                    costs.push((name, format!("{{{}}}", p.terms.increase)));
                }
                name
            })
            .collect();
        for player in state.players().in_seat_order() {
            let graveyard = state.zone(ZoneKey::Of(player, Zone::Graveyard));
            for slot in graveyard.sorted(|slot| slot) {
                match vellum_engine::granted_flashback(state, &self.t, player, slot) {
                    Some(FlashbackCost::Generic(n)) => {
                        costs.push((self.name(slot), format!("{{{n}}}")));
                    }
                    Some(FlashbackCost::Mana(cost)) => {
                        costs.push((self.name(slot), vellum_card_text::mana_text(cost)));
                    }
                    Some(FlashbackCost::ItsManaCost) => {}
                    None => continue,
                }
                cards.push(self.name(slot));
            }
        }
        (cards, costs)
    }

    /// Whether the spell on top of the stack gives another player control of its controller while it
    /// resolves ([`crate::report::Position::commanded`]).
    pub(super) fn resolves_commanded(&self) -> bool {
        let top = self.s.stack().last().and_then(StackEntry::spell);
        top.is_some()
            && self.s.effects().iter().any(|e| {
                e.affected.as_object() == top
                    && matches!(e.payload, Payload::Control(_, Controlling::AsItResolves(_)))
            })
    }

    /// The position an action begins from, for [`super::trace`]. It takes the coin flips, taps and
    /// mana since the last position from the recorded events.
    pub(super) fn describe_position(&mut self, step: &Step<L>) -> Position {
        let automatic_takes = self.automatic_takes();
        let events = self.take_events();
        self.permanents = self
            .s
            .battlefield()
            .iter()
            .map(|&slot| (self.s.object_ref(slot), self.name(slot)))
            .collect();
        let turn = self.s.turn();
        let stack = self.stack_items().collect();
        let (decider, decides_for, kind, prompt) = match step {
            Step::Decide(d) => (
                Some(d.decider),
                (d.player != d.decider).then_some(d.player),
                Some(d.kind),
                Some(&d.prompt),
            ),
            Step::Over(_) => (None, None, None, None),
        };
        // Only optional retargeting offers the old target first. When an effect
        // changes one of several targets, the first option is merely one of
        // the targets the player can change. Its position can depend on slots.
        let (
            shown_pending,
            shares,
            mode_costs,
            modes_gone,
            mode_pawprints,
            surveil_look,
            discards_hand,
            (behold_hand, behold_permanents),
        ) = super::with_scratch(&mut self.events, |x| {
            let shown = view(&self.s, &self.t, x);
            let shown_pending = shown.pending().clone();
            let shares = vellum_engine::inspect::combat_damage_shares(shown, &self.t);
            let (mode_costs, modes_gone) = answer::modes(shown, &self.t, prompt.map(|p| p.purpose));
            let mode_pawprints = answer::mode_pawprints(shown, &self.t, prompt.map(|p| p.purpose));
            let surveil_look = Self::surveil_look(shown, &self.t, step);
            let discards_hand = Self::discards_hand(shown, step);
            let beheld = Self::behold_offered(shown, &self.t, step);
            (
                shown_pending,
                shares,
                mode_costs,
                modes_gone,
                mode_pawprints,
                surveil_look,
                discards_hand,
                beheld,
            )
        });
        let kept = match step {
            Step::Decide(d)
                if d.kind == DecisionKind::Target
                    && d.prompt.purpose == Purpose::Retarget
                    && matches!(self.s.pending(), Pending::Resolving(_))
                    && !matches!(shown_pending, Pending::Casting(_)) =>
            {
                self.pick_for(d, Choice(0))
            }
            _ => None,
        };
        let (flashback, flashback_costs) = self.flashback_cards();
        let renamed = (self.s.battlefield().iter())
            .filter_map(|&slot| Some((self.name(slot), self.s.name_set(&self.t, slot)?)))
            .collect();
        let (face_down, morphed) = self.face_down_names();
        let creatures = self.creature_counts(step);
        let random_discards = (self.events.chance.as_deref())
            .and_then(Chance::discard_candidates)
            .into_iter()
            .flatten()
            .map(|&(seat, card)| (seat.index(), card))
            .collect();
        Position {
            random_discards,
            combatants: self.combatants(step),
            subgame_depth: self.s.subgame_depth(),
            damage_choice: self.damage_choice(&shown_pending, step),
            damage_split: self.damage_split(shares),
            forced: self.forced.drain(..).map(|(_, answer)| answer).collect(),
            automatic_takes,
            creatures,
            flashback,
            flashback_costs,
            face_down,
            morphed,
            renamed,
            turn: turn.number(),
            step: turn.step(),
            active: turn.active(),
            decider,
            decides_for,
            commanded: decides_for.is_some() && self.resolves_commanded(),
            kind,
            purpose: prompt.map(|p| p.purpose),
            sole_unless_candidate: self.sole_unless_candidate(step),
            gives_up: self.gives_up(step),
            one_of_two: self.one_of_two(step),
            counter_kinds: counter_kinds(step),
            pairs_entering: prompt.is_some_and(|p| p.purpose == Purpose::Pair && p.count == 1),
            discards_hand,
            behold_hand,
            behold_permanents,
            take_by_type_limit: take_by_type_limit(prompt),
            hand_picks_remaining: prompt.and_then(answer::hand_picks_remaining),
            keep_tapped: most_kept_tapped(prompt),
            keep_by_type_category: answer::kept_category(prompt),
            surveil_look,
            mode_max: prompt
                .filter(|p| p.purpose == Purpose::Modes)
                .map(|p| u8::try_from(p.count).unwrap_or(u8::MAX)),
            target_most: match step {
                Step::Decide(d) => self.target_most(d),
                Step::Over(_) => None,
            },
            mode_costs,
            offer: self.offer(step),
            choice_size: match step {
                Step::Decide(d)
                    if d.kind == DecisionKind::ChooseUpTo
                        && d.prompt.purpose == Purpose::Choose =>
                {
                    u16::try_from(d.object_candidates().count()).ok()
                }
                _ => None,
            },
            mode_pawprints,
            modes_gone,
            // A resolving single-color effect of several mana has no distribution counter.
            // Export one answer through the same oracle path as a one-mana combination.
            mana_choices_remaining: prompt
                .filter(|p| p.purpose == Purpose::ManaColor && p.count != 0)
                .map(|p| u8::try_from(p.most.max(1)).unwrap_or(u8::MAX)),
            convoke_color: None,
            convoke_pair: None,
            cast_from: None,
            source_ref: None,
            cast_owner: None,
            target_ref: None,
            paying_objects: matches!(&shown_pending, Pending::Casting(cast) if matches!(cast.step, CastStep::Objects(_))),
            dividing_before_payment: matches!(shown_pending, Pending::Casting(cast)
                if matches!(
                    cast.step,
                    CastStep::Divide { .. } | CastStep::DivideTotal { .. }
                ) && !cast.triggered()),
            graveyard_cards: self.graveyard_counts(),
            stack,
            enter_as_copy: self.enter_as_copy,
            kept,
            flips: events.flips,
            rolls: events.rolls,
            random_activation: events.random_activation,
            taps: events.taps,
            pools: self
                .s
                .seated()
                .in_seat_order()
                .filter_map(|player| {
                    let pool = self.unspent_by_color(player);
                    (pool != [0; 6]).then_some((player.index(), pool))
                })
                .collect(),
            mana: events.mana,
            tap_payments: events.tap_payments,
            counters: events.counters,
        }
    }

    /// What the open door question, "[do this] or [do that]" or vote offers, if it is one.
    fn offer(&self, step: &Step<L>) -> Option<Offer> {
        let Step::Decide(d) = step else { return None };
        if !matches!(
            d.prompt.purpose,
            Purpose::Door | Purpose::OneOf | Purpose::Vote
        ) {
            return None;
        }
        let count = u16::try_from(d.len()).unwrap_or(u16::MAX);
        let doors = (0..count)
            .filter_map(|c| {
                let (slot, door, lock) = match d.candidates.option(Choice(c))? {
                    Opt::Unlock { slot, door } => (slot, door, false),
                    Opt::Lock { slot, door } => (slot, door, true),
                    _ => return None,
                };
                let half = self.s.copiable(slot).turned(&self.t, door.face());
                Some(DoorOffer {
                    card: self.name(slot),
                    door: half.name(&self.t),
                    lock,
                })
            })
            .collect();
        let optional = d.candidates.options().any(|o| o == Opt::Done);
        Some(Offer {
            count: count - u16::from(optional),
            optional,
            doors,
        })
    }

    fn creature_counts(&self, step: &Step<L>) -> Vec<u8> {
        let mut creatures = vec![0u8; self.s.seated().in_seat_order().count()];
        if let Step::Decide(_) = step {
            for &slot in self.s.battlefield() {
                if self.s.derived(slot).types.contains(Types::CREATURE) {
                    let count = &mut creatures[self.s.controller(slot).index()];
                    let mult = u8::try_from(self.s.multiplicity(slot)).unwrap_or(u8::MAX);
                    *count = count.saturating_add(mult);
                }
            }
        }
        creatures
    }

    fn combatants(&self, step: &Step<L>) -> Vec<Combatant> {
        let Step::Decide(d) = step else {
            return Vec::new();
        };
        if d.kind != DecisionKind::Blocker {
            return Vec::new();
        }
        self.s
            .battlefield()
            .iter()
            .filter(|&&slot| self.s.derived(slot).types.contains(Types::CREATURE))
            .map(|&slot| Combatant {
                card: self.name(slot),
                trample: self.s.keywords(&self.t, slot).matches(Keywords::TRAMPLE),
                power: vellum_engine::Number::to_i64(self.s.power(&self.t, slot)),
                lethal: vellum_engine::Number::to_i64(self.s.toughness(&self.t, slot))
                    - i64::try_from(vellum_engine::UnsignedNumber::to_u64(
                        self.s.object(slot).damage(),
                    ))
                    .unwrap_or(i64::MAX),
            })
            .collect()
    }

    /// The permanents and the cards offered at a choice of a sacrifice or a discard, or of one of a
    /// player's own objects to exile.
    fn gives_up(&self, step: &Step<L>) -> Option<GivesUp> {
        let Step::Decide(d) = step else {
            return None;
        };
        if d.prompt.purpose != Purpose::SacrificeOrDiscard && !d.prompt.exiles_one_of_own() {
            return None;
        }
        let mut gives = GivesUp {
            permanents: Vec::new(),
            cards: Vec::new(),
            graveyard: Vec::new(),
            picked_from: BTreeMap::new(),
            left: d.prompt.most,
        };
        // A pick from a hidden zone lists its objects as options, after its end.
        let offered = (0..d.len()).map(Choice::at).filter_map(|choice| {
            let listed = d.candidates.option(choice);
            d.candidates.object(choice).or(match listed {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            })
        });
        let mut best_rank: BTreeMap<&'static str, u8> = BTreeMap::new();
        for slot in offered {
            let slot_zone = self.s.object(slot).zone();
            let (zone, offered) = match slot_zone {
                Zone::Battlefield => ("permanents", &mut gives.permanents),
                Zone::Graveyard => ("graveyard", &mut gives.graveyard),
                _ => ("cards", &mut gives.cards),
            };
            let name = self.name(slot);
            offered.push(name);
            if d.prompt.exiles_one_of_own() {
                // Match `answer.rs`'s zone-rank tie-break instead of slot order so traces agree
                // across slot numberings when the same card name appears in more than one zone.
                let rank = super::answer::cast_zone_rank(slot_zone);
                if best_rank.get(name).is_none_or(|&prev| rank < prev) {
                    best_rank.insert(name, rank);
                    gives.picked_from.insert(name, zone);
                }
            }
        }
        // By name, since the order of the options follows how the slots are numbered.
        gives.permanents.sort_unstable();
        gives.cards.sort_unstable();
        gives.graveyard.sort_unstable();
        Some(gives)
    }

    /// The names of the two objects of a choice of one of two.
    fn one_of_two(&self, step: &Step<L>) -> Option<[&'static str; 2]> {
        let Step::Decide(d) = step else {
            return None;
        };
        if d.prompt.purpose != Purpose::Choose || d.len() != 2 {
            return None;
        }
        let name = |index| (d.candidates.object(Choice::at(index))).map(|slot| self.name(slot));
        let mut both = [name(0)?, name(1)?];
        // By name, since the order of the options follows how the slots are numbered.
        both.sort_unstable();
        Some(both)
    }

    fn sole_unless_candidate(&self, step: &Step<L>) -> Option<&'static str> {
        match step {
            Step::Decide(d)
                if d.prompt.purpose == Purpose::UnlessPays
                    // "Unless a player sacrifices a creature" asks whether to, as a sacrifice.
                    || (d.kind == DecisionKind::YesNo && d.prompt.purpose == Purpose::Sacrifice)
                    || (d.prompt.purpose == Purpose::Discard
                        && matches!(
                            d.prompt.part,
                            vellum_card::Part::Whether | vellum_card::Part::Instead
                        )) =>
            {
                d.about.sole().map(|slot| self.name(slot))
            }
            _ => None,
        }
    }

    /// At a pick of a resolving effect's discard of the whole hand (CR 701.9b: "By default,
    /// effects that cause a player to discard a card allow the affected player to choose which
    /// card to discard."), how many cards are left: as many discards as cards there.
    fn discards_hand(shown: &State<L>, step: &Step<L>) -> Option<u16> {
        let Step::Decide(d) = step else {
            return None;
        };
        let left = d.prompt.most;
        let whole = !matches!(shown.pending(), Pending::Casting(_))
            && d.kind == DecisionKind::ChooseObject
            && d.prompt.purpose == Purpose::Discard
            && left > 1
            && u32::from(left) == shown.zone(ZoneKey::Of(d.player, Zone::Hand)).count();
        whole.then_some(left)
    }

    /// The names, in order, of the cards in hand that a choice of what to behold, or of what a cost
    /// chooses or reveals, offers beside permanents, and those of the permanents that a choice of
    /// what to behold offers.
    fn behold_offered(
        shown: &State<L>,
        table: &GameTable,
        step: &Step<L>,
    ) -> (Vec<&'static str>, Vec<&'static str>) {
        let Step::Decide(d) = step else {
            return Default::default();
        };
        let beholds = d.prompt.purpose == Purpose::Behold;
        // "Choose a creature you control or reveal a creature card from your hand" is the same
        // choice.
        if !beholds && vellum_engine::objects_being_chosen(shown, table).is_none() {
            return Default::default();
        }
        let named = |hand: bool| {
            let mut names: Vec<_> = (d.object_candidates())
                .filter(|&slot| (shown.object(slot).zone() == Zone::Hand) == hand)
                .map(|slot| shown.name(table, slot))
                .collect();
            names.sort_unstable();
            names
        };
        let (hand, others) = (named(true), named(false));
        if others.is_empty() {
            return Default::default();
        }
        (hand, if beholds { others } else { Vec::new() })
    }

    /// The names of the face-down permanents, and of those among them that were not manifested,
    /// which turn up for their morph cost alone.
    fn face_down_names(&self) -> (Vec<&'static str>, Vec<&'static str>) {
        let face_down = (self.s.battlefield().iter())
            .filter(|&&slot| self.s.object(slot).face().is_face_down());
        let morphed = (face_down.clone())
            .filter(|&&slot| self.s.morphed(slot) || self.s.turned_face_down(slot))
            .map(|&slot| self.name(slot))
            .collect();
        (face_down.map(|&slot| self.name(slot)).collect(), morphed)
    }

    fn graveyard_counts(&self) -> Vec<usize> {
        self.s
            .seated()
            .in_seat_order()
            .map(|player| {
                self.s
                    .graveyard(player)
                    .iter()
                    .filter(|&&slot| self.s.card_behind(slot).is_some())
                    .count()
            })
            .collect()
    }

    fn surveil_look(shown: &State<L>, table: &GameTable, step: &Step<L>) -> Vec<&'static str> {
        match step {
            Step::Decide(d)
                if d.kind == DecisionKind::ChooseUpTo && d.prompt.purpose == Purpose::Surveil =>
            {
                shown
                    .library(d.player)
                    .iter()
                    .rev()
                    .take(usize::from(d.prompt.count))
                    .map(|&slot| shown.name(table, slot))
                    .collect()
            }
            // The cards to put back in an order: XMage asks from the bottom up, so its
            // script needs those Vellum never picks.
            Step::Decide(d)
                if d.kind == DecisionKind::ChooseObject && d.prompt.purpose == Purpose::Arrange =>
            {
                let mut names: Vec<_> = (0..d.len())
                    .filter_map(|i| d.candidates.object(Choice::at(i)))
                    .map(|slot| shown.name(table, slot))
                    .collect();
                // Not in slot order, which differs between two ways of dealing the same game.
                names.sort_unstable();
                names
            }
            _ => Vec::new(),
        }
    }

    fn damage_choice(&self, shown: &Pending<L>, step: &Step<L>) -> Option<crate::DamageChoice> {
        let (Pending::ExactCombatDamage(dividing), Step::Decide(d)) = (shown, step) else {
            return None;
        };
        let recipient = d.about.sole()?;
        Some(crate::DamageChoice {
            source: self.name(dividing.source),
            recipient: self.name(recipient),
            remaining: u32::try_from(vellum_engine::UnsignedNumber::to_u64(dividing.remaining))
                .unwrap_or(u32::MAX),
            recipients: dividing.recipients.count(),
        })
    }
}

/// How many permanents the untap step's question may keep tapped, if it is that question.
fn most_kept_tapped(prompt: Option<&Prompt>) -> Option<u16> {
    prompt
        .filter(|p| p.purpose == Purpose::KeepTapped)
        .map(|p| p.most)
}

/// How many cards of each type a take-by-type question may take, if it is that question.
fn take_by_type_limit(prompt: Option<&Prompt>) -> Option<u8> {
    prompt
        .filter(|p| p.purpose.takes_by_type())
        .map(|p| u8::try_from(p.most).unwrap_or(u8::MAX))
}

/// The kinds of counter `step` offers to remove one of ([`Purpose::RemoveCounterKind`]), each
/// with the number that picks it.
fn counter_kinds<L: Layout>(step: &Step<L>) -> Vec<(u64, String)> {
    let Step::Decide(d) = step else {
        return Vec::new();
    };
    if d.prompt.purpose != Purpose::RemoveCounterKind {
        return Vec::new();
    }
    (d.candidates.options())
        .filter_map(|option| {
            let Opt::Number(n) = option else {
                return None;
            };
            let n = vellum_engine::UnsignedNumber::to_u64(n);
            let kind = CounterKind::ALL.get(usize::try_from(n).ok()?)?;
            Some((n, format!("{kind:?}")))
        })
        .collect()
}
