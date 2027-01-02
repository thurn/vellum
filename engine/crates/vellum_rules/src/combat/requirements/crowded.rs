//! The declaration of attackers while a player has room for only so many of them
//! ([`crate::combat::crowded`]), as "No more than one creature can attack you each combat." says.
//!
//! Which creature takes a place there decides what the others can still obey (see [CR 508.1d]): "If
//! the number of requirements that are being obeyed is fewer than the maximum possible number of
//! requirements that could be obeyed without disobeying any restrictions, the declaration of
//! attackers is illegal." So the creatures not declared yet are sent to the places left, each at
//! most once, in the way that obeys the most requirements ([`Field::most`]): the maximum of a flow
//! from the creatures through the places, found by adding the path that gains the most until none
//! gains anything. Creatures that obey the same number at each place are counted together.
//!
//! A requirement that one matching attacker sets off is measured in each [scene](Scene). The
//! maximum for a scene considers all creatures. Its picks leave home the ones that would set
//! off another requirement.
//!
//! A creature that can't attack alone, or without two others, is counted only with as many that have a
//! place beside it, and one that can only attack alone only by itself (see CR 508.1c).
//!
//! A place that costs something to attack has room for as many as can be paid for, and attacking it
//! obeys nothing (see CR 508.1d). A creature is offered only while some place of its own can be paid
//! for.
//!
//! This finds the picks where no creature needs a specific partner beside it ([`applies`]). The other declarations count the places left as a whole (`places`), and
//! this chooses among what a creature may attack for them too ([`keep_targets`]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

mod flow;

use flow::Flow;

use super::hosts::{self, Host, attacked, obeyed_at};
use super::solitary::{company_to_attack, may_join, only_attacks_alone};
use super::together::{self, Scene};
use super::{Also, attack_limit, if_this, needs_greater_power_to_attack, one_attacker, toll};
use crate::bitboard::Bitboard;
use crate::combat::attack_cost;
use crate::combat::shared_attack::{declarable, done, later, payer_of};
use crate::combat::unattackable::declared_targets;
use crate::combat::{attack_parts, attackable, banding, crowded, eligible_attackers};
use crate::continuous::combat_rules::{attack_prices, attacks_for_free};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

/// Room for any number, small enough that adding to it never overflows.
const UNLIMITED: u64 = u64::MAX / 4;

/// Whether this module finds the picks of the declaration under way.
#[inline]
pub(super) fn applies<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    crowded::possible(t) && applies_in_force(s, t)
}

#[cold]
#[inline(never)]
fn applies_in_force<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let needs_partner = || {
        !t.rules_of(RuleKind::Alone).is_empty()
            && (s.permanents_with_derived()).any(|(slot, d)| {
                s.is_active(d.controller) && Also::of(s, t, slot, true).needs_any()
            })
    };
    t.rules_of(RuleKind::AttackCostPart).is_empty() && crowded::in_force(s, t) && !needs_partner()
}

/// Something that can be attacked.
#[derive(Clone)]
struct Place<L: Layout> {
    target: AttackTarget<L>,
    room: u64,
    /// The player that attacking this attacks, who may be a [host](Host).
    attacked: Option<Seat>,
}

/// Creatures not declared yet that obey the same number of requirements at each place.
#[derive(Clone)]
struct Class<L: Layout> {
    /// How many of its own requirements one obeys at each place. `None` where it can't attack.
    toward: Vec<Option<u32>>,
    /// The fewest attackers that a declaration with one has ([`company_to_attack`]), and whether one
    /// can only attack alone.
    company: (u16, bool),
    /// Its power and whether it can't attack unless a creature with greater power also attacks.
    /// Both are zero and false when no creature in the field has that need.
    power: i64,
    needs_greater: bool,
    /// How many of the requirements in `toward` count only once some creature attacks ([`toll`]).
    conditional: u32,
    /// Attacking would set off a requirement outside this scene.
    left_out: bool,
    many: u64,
    /// Who declares them.
    by: Seat,
    members: Bitboard<L::Slot>,
}

