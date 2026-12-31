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
//! This finds the picks where no creature needs one with greater power beside it ([`applies`]). The other declarations count the places left as a whole (`places`), and
//! this chooses among what a creature may attack for them too ([`keep_targets`]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use super::hosts::{self, attacked, obeyed_at};
use super::solitary::{company_to_attack, may_join, only_attacks_alone};
use super::together::{self, Scene};
use super::{Also, attack_limit, if_this, needs_greater_power_to_attack, one_attacker, toll};
use crate::bitboard::Bitboard;
use crate::combat::attack_cost;
use crate::combat::unattackable::declared_targets;
use crate::combat::{attack_parts, attackable, banding, crowded, eligible_attackers};
use crate::continuous::combat_rules::{attack_prices, attacks_for_free};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::{Capability, GameTable};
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
    let active = s.turn().active();
    let needs_greater = || {
        !t.rules_of(RuleKind::Alone).is_empty()
            && (s.permanents_with_derived()).any(|(slot, d)| {
                d.controller == active
                    && (needs_greater_power_to_attack(s, t, slot)
                        || Also::of(s, t, slot, true).needs_any())
            })
    };
    t.rules_of(RuleKind::AttackCostPart).is_empty() && crowded::in_force(s, t) && !needs_greater()
}

/// Something that can be attacked.
#[derive(Clone)]
struct Place<L: Layout> {
    target: AttackTarget<L>,
    room: u64,
    /// The player nobody attacks yet whom one creature must attack, by number, if attacking this
    /// attacks them ([`hosts`]).
    host: Option<usize>,
}

/// Creatures not declared yet that obey the same number of requirements at each place.
#[derive(Clone)]
struct Class<L: Layout> {
    /// How many of its own requirements one obeys at each place. `None` where it can't attack.
    toward: Vec<Option<u32>>,
    /// The fewest attackers that a declaration with one has ([`company_to_attack`]), and whether one
    /// can only attack alone.
    company: (u16, bool),
    /// How many of the requirements in `toward` count only once some creature attacks ([`toll`]).
    conditional: u32,
    /// Attacking would set off a requirement outside this scene.
    left_out: bool,
    many: u64,
    members: Bitboard<L::Slot>,
}

