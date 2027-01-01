//! Which creatures can be declared as attackers next while a requirement to attack, or a restriction
//! on attacking alone, is in force, and whether the declaration may end (see [CR 508.1d]): "If the
//! number of requirements that are being obeyed is fewer than the maximum possible number of
//! requirements that could be obeyed without disobeying any restrictions, the declaration of
//! attackers is illegal."
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Part of the declaration of attackers (CR 508.1).

use super::attack_scores::Chosen;
use super::board::{AttackBoard, AttackPick};
use super::company::{can_be_completed, list_tokens, most_company};
use super::hosts::{self, Host, Hosts, Joining};
use super::if_this;
use super::one_attacker;
use super::places::free_places;
use super::solitary::{Solitary, may_join, only_attacks_alone};
use super::together::{self, Scene};
use super::toll;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::combat::attack_cost::{self, AttackCosts};
use crate::combat::crowded as limits;
use crate::combat::shared_attack::{done, later, may_declare};
use crate::combat::unattackable::limits_possible;
use crate::combat::{attack_parts, attackable, eligible_attackers};
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_kernel::stacks::TokenMultiplicity as _;

/// What is known of a declaration under way before its requirements are counted.
pub(super) struct Declaration<'a, L: Layout> {
    /// The creatures that can be declared next, one of each that are alike.
    pub(super) attackers: Bitboard<L::Slot>,
    pub(super) declared: Bitboard<L::Slot>,
    pub(super) limit: usize,
    pub(super) costs: Option<&'a AttackCosts<L>>,
    /// The creatures that owe a cost wherever they may attack.
    pub(super) always_pay: Bitboard<L::Slot>,
    /// The players some creature must still attack.
    pub(super) unmet: Vec<Host>,
    /// Whether some creature may have a requirement to attack.
    pub(super) has_requirement: bool,
    /// Whether some requirement counts only once some creature attacks.
    pub(super) conditional: bool,
    /// Whether the player still has to declare some attacker ([`one_attacker`]).
    pub(super) must_attack: bool,
}

/// What the player may do next in a declaration.
pub(super) struct Picks<S: SlotId> {
    /// Whether the declaration may end as it is.
    pub(super) done: bool,
    /// The creatures that may be declared next.
    pub(super) kept: Bitboard<S>,
    /// What tells whether a creature may join a band, one of which has to allow it. None if
    /// nothing keeps a creature from attacking what the band does.
    pub(super) joining: Vec<Joining<S>>,
}

/// Whose creatures count among those still to declare ([`Declaration::parts`]).
#[derive(Clone, Copy)]
enum Whose {
    /// Those of the whole team, for the most that its attack can obey.
    Everyone,
    /// Those of the players who are still to declare.
    Undeclared,
    /// Those of these players.
    Of(PlayerSet),
}

impl Whose {
    /// Those who are still to declare: everyone, unless a teammate finished.
    fn undeclared<L: Layout>(s: &State<L>) -> Whose {
        if done(s).is_empty() {
            Whose::Everyone
        } else {
            Whose::Undeclared
        }
    }

    fn has<L: Layout>(self, s: &State<L>, slot: L::Slot) -> bool {
        match self {
            Whose::Everyone => true,
            Whose::Undeclared => may_declare(s, slot),
            Whose::Of(players) => players.contains(s.controller(slot)),
        }
    }
}

/// The creatures still to declare, those that can only attack alone apart from the rest.
struct Parts<S: SlotId> {
    board: AttackBoard<S>,
    solitary: Solitary<S>,
    hosts: Hosts,
}

impl<S: SlotId> Parts<S> {
    /// The most requirements that a completion of the declaration obeys.
    fn best<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<u32, Full> {
        let together = self.hosts.best(&self.board, s, t, None, costs)?;
        Ok(together
            .max(self.solitary.best(s, t, None, costs)?)
            .unwrap_or(0))
    }

    /// Whether some completion with an attacker costs nothing ([`one_attacker::completes`]).
    fn attack_unpaid<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<bool, Full> {
        one_attacker::completes(s, t, &self.board, &self.hosts, &self.solitary, costs)
    }
}