/// What is left of the declaration.
#[derive(Clone)]
struct Field<L: Layout> {
    places: Vec<Place<L>>,
    /// The hosts that nobody attacks yet ([`hosts`]), each with the requirements that the first
    /// creature sent there obeys: 0 once one was sent.
    hosts: Vec<(Host, u32)>,
    classes: Vec<Class<L>>,
    /// How many more creatures can be declared.
    left: u64,
    /// How many are declared.
    count: u64,
    /// The fewest that a declaration with those has ([`company_to_attack`]).
    company: u16,
    /// The highest power of a declared creature, and the highest of one that needs greater power.
    max_power: Option<i64>,
    max_need: Option<i64>,
}

impl<L: Layout> Field<L> {
    /// What is left with `others` declared, and with a creature just chosen beside them if
    /// `declared` has one more.
    fn of(
        s: &State<L>,
        t: &GameTable,
        others: Bitboard<L::Slot>,
        declared: Bitboard<L::Slot>,
        scene: &Scene<L::Slot>,
    ) -> Result<Field<L>, Full> {
        let count = s.each_token(declared).count();
        let unmet = hosts::unmet(s, t, others);
        let priced = attack_cost::possible(t);
        let able = s
            .each_token(eligible_attackers::<L, false>(s, t).collect())
            .count();
        // A creature just chosen takes one place of its own.
        let able = able.saturating_add(1);
        let mut places = Vec::new();
        for &opt in declared_targets(s, t)?.as_slice() {
            let target = attack_cost::target_of(s, opt);
            let attacked = attacked(s, target);
            let mut room = crowded::room_at(s, t, target).unwrap_or(UNLIMITED);
            // A place that costs something has room for as many as can be paid for.
            if priced && !attack_prices::is_free(s, t, target)? {
                room = attack_cost::affordable(s, t, others, target, room.min(able))?;
            }
            places.push(Place {
                target,
                room,
                attacked,
            });
        }
        let alone = !t.rules_of(RuleKind::Alone).is_empty();
        let has_greater =
            alone
                && (s.battlefield().iter().any(|&slot| {
                    declared.contains(slot) && needs_greater_power_to_attack(s, t, slot)
                }) || eligible_attackers::<L, false>(s, t).any(|slot| {
                    may_join(s, t, declared, slot) && needs_greater_power_to_attack(s, t, slot)
                }));
        let mut classes: Vec<Class<L>> = Vec::new();
        for slot in eligible_attackers::<L, false>(s, t) {
            if !may_join(s, t, declared, slot) {
                continue;
            }
            let toward = Self::toward(s, t, &places, slot, scene)?;
            let company = (
                company_to_attack(s, t, slot),
                only_attacks_alone(s, t, slot),
            );
            let (power, needs_greater) = if has_greater {
                (
                    s.power(t, slot).to_i64(),
                    needs_greater_power_to_attack(s, t, slot),
                )
            } else {
                (0, false)
            };
            let conditional = toll::conditional(s, t, slot);
            let left_out = scene.leaves_out(slot);
            let by = payer_of(s, slot);
            let many = s.multiplicity(slot).min(UNLIMITED);
            if let Some(class) = (classes.iter_mut()).find(|class| {
                class.toward == toward
                    && class.company == company
                    && class.power == power
                    && class.needs_greater == needs_greater
                    && class.conditional == conditional
                    && class.left_out == left_out
                    && class.by == by
            }) {
                class.many = class.many.saturating_add(many).min(UNLIMITED);
                class.members.insert(slot);
            } else {
                classes.push(Class {
                    toward,
                    company,
                    power,
                    needs_greater,
                    conditional,
                    left_out,
                    many,
                    by,
                    members: Bitboard::single(slot),
                });
            }
        }
        let (mut company, mut max_power, mut max_need) = (0u16, None::<i64>, None::<i64>);
        for &slot in s.battlefield() {
            if !declared.contains(slot) {
                continue;
            }
            company = company.max(company_to_attack(s, t, slot));
            if has_greater {
                let power = s.power(t, slot).to_i64();
                max_power = Some(max_power.map_or(power, |m| m.max(power)));
                if needs_greater_power_to_attack(s, t, slot) {
                    max_need = Some(max_need.map_or(power, |m| m.max(power)));
                }
            }
        }
        let limit = attack_limit(s, t);
        Ok(Field {
            places,
            hosts: (unmet.iter())
                .map(|&host| (host, host.permanents.into()))
                .collect(),
            classes,
            left: u64::try_from(limit)
                .unwrap_or(u64::MAX)
                .saturating_sub(count)
                .min(UNLIMITED),
            count,
            company,
            max_power,
            max_need,
        })
    }