/// What is left of the declaration.
#[derive(Clone)]
struct Field<L: Layout> {
    places: Vec<Place<L>>,
    /// The requirements that the first creature sent to each host obeys. 0 once one was sent.
    hosts: Vec<u32>,
    classes: Vec<Class<L>>,
    /// How many more creatures can be declared.
    left: u64,
    /// How many are declared.
    count: u64,
    /// The fewest that a declaration with those has ([`company_to_attack`]).
    company: u16,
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
            let host = attacked(s, target)
                .and_then(|player| unmet.iter().position(|host| host.player == player));
            let mut room = crowded::room_at(s, t, target).unwrap_or(UNLIMITED);
            // A place that costs something has room for as many as can be paid for.
            if priced && !attack_prices::is_free(s, t, target)? {
                room = attack_cost::affordable(s, t, others, target, room.min(able))?;
            }
            places.push(Place { target, room, host });
        }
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
            let conditional = toll::conditional(s, t, slot);
            let left_out = scene.leaves_out(slot);
            let many = s.multiplicity(slot).min(UNLIMITED);
            if let Some(class) = (classes.iter_mut()).find(|class| {
                class.toward == toward
                    && class.company == company
                    && class.conditional == conditional
                    && class.left_out == left_out
            }) {
                class.many = class.many.saturating_add(many).min(UNLIMITED);
                class.members.insert(slot);
            } else {
                classes.push(Class {
                    toward,
                    company,
                    conditional,
                    left_out,
                    many,
                    members: Bitboard::single(slot),
                });
            }
        }
        let limit = attack_limit(s, t, s.turn().active());
        Ok(Field {
            places,
            hosts: unmet.iter().map(|host| host.permanents.into()).collect(),
            classes,
            left: u64::try_from(limit)
                .unwrap_or(u64::MAX)
                .saturating_sub(count)
                .min(UNLIMITED),
            count,
            company: (s.battlefield().iter())
                .filter(|&&slot| declared.contains(slot))
                .map(|&slot| company_to_attack(s, t, slot))
                .max()
                .unwrap_or(0),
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
    /// or were declared already.
    fn send(&self, of: Option<usize>, own: u32, at: usize, many: u64) -> Option<(i128, Field<L>)> {
        let mut rest = self.clone();
        let place = &mut rest.places[at];
        if place.room < many {
            return None;
        }
        if place.room < UNLIMITED {
            place.room -= many;
        }
        let host = place.host;
        if let Some(of) = of {
            rest.left = rest.left.checked_sub(many)?;
            rest.classes[of].many = rest.classes[of].many.checked_sub(many)?;
            let (company, only) = rest.classes[of].company;
            rest.count = rest.count.saturating_add(many);
            rest.company = rest.company.max(company);
            if only {
                rest.left = 0;
            }
        }
        let first = host.map_or(0, |host| std::mem::take(&mut rest.hosts[host]));
        Some((i128::from(own) * i128::from(many) + i128::from(first), rest))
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
                let (obeyed, rest) = self.send(Some(of), (*own)?, at, 1)?;
                Some(obeyed + rest.goal()?)
            })
            .max()
    }

    /// Whether a declared creature needs more beside it than are declared.
    fn short(&self) -> bool {
        self.count < u64::from(self.company)
    }

    /// The most requirements that the rest of a legal declaration can obey. `None` if none is legal:
    /// a creature declared needs more beside it, and too few others have a place.
    fn goal(&self) -> Option<i128> {
        // Whether some creature declared next would need still more beside it, or none.
        let concerned = || {
            (self.classes.iter()).any(|class| {
                self.count + 1 < u64::from(class.company.0) || (self.count == 0 && class.company.1)
            })
        };
        if !(self.short() || concerned()) {
            return Some(self.most());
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
        let hosts = |field: &Field<L>| field.hosts.iter().copied().map(i128::from).sum::<i128>();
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
        let value = self.send(None, own, at, s.multiplicity(slot));
        Ok(value.and_then(|(obeyed, rest)| Some(obeyed + rest.goal()?)))
    }

    fn whole_stack_fits(&self, slot: L::Slot, many: u64) -> bool {
        many <= self.left
            && self.classes.iter().any(|class| {
                class.members.contains(slot)
                    && (class.company.0 < 3 || many >= u64::from(class.company.0))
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
        let gains = self.hosts.iter().any(|&first| first > 0)
            || (self.classes.iter()).any(|class| class.toward.iter().flatten().any(|&own| own > 0));
        if !gains {
            return 0;
        }
        let (class, place) = (2, 2 + self.classes.len());
        let host = place + self.places.len();
        let mut flow = Flow::new(host + self.hosts.len());
        let together = self
            .classes
            .iter()
            .enumerate()
            .filter(|(_, of)| !of.company.1);
        for (i, of) in together {
            flow.edge(Flow::SOURCE, class + i, of.many, 0);
            for (at, own) in of.toward.iter().enumerate() {
                if let Some(own) = *own {
                    flow.edge(class + i, place + at, of.many, own.into());
                }
            }
        }
        for (at, of) in self.places.iter().enumerate() {
            let next = of.host.map_or(Flow::SINK, |number| host + number);
            flow.edge(place + at, next, of.room, 0);
        }
        for (number, &first) in self.hosts.iter().enumerate() {
            flow.edge(host + number, Flow::SINK, 1, first.into());
            flow.edge(host + number, Flow::SINK, UNLIMITED, 0);
        }
        flow.most(self.left)
    }
}

/// An edge that has `room` left for creatures, each of which obeys `gain` requirements by taking it.
struct Edge {
    from: usize,
    to: usize,
    room: u64,
    gain: i64,
}

/// A network from the creatures to what they attack. The edge at an odd place in the list takes back
/// what the one before it carries.
struct Flow {
    nodes: usize,
    edges: Vec<Edge>,
}

impl Flow {
    const SOURCE: usize = 0;
    const SINK: usize = 1;

    fn new(nodes: usize) -> Flow {
        Flow {
            nodes,
            edges: Vec::new(),
        }
    }

    fn edge(&mut self, from: usize, to: usize, room: u64, gain: i64) {
        self.edges.push(Edge {
            from,
            to,
            room,
            gain,
        });
        self.edges.push(Edge {
            from: to,
            to: from,
            room: 0,
            gain: -gain,
        });
    }

    /// The most that up to `left` creatures gain. Each step sends creatures along the path that gains
    /// the most for each, and no later path gains more, so it stops at the first that gains nothing.
    fn most(mut self, mut left: u64) -> i128 {
        let mut total = 0;
        while left > 0 {
            let Some((gain, path)) = self.best_path() else {
                break;
            };
            let carried = (path.iter())
                .map(|&edge| self.edges[edge].room)
                .fold(left, u64::min);
            for &edge in &path {
                self.edges[edge].room -= carried;
                self.edges[edge ^ 1].room += carried;
            }
            left -= carried;
            total += i128::from(gain) * i128::from(carried);
        }
        total
    }

    /// The path from the source to the sink that gains the most for each creature, if one gains
    /// anything. No cycle gains, so a node is reached the best way after as many rounds as there are
    /// nodes at most.
    fn best_path(&self) -> Option<(i64, Vec<usize>)> {
        let mut reached: Vec<Option<(i64, usize)>> = vec![None; self.nodes];
        reached[Self::SOURCE] = Some((0, usize::MAX));
        for _ in 0..self.nodes {
            let mut changed = false;
            for (at, edge) in self
                .edges
                .iter()
                .enumerate()
                .filter(|(_, edge)| edge.room > 0)
            {
                let Some((so_far, _)) = reached[edge.from] else {
                    continue;
                };
                let gain = so_far + edge.gain;
                if reached[edge.to].is_none_or(|(best, _)| gain > best) {
                    reached[edge.to] = Some((gain, at));
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let (gain, mut edge) = reached[Self::SINK]?;
        if gain <= 0 {
            return None;
        }
        let mut path = Vec::new();
        while edge != usize::MAX {
            path.push(edge);
            edge = reached[self.edges[edge].from]?.1;
        }
        Some((gain, path))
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
    let attackers = collapse(s, eligible_attackers::<L, false>(s, t).collect());
    let declared = attack_cost::attacking(s);
    let scenes = if together::possible(t) {
        together::scenes(s, t, declared)
    } else {
        vec![Scene::default()]
    };
    let start = (!declared.is_empty() && scenes.iter().any(Scene::has_requirements))
        .then(|| together::before_attackers(s, declared));
    let mut fields = Vec::new();
    let mut done = false;
    let mut kept = Bitboard::EMPTY;
    for scene in &scenes {
        let mut field = Field::of(s, t, declared, declared, scene)?;
        let legal = field.scene_goal(s, t, scene, start.as_ref(), declared)?;
        let goal = legal.unwrap_or(0);
        if scene.is_plain() {
            // Requirements that only count once some creature attacks still allow no attack.
            let can_stay_home = || {
                declared.is_empty()
                    && toll::conditional_possible(s, t)
                    && field.unconditional().goal() == Some(0)
            };
            done = legal.is_none() || (!field.short() && (goal == 0 || can_stay_home()));
            if done
                && one_attacker::demanded(s, t, usize::try_from(field.count).unwrap_or(usize::MAX))
            {
                let unpaid = field.unpaid(s, t)?;
                done = (0..unpaid.classes.len()).all(|of| unpaid.with_one_of(of).is_none());
            }
        }
        field.classes.retain(|class| !class.left_out);
        for (of, class) in field.classes.iter().enumerate() {
            if field.with_one_of(of).is_some_and(|most| most >= goal) {
                kept |= class.members & attackers;
            }
        }
        fields.push((field, goal));
    }
    let priced = attack_cost::possible(t);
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
    if done || kept.is_empty() {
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
                    let (obeyed, rest) =
                        field.send(Some(of), field.classes[of].toward[at]?, at, 1)?;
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
    let declared = attack_cost::attacking(s);
    let others = declared.filter(|slot| slot != attacker);
    let scenes = if together::possible(t) && applies(s, t) {
        together::scenes(s, t, declared)
    } else {
        Vec::new()
    };
    if scenes.iter().any(Scene::has_requirements) {
        let start = together::before_attackers(s, declared);
        let mut allowed = vec![false; targets.len()];
        for scene in scenes {
            let mut field = Field::of(s, t, others, declared, &scene)?;
            let goal = field
                .scene_goal(s, t, &scene, Some(&start), others)?
                .unwrap_or(0);
            field.classes.retain(|class| !class.left_out);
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