/// The creatures that owe a cost wherever they may attack, though another could attack for free or
/// for less: each is offered while a target of its own can be paid for.
pub(super) fn always_paying<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut paying = Bitboard::EMPTY;
    for slot in eligible_attackers::<L, false>(s, t) {
        if may_join(s, t, declared, slot) && attackable::always_pays(s, t, slot)? {
            paying.insert(slot);
        }
    }
    Ok(paying)
}

impl<L: Layout> Declaration<'_, L> {
    pub(super) fn picks(&self, s: &State<L>, t: &GameTable) -> Result<Picks<L::Slot>, Full> {
        if self.has_requirement && together::possible(s, t) {
            self.picks_together(s, t)
        } else {
            self.picks_in(s, t, &Scene::default(), None)
        }
    }

    /// [`Declaration::picks`] in a game with a card that has some creatures attack together
    /// ([`together`]): what some [`Scene`] allows.
    #[cold]
    #[inline(never)]
    fn picks_together(&self, s: &State<L>, t: &GameTable) -> Result<Picks<L::Slot>, Full> {
        let scenes = together::scenes(s, t, self.declared);
        // The attackers declared so far may have set off a requirement that they leave no room to
        // obey as well as another declaration would have, so the most that can be obeyed is counted
        // from the start of the declaration.
        let picks = self.picks_of(s, t, &scenes, true)?;
        if picks.done || !picks.kept.is_empty() {
            return Ok(picks);
        }
        // Whom the attackers attack is counted at the best for each of them, so that count can be
        // out of reach. The most that can still be obeyed is the measure then.
        self.picks_of(s, t, &scenes, false)
    }

    fn picks_of(
        &self,
        s: &State<L>,
        t: &GameTable,
        scenes: &[Scene<L::Slot>],
        at_the_start: bool,
    ) -> Result<Picks<L::Slot>, Full> {
        let mut all = Picks {
            done: false,
            kept: Bitboard::EMPTY,
            joining: Vec::new(),
        };
        for scene in scenes {
            let goal = if at_the_start && !self.declared.is_empty() {
                Some(self.most_from_the_start(s, t, scene)?)
            } else {
                None
            };
            let picks = self.picks_in(s, t, scene, goal)?;
            all.done |= picks.done;
            all.kept |= picks.kept;
            all.joining.extend(picks.joining);
        }
        Ok(all)
    }

    /// The most requirements that any declaration can obey, of those that `scene` asks, but for
    /// those to attack a player whom a declared creature attacks by now, which nothing counts of
    /// the declaration under way.
    fn most_from_the_start(
        &self,
        s: &State<L>,
        t: &GameTable,
        scene: &Scene<L::Slot>,
    ) -> Result<u32, Full> {
        let start = together::before_attackers(s, t, self.declared)?;
        let costs = AttackCosts::of(&start, t)?;
        let declared = Bitboard::EMPTY;
        let declaration = Declaration {
            attackers: Bitboard::EMPTY,
            declared,
            limit: self.limit,
            costs: costs.as_ref(),
            always_pay: if costs.is_some() {
                always_paying(&start, t, declared)?
            } else {
                declared
            },
            unmet: hosts::unmet(&start, t, declared),
            has_requirement: true,
            conditional: self.conditional,
            must_attack: false,
        };
        let weight =
            |hosts: &[Host]| -> u32 { (hosts.iter()).map(|host| u32::from(host.permanents)).sum() };
        let met = weight(&declaration.unmet).saturating_sub(weight(&self.unmet));
        let scene = scene.at_the_start(if_this::count(s, t));
        let parts = declaration.parts(&start, t, &scene, Whose::Everyone)?;
        let most = parts.best(&start, t, declaration.costs)?;
        Ok(most.saturating_sub(met))
    }

    /// The creature in `slot` as `scene` counts its requirements.
    fn pick(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        scene: &Scene<L::Slot>,
    ) -> Result<AttackPick<L::Slot>, Full> {
        let mut pick = AttackPick::of(s, t, slot, self.has_requirement)?;
        if !scene.is_plain() {
            pick.required += self.more(s, t, slot, scene);
        }
        Ok(pick)
    }

    /// How many requirements `scene` adds to the creature in `slot`: none if it owes a cost, which
    /// it is never required to pay.
    fn more(&self, s: &State<L>, t: &GameTable, slot: L::Slot, scene: &Scene<L::Slot>) -> u32 {
        if self.always_pay.contains(slot) || attack_parts::owes(s, t, slot) {
            0
        } else {
            scene.more(slot)
        }
    }

    /// The creatures still to declare of `whose`, with those declared and what requires them.
    fn parts(
        &self,
        s: &State<L>,
        t: &GameTable,
        scene: &Scene<L::Slot>,
        whose: Whose,
    ) -> Result<Parts<L::Slot>, Full> {
        let (declared, costs) = (self.declared, self.costs);
        let has_alone = !t.rules_of(RuleKind::Alone).is_empty();
        let rules = |slot| self.pick(s, t, slot, scene);
        let mut chosen = Chosen::default();
        for &slot in s
            .battlefield()
            .iter()
            .filter(|&&slot| declared.contains(slot))
        {
            let pick = rules(slot)?;
            chosen = chosen.with(pick.counted());
        }
        let free = if (costs.is_some() && limits_possible(t)) || limits::possible(t) {
            free_places(s, t)?
        } else {
            None
        };
        let mut board = AttackBoard {
            declared,
            free,
            chosen,
            limit: self.limit,
            paying: costs.map_or(0, |_| attack_cost::attacking_at_a_cost(s, t, declared)),
            eligible: eligible_attackers::<L, false>(s, t)
                .filter(|&slot| {
                    !self.always_pay.contains(slot)
                        && !scene.leaves_out(slot)
                        && whose.has(s, slot)
                        && may_join(s, t, declared, slot)
                })
                .map(rules)
                .collect::<Result<_, _>>()?,
        };
        if L::Multiplicity::SUPPORTED && has_alone {
            // Tokens of one stack are company for each other.
            let most = most_company(&board);
            list_tokens(s, &mut board.eligible, most);
        }
        let mut solitary = Solitary::split_from(&mut board, s, t, &self.unmet, costs)?;
        let mut hosts = Hosts::of(s, t, self.unmet.clone(), &mut board.eligible, costs)?;
        if !scene.is_plain() {
            let of = |slot| self.more(s, t, slot, scene);
            solitary = solitary.sent_with_more(&of);
            hosts = hosts.with_more(&board, &of);
        }
        Ok(Parts {
            board,
            solitary,
            hosts,
        })
    }

    /// [`Declaration::picks`] of the declarations that `scene` describes, of which one is legal that
    /// obeys `goal` requirements, or as many as any completion can.
    fn picks_in(
        &self,
        s: &State<L>,
        t: &GameTable,
        scene: &Scene<L::Slot>,
        goal: Option<u32>,
    ) -> Result<Picks<L::Slot>, Full> {
        let costs = self.costs;
        let parts = self.parts(s, t, scene, Whose::undeclared(s))?;
        // The most that can be obeyed is of every creature, those that this scene leaves home too, and
        // those that a teammate who finished left home.
        let everyone =
            if scene.leaves_some_out() || !scene.must_have().is_empty() || !done(s).is_empty() {
                Some(self.parts(s, t, &scene.with_everyone(), Whose::Everyone)?)
            } else {
                None
            };
        let measured = everyone.as_ref().unwrap_or(&parts);
        let goal = match goal {
            Some(goal) => goal,
            None => measured.best(s, t, costs)?,
        };
        let chosen = parts.board.chosen;
        let mut finished = scene.is_plain()
            && chosen.count <= self.limit
            && !chosen.short_of_company()
            && !chosen.needs_greater_unmet()
            && !chosen.partners.unmet()
            && (chosen.obeyed >= goal
                || (self.conditional
                    && chosen.count == 0
                    && toll::allows_no_attack(
                        s,
                        t,
                        &measured.board,
                        &measured.hosts,
                        &measured.solitary,
                        costs,
                    )?))
            && !(self.must_attack && measured.attack_unpaid(s, t, costs)?);
        // A player may finish too once a teammate still to declare can go on to a legal attack.
        let later = later(s);
        if !finished && !later.is_empty() {
            let of_them = Whose::Of(later);
            let rest = self.parts(s, t, scene, of_them)?;
            finished = !(self.kept(s, t, scene, goal, &rest, of_them)?).is_empty();
        }
        let whose = Whose::undeclared(s);
        let kept = self.kept(s, t, scene, goal, &parts, whose)? & self.attackers;
        let Parts { board, hosts, .. } = parts;
        let mut joining = Vec::new();
        if !hosts.is_empty() || !t.rules_of(RuleKind::AttacksPermanent).is_empty() {
            joining.push(Joining {
                hosts,
                board,
                goal: goal + self.presence(s, t, scene),
                scene: scene.clone(),
            });
        }
        Ok(Picks {
            done: finished,
            kept,
            joining,
        })
    }

    /// [`Scene::presence`], where a creature that owes a cost counts nothing.
    fn presence(&self, s: &State<L>, t: &GameTable, scene: &Scene<L::Slot>) -> u32 {
        scene.presence(&|slot| self.always_pay.contains(slot) || attack_parts::owes(s, t, slot))
    }

    /// The creatures of `parts`, those of `whose`, of which a declaration that `scene` describes and
    /// that obeys `goal` requirements can have each. Where no teammate is still to declare, only the
    /// creatures that can be declared next are tried.
    fn kept(
        &self,
        s: &State<L>,
        t: &GameTable,
        scene: &Scene<L::Slot>,
        goal: u32,
        parts: &Parts<L::Slot>,
        whose: Whose,
    ) -> Result<Bitboard<L::Slot>, Full> {
        let costs = self.costs;
        let has_alone = !t.rules_of(RuleKind::Alone).is_empty();
        let goal = goal + self.presence(s, t, scene);
        let Parts {
            board,
            solitary,
            hosts,
        } = parts;
        // The creatures that owe a cost, which are company for the others once they are paid for.
        let mut payers = Vec::new();
        if has_alone {
            for &slot in s.battlefield() {
                if self.always_pay.contains(slot)
                    && !scene.leaves_out(slot)
                    && whose.has(s, slot)
                    && !only_attacks_alone(s, t, slot)
                {
                    payers.push(self.pick(s, t, slot, scene)?);
                }
            }
            if L::Multiplicity::SUPPORTED {
                list_tokens(s, &mut payers, most_company(board).max(2));
            }
        }
        let taps = has_alone && !t.rules_of(RuleKind::AttackCostPart).is_empty();
        let allows = |pick: AttackPick<L::Slot>| {
            // A creature that would have to tap this one is no company for it.
            if taps && !attackable::payable(s, t, pick.slot)? {
                return Ok(false);
            }
            if only_attacks_alone(s, t, pick.slot) {
                let best = solitary.best(s, t, Some(pick), costs)?;
                return Ok(best.is_some_and(|n| n >= goal));
            }
            match hosts.best(board, s, t, Some(pick), costs)? {
                Some(n) => Ok(n >= goal),
                // The completions counted add only creatures that can attack for free. One that owes a
                // cost is company too for a creature that can't attack without others or needs
                // greater power.
                None => Ok::<_, Full>(
                    can_be_completed(board, &payers, pick, goal)
                        && attackable::payable(s, t, pick.slot)?,
                ),
            }
        };
        let asked = |slot| match whose {
            Whose::Of(_) => whose.has(s, slot),
            Whose::Everyone | Whose::Undeclared => self.attackers.contains(slot),
        };
        let mut kept = Bitboard::EMPTY;
        for &pick in board.eligible.iter().chain(solitary.eligible()) {
            if asked(pick.slot) && allows(pick)? {
                kept.insert(pick.slot);
            }
        }
        for slot in s.battlefield().iter().copied() {
            if self.always_pay.contains(slot)
                && !scene.leaves_out(slot)
                && asked(slot)
                && attackable::payable(s, t, slot)?
                && allows(self.pick(s, t, slot, scene)?)?
            {
                kept.insert(slot);
            }
        }
        Ok(kept)
    }
}