    /// [`Class::toward`] of the creature in `slot`.
    fn toward(
        s: &State<L>,
        t: &GameTable,
        places: &[Place<L>],
        slot: L::Slot,
        scene: &Scene<L::Slot>,
    ) -> Result<Vec<Option<u32>>, Full> {
        let mut toward = vec![None; places.len()];
        for &opt in attackable::targets(s, t, slot)?.as_slice() {
            let target = attack_cost::target_of(s, opt);
            if let Some(at) = places.iter().position(|place| place.target == target) {
                toward[at] = Some(obeyed_for_free(s, t, slot, target, scene)?);
            }
        }
        Ok(toward)
    }

    /// Sends `many` creatures, each of which obeys `own` there, to the place numbered `at`: what they
    /// obey, and what is left then. `None` if there is no room for them. They are of the class `of`,
    /// or were declared already by the player `by`.
    fn send(
        &self,
        (of, by): (Option<usize>, Seat),
        own: u32,
        at: usize,
        many: u64,
    ) -> Option<(i128, Field<L>)> {
        let mut rest = self.clone();
        let place = &mut rest.places[at];
        if place.room < many {
            return None;
        }
        if place.room < UNLIMITED {
            place.room -= many;
        }
        let attacked = place.attacked;
        if let Some(of) = of {
            rest.left = rest.left.checked_sub(many)?;
            rest.classes[of].many = rest.classes[of].many.checked_sub(many)?;
            let class = &rest.classes[of];
            let (company, only) = class.company;
            let (power, needs_greater) = (class.power, class.needs_greater);
            rest.count = rest.count.saturating_add(many);
            rest.company = rest.company.max(company);
            rest.max_power = Some(rest.max_power.map_or(power, |m| m.max(power)));
            if needs_greater {
                rest.max_need = Some(rest.max_need.map_or(power, |m| m.max(power)));
            }
            if only {
                rest.left = 0;
            }
        }
        let mut obeyed = i128::from(own) * i128::from(many);
        for (host, first) in &mut rest.hosts {
            if host.is_met_by(by, attacked) {
                obeyed += i128::from(std::mem::take(first));
            }
        }
        Some((obeyed, rest))
    }

    /// The most requirements that a declaration can still obey with one of the class `of` in it.
    /// `None` if no legal declaration has one.
    fn with_one_of(&self, of: usize) -> Option<i128> {
        // One that can only attack alone is no company for another.
        if self.count > 0 && self.classes[of].company.1 {
            return None;
        }
        (self.classes[of].toward.iter().enumerate())
            .filter_map(|(at, own)| {
                let (obeyed, rest) = self.send((Some(of), self.classes[of].by), (*own)?, at, 1)?;
                Some(obeyed + rest.goal()?)
            })
            .max()
    }

    /// Whether a declared creature needs one with greater power beside it, and none is declared.
    fn needs_greater_unmet(&self) -> bool {
        self.max_need
            .is_some_and(|n| self.max_power.is_none_or(|m| m <= n))
    }

    /// Whether a declared creature needs more beside it, or one with greater power, than are
    /// declared.
    fn short(&self) -> bool {
        self.count < u64::from(self.company) || self.needs_greater_unmet()
    }

    /// The most requirements that the rest of a legal declaration can obey. `None` if none is legal:
    /// a creature declared needs more beside it, or one with greater power, and no others fit.
    fn goal(&self) -> Option<i128> {
        if self.needs_greater_unmet() {
            let need = self.max_need.unwrap_or(i64::MIN);
            return (0..self.classes.len())
                .filter(|&of| !self.classes[of].needs_greater && self.classes[of].power > need)
                .filter_map(|of| self.with_one_of(of))
                .max();
        }
        // Whether some creature declared next would need still more beside it, or none.
        let company_concerned = || {
            (self.classes.iter()).any(|class| {
                self.count + 1 < u64::from(class.company.0) || (self.count == 0 && class.company.1)
            })
        };
        let power_concerned = || {
            (self.classes.iter())
                .any(|class| class.needs_greater && self.max_power.is_none_or(|m| m <= class.power))
        };
        if !self.short() && !company_concerned() {
            if !power_concerned() {
                return Some(self.most());
            }
            let mut best = self.most();
            for of in 0..self.classes.len() {
                if !self.classes[of].needs_greater
                    && self.max_power.is_none_or(|m| self.classes[of].power > m)
                    && let Some(most) = self.with_one_of(of)
                {
                    best = best.max(most);
                }
            }
            return Some(best);
        }
        let more = (0..self.classes.len())
            .filter_map(|of| self.with_one_of(of))
            .max();
        if self.short() {
            more
        } else {
            Some(more.unwrap_or(0).max(0))
        }
    }

    /// The requirements still needed to reach this scene's maximum. An earlier pick may have
    /// left too little room to reach it in this scene, even though it can reach another's maximum.
    fn scene_goal(
        &self,
        s: &State<L>,
        t: &GameTable,
        scene: &Scene<L::Slot>,
        start: Option<&State<L>>,
        already: Bitboard<L::Slot>,
    ) -> Result<Option<i128>, Full> {
        let Some(start) = start else {
            return Ok(self.goal());
        };
        let empty = Bitboard::EMPTY;
        let initial = Field::of(
            start,
            t,
            empty,
            empty,
            &scene.at_the_start(if_this::count(s, t)),
        )?;
        let hosts = |field: &Field<L>| {
            field
                .hosts
                .iter()
                .map(|&(_, first)| i128::from(first))
                .sum::<i128>()
        };
        let mut obeyed = hosts(&initial) - hosts(self);
        for &slot in s.battlefield() {
            if already.contains(slot)
                && let Some(target) = s.object(slot).attack_target()
            {
                let own = obeyed_for_free(s, t, slot, target, scene)?;
                obeyed += i128::from(own) * i128::from(s.multiplicity(slot));
            }
        }
        Ok(initial.goal().map(|goal| (goal - obeyed).max(0)))
    }

    /// [`Field::scene_goal`] of the declaration with the attackers `declared`, where nothing is asked of
    /// it but requirements ([`Scene::presence`]).
    fn measured(
        &self,
        s: &State<L>,
        t: &GameTable,
        scene: &Scene<L::Slot>,
        start: Option<&State<L>>,
        declared: Bitboard<L::Slot>,
    ) -> Result<Option<i128>, Full> {
        if scene.must_have().is_empty() {
            return self.scene_goal(s, t, scene, start, declared);
        }
        let scene = scene.with_everyone();
        let field = Field::of(s, t, declared, declared, &scene)?;
        field.scene_goal(s, t, &scene, start, declared)
    }

    fn with_target(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        opt: Opt<L>,
        scene: &Scene<L::Slot>,
    ) -> Result<Option<i128>, Full> {
        let target = attack_cost::target_of(s, opt);
        let Some(at) = self.places.iter().position(|place| place.target == target) else {
            return Ok(None);
        };
        let own = obeyed_for_free(s, t, slot, target, scene)?;
        let value = self.send((None, payer_of(s, slot)), own, at, s.multiplicity(slot));
        Ok(value.and_then(|(obeyed, rest)| Some(obeyed + rest.goal()?)))
    }

    fn whole_stack_fits(&self, slot: L::Slot, many: u64) -> bool {
        many <= self.left
            && self.classes.iter().any(|class| {
                class.members.contains(slot)
                    && (class.company.0 < 3 || many >= u64::from(class.company.0))
                    && (!class.needs_greater || self.max_power.is_some_and(|m| m > class.power))
                    && (class.toward.iter().zip(&self.places))
                        .any(|(own, place)| own.is_some() && place.room >= many)
            })
    }

    /// The same without the requirements that count only once some creature attacks ([`toll`]).
    fn unconditional(&self) -> Field<L> {
        let mut field = self.clone();
        for class in &mut field.classes {
            for own in class.toward.iter_mut().flatten() {
                *own = own.saturating_sub(class.conditional);
            }
        }
        field
    }

    /// The same with only the attacks that nobody pays for: no creature is required to attack
    /// beside another that has a place only at a cost (see CR 508.1d).
    #[cold]
    #[inline(never)]
    fn unpaid(&self, s: &State<L>, t: &GameTable) -> Result<Field<L>, Full> {
        let mut field = self.clone();
        for class in &mut field.classes {
            for &slot in (s.battlefield().iter()).filter(|&&slot| class.members.contains(slot)) {
                let owes = attack_parts::owes(s, t, slot);
                for (own, place) in class.toward.iter_mut().zip(&self.places) {
                    if owes || !attacks_for_free(s, t, slot, place.target)? {
                        *own = None;
                    }
                }
            }
        }
        Ok(field)
    }

    /// The most requirements that the creatures not declared yet can obey together, those that can
    /// only attack alone left out.
    fn most(&self) -> i128 {
        let several = |&(host, first): &(Host, u32)| {
            let others = || self.classes.iter().any(|class| class.by != host.by);
            first > 0 && (host.player.is_none() || others())
        };
        if let Some(at) = self.hosts.iter().position(several) {
            return self.most_sending_to(at);
        }
        let gains = self.hosts.iter().any(|&(_, first)| first > 0)
            || (self.classes.iter()).any(|class| class.toward.iter().flatten().any(|&own| own > 0));
        if !gains {
            return 0;
        }
        let (class, place) = (2, 2 + self.classes.len());
        let host = place + self.places.len();
        let mut flow = Flow::new(host + self.hosts.len());
        let together = self.classes.iter().enumerate().filter(|(_, of)| {
            !of.company.1 && (!of.needs_greater || self.max_power.is_some_and(|m| m > of.power))
        });
        for (i, of) in together {
            flow.edge(Flow::SOURCE, class + i, of.many, 0);
            for (at, own) in of.toward.iter().enumerate() {
                if let Some(own) = *own {
                    flow.edge(class + i, place + at, of.many, own.into());
                }
            }
        }
        for (at, of) in self.places.iter().enumerate() {
            let number = (self.hosts.iter())
                .position(|&(host, _)| of.attacked.is_some() && host.player == of.attacked);
            let next = number.map_or(Flow::SINK, |number| host + number);
            flow.edge(place + at, next, of.room, 0);
        }
        for (number, &(_, first)) in self.hosts.iter().enumerate() {
            flow.edge(host + number, Flow::SINK, 1, first.into());
            flow.edge(host + number, Flow::SINK, UNLIMITED, 0);
        }
        flow.most(self.left)
    }

    /// [`Field::most`] where the host at `at` asks for a creature of one of several players, or for an
    /// attack on anything: a flow counts whom creatures attack but not whose they are, so each way to
    /// send one there, or none, is tried.
    #[cold]
    #[inline(never)]
    fn most_sending_to(&self, at: usize) -> i128 {
        let mut nobody = self.clone();
        nobody.hosts[at].1 = 0;
        let mut best = nobody.most();
        for (of, class) in self.classes.iter().enumerate() {
            if class.company.1
                || class.by != self.hosts[at].0.by
                || (class.needs_greater && self.max_power.is_none_or(|m| m <= class.power))
            {
                continue;
            }
            for (place, own) in class.toward.iter().enumerate() {
                let sent = own.filter(|_| {
                    (self.hosts[at].0).is_met_by(class.by, self.places[place].attacked)
                });
                if let Some((obeyed, rest)) =
                    sent.and_then(|own| self.send((Some(of), class.by), own, place, 1))
                {
                    best = best.max(obeyed + rest.most());
                }
            }
        }
        best
    }

    /// The same with only the creatures of the players that `may` accepts, all of which `scene` has
    /// attack.
    fn of_players(&self, may: &dyn Fn(Seat) -> bool) -> Field<L> {
        let mut field = self.clone();
        (field.classes).retain(|class| !class.left_out && may(class.by));
        field
    }

    /// The creatures with one of which a declaration can still obey `goal` requirements.
    fn reaching(&self, goal: i128) -> Bitboard<L::Slot> {
        let mut found = Bitboard::EMPTY;
        for (of, class) in self.classes.iter().enumerate() {
            if self.with_one_of(of).is_some_and(|most| most >= goal) {
                found |= class.members;
            }
        }
        found
    }
}

/// How many of its own requirements the creature in `slot` obeys by attacking `target`: none if that
/// costs something (see CR 508.1d).
fn obeyed_for_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
    scene: &Scene<L::Slot>,
) -> Result<u32, Full> {
    if attacks_for_free(s, t, slot, target)? {
        let own = obeyed_at(s, t, slot, target)?;
        let more = scene.more(slot);
        if more > 0 && !attackable::always_pays(s, t, slot)? {
            return Ok(own + more);
        }
        Ok(own)
    } else {
        Ok(0)
    }
}

/// The picks of the declaration ([`super::attack_options`]): each creature with which it can still
/// obey the most requirements, and done if nothing more can be obeyed.
#[cold]
#[inline(never)]
pub(super) fn attack_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let attackers = collapse(s, declarable(s, t));
    let (finished, later) = (done(s), later(s));
    let priced = attack_cost::possible(t);
    let declared = attack_cost::attacking(s);
    let scenes = if together::possible(s, t) {
        together::scenes(s, t, declared)
    } else {
        vec![Scene::default()]
    };
    let start = (!declared.is_empty() && scenes.iter().any(Scene::has_requirements))
        .then(|| together::before_attackers(s, t, declared))
        .transpose()?;
    let mut fields = Vec::new();
    let mut may_finish = false;
    let mut kept = Bitboard::EMPTY;
    for scene in &scenes {
        let field = Field::of(s, t, declared, declared, scene)?;
        let legal = field.measured(s, t, scene, start.as_ref(), declared)?;
        let goal = legal.unwrap_or(0);
        if scene.is_plain() {
            // Requirements that only count once some creature attacks still allow no attack.
            let can_stay_home = || {
                declared.is_empty()
                    && toll::conditional_possible(s, t)
                    && field.unconditional().goal() == Some(0)
            };
            may_finish = legal.is_none() || (!field.short() && (goal == 0 || can_stay_home()));
            if may_finish
                && one_attacker::demanded(s, t, usize::try_from(field.count).unwrap_or(usize::MAX))
            {
                let unpaid = field.unpaid(s, t)?;
                may_finish = (0..unpaid.classes.len()).all(|of| unpaid.with_one_of(of).is_none());
            }
        }
        let goal = goal + i128::from(scene.presence(&|slot| attack_parts::owes(s, t, slot)));
        // A player may finish too once a teammate still to declare can go on to a legal attack.
        if !may_finish && !later.is_empty() {
            let theirs = field.of_players(&|by| later.contains(by)).reaching(goal);
            for &slot in s.battlefield() {
                may_finish = may_finish
                    || theirs.contains(slot) && (!priced || attackable::payable(s, t, slot)?);
            }
        }
        let field = field.of_players(&|by| !finished.contains(by));
        kept |= field.reaching(goal) & attackers;
        fields.push((field, goal));
    }
    if priced {
        let mut payable = Bitboard::EMPTY;
        for &slot in s.battlefield() {
            if kept.contains(slot) && attackable::payable(s, t, slot)? {
                payable.insert(slot);
            }
        }
        kept = payable;
    }
    // A creature that would tap for the mana that pays for another may be all that is left.
    if may_finish || kept.is_empty() {
        list.push(Opt::Done)?;
    }
    Candidates::<L>::extend_options(list, kept, |out, slot| {
        out.push(Opt::attack(slot))?;
        let many = s.multiplicity(slot);
        if L::Multiplicity::SUPPORTED
            && many > 1
            && !priced
            && fields
                .iter()
                .any(|(field, goal)| *goal == 0 && field.whole_stack_fits(slot, many))
        {
            out.push(Opt::AttackAll(slot))?;
        }
        Ok(())
    })?;
    if t.can(Capability::Banding) {
        banding::append_attack_options(s, t, kept, list, |slot, first| {
            let fits = fields.iter().any(|(field, goal)| {
                // The creature attacks what the band does.
                let most = || {
                    let target = s.object(first).attack_target()?;
                    let at = field
                        .places
                        .iter()
                        .position(|place| place.target == target)?;
                    let of = field
                        .classes
                        .iter()
                        .position(|class| class.members.contains(slot))?;
                    let (obeyed, rest) = field.send(
                        (Some(of), field.classes[of].by),
                        field.classes[of].toward[at]?,
                        at,
                        1,
                    )?;
                    Some(obeyed + rest.goal()?)
                };
                most().is_some_and(|most| most >= *goal)
            });
            Ok(fits && (!priced || attack_cost::pays_to_join(s, t, slot, first)?))
        })?;
    }
    Ok(())
}

/// Keeps of the targets offered to `attacker`, just chosen, those that leave a declaration that obeys
/// the most requirements without paying, and all of them if none leaves a legal one.
#[cold]
#[inline(never)]
pub(super) fn keep_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let finished = done(s);
    let declared = attack_cost::attacking(s);
    let others = declared.filter(|slot| slot != attacker);
    let scenes = if together::possible(s, t) && applies(s, t) {
        together::scenes(s, t, declared)
    } else {
        Vec::new()
    };
    if scenes.iter().any(Scene::has_requirements) {
        let start = together::before_attackers(s, t, declared)?;
        let mut allowed = vec![false; targets.len()];
        for scene in scenes {
            let scene = scene.without_presence();
            let mut field = Field::of(s, t, others, declared, &scene)?;
            let goal = field
                .scene_goal(s, t, &scene, Some(&start), others)?
                .unwrap_or(0);
            field = field.of_players(&|by| !finished.contains(by));
            for (i, &opt) in targets.as_slice().iter().enumerate() {
                allowed[i] |= field
                    .with_target(s, t, attacker, opt, &scene)?
                    .is_some_and(|value| value >= goal);
            }
        }
        let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
        for (&opt, allowed) in targets.as_slice().iter().zip(allowed) {
            if allowed {
                kept.push(opt)?;
            }
        }
        if !kept.is_empty() {
            *targets = kept;
            return Ok(());
        }
    }

    let scene = Scene::default();
    let field = Field::of(s, t, others, declared, &scene)?;
    let field = field.of_players(&|by| !finished.contains(by));
    let mut values: Vec<(Opt<L>, i128)> = Vec::new();
    for &opt in targets.as_slice() {
        if let Some(value) = field.with_target(s, t, attacker, opt, &scene)? {
            values.push((opt, value));
        }
    }
    let Some(most) = values.iter().map(|&(_, value)| value).max() else {
        return Ok(());
    };
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for (opt, value) in values {
        if value == most {
            kept.push(opt)?;
        }
    }
    *targets = kept;
    Ok(())
}
