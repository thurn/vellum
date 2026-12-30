//! The declare shape: creatures each aimed at something, the attackers and what each attacks,
//! or the blockers and the attackers they block.
//!
//! [CR 508.1a](https://yawgatog.com/resources/magic-rules/#R5081a): "The active player
//! chooses which creatures that they control, if any, will attack."
//! [CR 508.1b](https://yawgatog.com/resources/magic-rules/#R5081b): "If the defending player
//! controls any planeswalkers, ... the active player announces which player, planeswalker, or
//! battle each of the chosen creatures is attacking."
//! [CR 509.1a](https://yawgatog.com/resources/magic-rules/#R5091a): "The defending player
//! chooses which creatures they control, if any, will block. ... For each of the chosen
//! creatures, the defending player chooses one creature for it to block".
//!
//! The engine takes a declaration one pick at a time: a creature, then what it is aimed at
//! where there is more than one thing, then the next, then an end (architecture §11). The
//! prompt holds the declaration in the making, changed at will until it is confirmed, and
//! its run makes the picks as the engine asks for them ([`Aims`]).

use std::collections::HashSet;

use vellum_engine::card::{Part, Purpose};
use vellum_engine::{
    Choice, Decision, GameTable, Layout, Opt, PlayerSet, Seat, SlotId as _, State,
};

use vellum_messages::Msg;

use super::ahead;
use super::held::{Clicked, Run, Step, Table, Want, alike, labelled, named, options};
use super::{ButtonId, Click, Marked, ObjectId, Pair, PartName, PromptView, ShapeBody};
use crate::prompt::wording::counted;
use crate::protocol::{Candidate, DecisionView, Side};
use crate::script::{Arrow, Mark, Subject};

/// Whose declarations one confirmation covers. The engine can skip a forced end,
/// so a count of outstanding "done" picks cannot identify the next declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Blocks {
    chooser: Seat,
    players: PlayerSet,
}

/// The state of a declaration.
#[derive(Clone, Debug)]
pub struct Declare {
    purpose: Purpose,
    blocks: Option<Blocks>,
    arrow: Arrow,
    /// Whether a line is drawn from each creature declared to what it is aimed at: a
    /// blocker's to its attacker, and an attacker's to a planeswalker. At a table of two the
    /// stage draws no line to a player (Arena, `IEXcjBn3BXk 22:16.53`), as the script draws
    /// none (`script/spans.rs`); in a game of more than two it draws one to each.
    lined: bool,
    /// The creatures that can be declared, each with what it can be aimed at: those the
    /// decision offers, in its order, then the ones that stand for one of those.
    able: Vec<(ObjectId, Vec<Subject>)>,
    /// Stacked attacker slots for which the engine offered `Opt::AttackAll`.
    attack_all_able: HashSet<ObjectId>,
    /// Stacked attacker slots declared via "Attack with all" (`ButtonId::Auto`).
    attack_all: HashSet<ObjectId>,
    /// Blockers the engine still offers after assigning their first block.
    repeatable: Vec<ObjectId>,
    /// Attackers that can take only a limited number of blockers (see CR 509.1b).
    /// The engine checks the declaration on confirmation. Until then the picks live here.
    limits: Vec<(Subject, u16)>,
    /// Attackers that can only attack alone (see CR 508.1c), so that no other creature can be
    /// declared beside one.
    solitary: Vec<ObjectId>,
    /// The creatures declared and aimed, in the order they were.
    pairs: Vec<Pair>,
    /// The creatures declared whose aim the next click gives.
    aiming: Vec<ObjectId>,
    /// The prompt asks the aim alone, of creatures the engine has declared already: what
    /// they can be aimed at. A click on one answers.
    aims: Option<Vec<Subject>>,
    /// The buttons' words, `{picked}` still to fill.
    confirm: Msg,
    decline: Msg,
    auto: Msg,
    cancel: Msg,
}

impl Declare {
    /// The state the declaration `decision`, the open decision on `table`, opens in: nothing
    /// declared, or, where the engine asks an aim, its creatures awaiting one.
    pub fn open<L: Layout>(
        table: &Table<'_, L>,
        purpose: Purpose,
        decision: &DecisionView,
    ) -> Option<Declare> {
        let prompt = &decision.prompt;
        let d = table.d?;
        let (arrow, lined) = match purpose {
            Purpose::Attack => (Arrow::Attack, true),
            Purpose::Block => (Arrow::Block, true),
            _ => return None,
        };
        let mut declare = Declare {
            purpose,
            blocks: None,
            arrow,
            lined,
            able: Vec::new(),
            attack_all_able: HashSet::new(),
            attack_all: HashSet::new(),
            repeatable: Vec::new(),
            limits: Vec::new(),
            solitary: Vec::new(),
            pairs: Vec::new(),
            aiming: Vec::new(),
            aims: None,
            confirm: prompt.words.confirm.clone(),
            decline: prompt.words.decline.clone(),
            auto: prompt.words.auto.clone(),
            cancel: prompt.words.cancel.clone(),
        };
        if purpose == Purpose::Block && table.s.defending_players().count() > 1 {
            declare.other_defenders(table, d);
        }
        if prompt.part == PartName::Aim {
            declare.aiming.clone_from(&prompt.about);
            if !declare.grouped() {
                declare.aims = Some(aims(table, d));
                return Some(declare);
            }
            for &slot in &prompt.about {
                declare.able.push((slot, aims(table, d)));
            }
        } else {
            for (i, candidate) in decision.candidates.iter().enumerate() {
                match candidate.option {
                    Candidate::AttackAll { slot } => {
                        declare.attack_all_able.insert(slot);
                    }
                    Candidate::Attack { slot } | Candidate::Block { slot } => {
                        declare.offer(table, table.s, i, slot);
                    }
                    _ => {}
                }
            }
        }
        let offered: Vec<ObjectId> = declare.able.iter().map(|&(slot, _)| slot).collect();
        for (slot, stands_for) in table.stand_ins(&offered) {
            let aims = declare.aims_of(stands_for).to_vec();
            declare.able.push((slot, aims));
            if declare.repeatable.contains(&stands_for) {
                declare.repeatable.push(slot);
            }
        }
        if purpose == Purpose::Attack {
            declare.solitary = (declare.able.iter().map(|&(slot, _)| slot))
                .filter(|slot| {
                    L::Slot::from_num(slot.0).is_some_and(|slot| {
                        vellum_engine::only_attacks_alone(table.s, table.t, slot)
                    })
                })
                .collect();
        }
        if purpose == Purpose::Block
            && !table
                .t
                .rules_of(vellum_engine::state::RuleKind::BlockedBy)
                .is_empty()
        {
            for &attacker in table.s.battlefield() {
                if table.s.object(attacker).is_attacking() {
                    let (_, max) = vellum_engine::blocker_bounds(table.s, table.t, attacker);
                    if max < u16::MAX {
                        declare.limits.push((
                            Subject::Object {
                                slot: ObjectId(attacker.num()),
                            },
                            max,
                        ));
                    }
                }
            }
        }
        Some(declare)
    }

    fn grouped(&self) -> bool {
        self.blocks.is_some_and(|blocks| blocks.players.count() > 1)
    }

    /// Walk the engine's declarations on a copy, stopping at another chooser or
    /// a separate question (for example, whether to pay for a block). Prefer
    /// passing, following the first legal completion where a block is required.
    /// Only public battlefield choices enter the original viewer's prompt.
    fn other_defenders<L: Layout>(&mut self, table: &Table<'_, L>, first: &Decision<L>) {
        let mut blocks = Blocks {
            chooser: first.decider,
            players: PlayerSet::only(first.player),
        };
        self.blocks = Some(blocks);
        if table
            .t
            .rules_of(vellum_engine::state::RuleKind::ChooseBlocks)
            .is_empty()
        {
            return;
        }
        let mut copy = ahead::forced(table.s);
        let mut current = first.clone();
        loop {
            let choices = options(&current);
            let end = choices.iter().position(|o| *o == Opt::Done).unwrap_or(0);
            let Some(next) = ahead::answer(table, &mut copy, Choice::at(end)) else {
                break;
            };
            if next.prompt.purpose != Purpose::Block || next.decider != first.decider {
                break;
            }
            if next.player != current.player {
                if blocks.players.contains(next.player) {
                    break;
                }
                blocks.players.insert(next.player);
                for (i, option) in options(&next).into_iter().enumerate() {
                    if let Opt::Block(slot) = option {
                        self.offer(table, &copy, i, ObjectId(slot.num()));
                    }
                }
            }
            current = next;
        }
        self.blocks = Some(blocks);
    }

    /// Ask for the creature's legal aims in its controller's declaration.
    fn offer<L: Layout>(&mut self, table: &Table<'_, L>, s: &State<L>, i: usize, slot: ObjectId) {
        let mut copy = ahead::forced(s);
        let choice = Choice::at(i);
        let aim = ahead::answer(table, &mut copy, choice)
            .filter(|next| next.prompt.purpose == self.purpose && next.prompt.part == Part::Aim);
        let targets = aim.map_or_else(Vec::new, |aim| aims(table, &aim));
        if self.purpose == Purpose::Block
            && targets.len() > 1
            && let Some(next) = ahead::answer(table, &mut copy, Choice(0))
            && next.prompt.purpose == Purpose::Block
            && let Some(blocker) = L::Slot::from_num(slot.0)
            && options(&next).contains(&Opt::Block(blocker))
        {
            self.repeatable.push(slot);
        }
        self.able.push((slot, targets));
    }

    /// What the creature in `slot` can be aimed at.
    fn aims_of(&self, slot: ObjectId) -> &[Subject] {
        (self.able.iter())
            .find(|&&(able, _)| able == slot)
            .map_or(&[], |(_, aims)| aims)
    }

    /// A blocker can be aimed at each attacker only once.
    fn available_aims(&self, slot: ObjectId) -> impl Iterator<Item = Subject> + '_ {
        self.aims_of(slot)
            .iter()
            .copied()
            .filter(move |&to| !self.pairs.contains(&Pair { from: slot, to }))
            .filter(move |&to| {
                self.limits.iter().all(|&(attacker, max)| {
                    attacker != to
                        || self.pairs.iter().filter(|p| p.to == to).count() < usize::from(max)
                })
            })
    }

    /// Reconsider the remaining blockers after each choice, including a choice taken back.
    fn eligible(&self, slot: ObjectId) -> bool {
        !self.declared(slot)
            && self.may_join(slot)
            && (self.limits.is_empty() || self.available_aims(slot).next().is_some())
    }

    /// Whether the creature in `slot` can be declared beside those declared so far: not if it or
    /// one of them can only attack alone.
    fn may_join(&self, slot: ObjectId) -> bool {
        self.solitary.is_empty()
            || (self.pairs.iter().map(|pair| pair.from))
                .chain(self.aiming.iter().copied())
                .all(|other| !self.solitary.contains(&slot) && !self.solitary.contains(&other))
    }

    /// What every creature awaiting an aim can be aimed at.
    fn open_aims(&self) -> Vec<Subject> {
        if let Some(aims) = &self.aims {
            return aims.clone();
        }
        let Some((&first, rest)) = self.aiming.split_first() else {
            return Vec::new();
        };
        self.available_aims(first)
            .filter(|aim| {
                rest.iter()
                    .all(|&slot| self.available_aims(slot).any(|to| to == *aim))
            })
            .collect()
    }

    fn declared(&self, slot: ObjectId) -> bool {
        self.aiming.contains(&slot) || self.pairs.iter().any(|pair| pair.from == slot)
    }

    /// Declares the creature in `slot`: aimed at once where it has one thing to aim at, and
    /// awaiting its aim otherwise. Attackers await theirs together, a blocker alone.
    fn declare(&mut self, slot: ObjectId) {
        let first_two = {
            let mut aims = self.available_aims(slot);
            (aims.next(), aims.next())
        };
        match first_two {
            (Some(to), None) => self.pairs.push(Pair { from: slot, to }),
            _ if self.purpose == Purpose::Block => self.aiming = vec![slot],
            _ => self.aiming.push(slot),
        }
    }

    pub fn click<L: Layout>(
        &mut self,
        s: &State<L>,
        t: &GameTable,
        d: Option<&Decision<L>>,
        click: Click,
    ) -> Clicked {
        match click {
            Click::On { on } => self.click_on(on),
            Click::Button {
                button: ButtonId::Confirm,
            } if !self.pairs.is_empty() && self.aiming.is_empty() => self.confirmed(s, t, d),
            Click::Button {
                button: ButtonId::Decline,
            } if self.aims.is_none() => {
                if self.pairs.is_empty() && self.aiming.is_empty() {
                    return self.confirmed(s, t, d);
                }
                // With a declaration in the making, the button takes it back.
                self.pairs.clear();
                self.aiming.clear();
                self.attack_all.clear();
                Clicked::Changed
            }
            Click::Button {
                button: ButtonId::Auto,
            } if !self.auto.is_empty() => {
                // As they lie on the table, those that can only attack alone last: the button
                // declares one of them only where nothing else can attack.
                let mut rest: Vec<ObjectId> = (self.able.iter().map(|&(slot, _)| slot))
                    .filter(|&slot| !self.declared(slot) && self.may_join(slot))
                    .collect();
                rest.sort_unstable_by_key(|slot| (self.solitary.contains(slot), *slot));
                if rest.is_empty() {
                    return Clicked::Same;
                }
                for slot in rest {
                    if !self.may_join(slot) {
                        continue;
                    }
                    if self.attack_all_able.contains(&slot) {
                        self.attack_all.insert(slot);
                    }
                    self.declare(slot);
                }
                Clicked::Changed
            }
            _ => Clicked::Same,
        }
    }

    fn click_on(&mut self, on: Subject) -> Clicked {
        if self.open_aims().contains(&on) {
            // The engine has declared them: the aim is all it asks.
            if self.aims.is_some() {
                let steps = [Step::Among(Part::Aim, vec![on])];
                return Clicked::Answers(Run::new(self.purpose, steps));
            }
            for from in self.aiming.drain(..) {
                self.pairs.push(Pair { from, to: on });
            }
            return Clicked::Changed;
        }
        let Subject::Object { slot } = on else {
            return Clicked::Same;
        };
        if self.aims.is_some() {
            return Clicked::Same;
        }
        if self.declared(slot) {
            if self.repeatable.contains(&slot) {
                if self.aiming.contains(&slot) {
                    self.aiming.retain(|&aiming| aiming != slot);
                    return Clicked::Changed;
                }
                if self.available_aims(slot).next().is_some() {
                    self.declare(slot);
                    return Clicked::Changed;
                }
            }
            self.aiming.retain(|&aiming| aiming != slot);
            self.pairs.retain(|pair| pair.from != slot);
            self.attack_all.remove(&slot);
            return Clicked::Changed;
        }
        if !self.able.iter().any(|&(able, _)| able == slot) || !self.eligible(slot) {
            return Clicked::Same;
        }
        self.declare(slot);
        Clicked::Changed
    }

    fn confirmed<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        d: Option<&Decision<L>>,
    ) -> Clicked {
        let pairs = self.pairs.clone();
        if let Some(blocks) = self.blocks {
            let mut aims = Aims::new(pairs, HashSet::new());
            aims.blocks = Some(blocks);
            if self.grouped() && !d.is_some_and(|d| aims.clone().legal(s, t, d)) {
                return Clicked::Same;
            }
            return Clicked::Answers(Run::new(self.purpose, [Step::Aimed(aims)]));
        }
        let steps = [
            (!pairs.is_empty()).then(|| Step::Aimed(Aims::new(pairs, self.attack_all.clone()))),
            Some(Step::One(Part::Pick, Want::Done)),
        ];
        Clicked::Answers(Run::new(self.purpose, steps.into_iter().flatten()))
    }

    pub fn show(&self, view: &mut PromptView) {
        let marked = |mark: Mark| move |on: Subject| Marked { on, mark };
        let card = |slot: ObjectId| Subject::Object { slot };
        let mut marked_as_declared = HashSet::new();
        let declared = (self.pairs.iter().map(|pair| pair.from))
            .chain(self.aiming.iter().copied())
            .filter(|&slot| marked_as_declared.insert(slot))
            .map(card);
        let able = (self.able.iter().map(|&(slot, _)| slot))
            .filter(|&slot| self.eligible(slot))
            .map(card);
        view.marks = (declared.map(marked(Mark::Selected)))
            .chain(able.map(marked(Mark::Eligible)))
            .chain(self.open_aims().into_iter().map(marked(Mark::Eligible)))
            .collect();
        let count = marked_as_declared.len();
        view.buttons = if self.aims.is_some() {
            Vec::new()
        } else if count == 0 {
            let all = !self.auto.is_empty();
            let auto = all.then(|| labelled(ButtonId::Auto, self.auto.clone(), true, true));
            let none = labelled(ButtonId::Decline, self.decline.clone(), true, !all);
            auto.into_iter().chain([none]).collect()
        } else {
            let confirm = counted(&self.confirm, count, 0);
            let aimed = self.aiming.is_empty();
            vec![
                labelled(ButtonId::Confirm, confirm, aimed, aimed),
                labelled(ButtonId::Decline, self.cancel.clone(), true, false),
            ]
        };
        view.body = ShapeBody::Declare {
            arrow: self.arrow,
            pairs: self.pairs.clone(),
            lined: self.lined,
            aiming: self.aiming.clone(),
        };
    }
}

/// What the creatures the aim `d` on `table` asks about can be aimed at: the candidates in
/// its order, then the attackers that stand for one of those (the engine offers one of
/// identical attackers, architecture §7.2).
fn aims<L: Layout>(table: &Table<'_, L>, d: &Decision<L>) -> Vec<Subject> {
    let mut aims = Vec::new();
    let mut attackers = Vec::new();
    for option in options(d) {
        match option {
            Opt::Defender(None) => aims.push(Subject::Player {
                player: Side::OPPONENT,
            }),
            // One defending player among several, as the one declaring the attack sees them
            // (see CR 802.3).
            Opt::AttackPlayer(player) => aims.push(Subject::Player {
                player: crate::protocol::side_in(table.s, d.decider, player),
            }),
            Opt::Defender(Some(slot)) => aims.push(Subject::Object {
                slot: ObjectId(slot.num()),
            }),
            Opt::Object(slot) => attackers.push(ObjectId(slot.num())),
            _ => {}
        }
    }
    let twins = table.stand_ins(&attackers);
    (aims.into_iter())
        .chain(attackers.iter().map(|&slot| Subject::Object { slot }))
        .chain((twins.iter()).map(|&(slot, _)| Subject::Object { slot }))
        .collect()
}

/// The picks of a declaration, still to be made: each creature as the engine offers it, then
/// what it is aimed at where the engine asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aims {
    blocks: Option<Blocks>,
    /// The declarations still to make.
    left: Vec<Pair>,
    /// Stacked attacker slots declared via "Attack with all" (`Opt::AttackAll`).
    attack_all: HashSet<ObjectId>,
    /// The one whose creature was just picked: the engine asks its aim next, unless it has
    /// one answer.
    aiming: Option<Pair>,
    /// For each attacker a blocker was aimed at, the one the engine took for it. Of identical
    /// attackers it offers one, and once blocked that one is told apart from its twins
    /// ([CR 509.1h](https://yawgatog.com/resources/magic-rules/#R5091h): "An attacking
    /// creature with one or more creatures declared as blockers for it becomes a blocked
    /// creature"), so the blockers aimed at one attacker after the first follow the first.
    taken: Vec<(ObjectId, ObjectId)>,
}

impl Aims {
    fn new(pairs: Vec<Pair>, attack_all: HashSet<ObjectId>) -> Aims {
        Aims {
            blocks: None,
            left: pairs,
            attack_all,
            aiming: None,
            taken: Vec::new(),
        }
    }

    /// Whether every declaration is made.
    pub fn is_spent(&self) -> bool {
        self.blocks.is_none_or(|blocks| blocks.players.is_empty())
            && self.left.is_empty()
            && self.aiming.is_none()
    }

    /// Notes that the engine took the attacker in `took` for the one in `aimed`, and so will
    /// take the other for the first where the two differ.
    fn take(&mut self, aimed: ObjectId, took: ObjectId) {
        self.taken
            .retain(|&(from, _)| from != aimed && from != took);
        self.taken.push((aimed, took));
        if aimed != took {
            self.taken.push((took, aimed));
        }
    }

    /// Try the whole declaration before answering the first question. In particular
    /// a legal individual aim need not leave a legal group of blockers (menace).
    fn legal<L: Layout>(mut self, s: &State<L>, t: &GameTable, first: &Decision<L>) -> bool {
        let mut copy = ahead::forced(s);
        let mut d = first.clone();
        loop {
            let Some(i) = self.answer(&copy, &d, &options(&d)) else {
                return false;
            };
            if self.is_spent() {
                return true;
            }
            let Some(next) = ahead::advance(t, &mut copy, Choice::at(i)) else {
                return false;
            };
            if next.prompt.purpose != Purpose::Block {
                return false;
            }
            d = next;
        }
    }

    /// The pick this makes at `d`, whose candidates are `options`, in the game `s`: at a pick
    /// of a creature, the first the engine offers that is declared, or else stands in the
    /// place of one that is; at an aim, what that creature was aimed at.
    pub fn answer<L: Layout>(
        &mut self,
        s: &State<L>,
        d: &Decision<L>,
        options: &[Opt<L>],
    ) -> Option<usize> {
        let card = |slot: ObjectId| Subject::Object { slot };
        if let Some(blocks) = self.blocks
            && (blocks.chooser != d.decider || !blocks.players.contains(d.player))
        {
            return None;
        }
        match d.prompt.part {
            Part::Pick => {
                // An aim the engine did not ask had one answer: the attacker its blocker is
                // just blocked.
                if let Some(pair) = self.aiming.take()
                    && let Subject::Object { slot: aimed } = pair.to
                    && let Some(blocker) = L::Slot::from_num(pair.from.0)
                    && let Some(took) = s.object(blocker).blocked_attackers().iter().last()
                {
                    self.take(aimed, ObjectId(took.num()));
                }
                let itself = |pair: &Pair| {
                    if self.attack_all.contains(&pair.from)
                        && let Some(i) = options
                            .iter()
                            .position(|o| matches!(*o, Opt::AttackAll(s) if s.num() == pair.from.0))
                    {
                        return Some(i);
                    }
                    named(s, d, options, card(pair.from))
                };
                let stands = |pair: &Pair| alike(s, options, card(pair.from));
                let first = |found: &dyn Fn(&Pair) -> Option<usize>| {
                    (self.left.iter().enumerate())
                        .filter_map(|(at, pair)| Some((found(pair)?, at)))
                        .min()
                };
                let Some((found, at)) = first(&itself).or_else(|| first(&stands)) else {
                    let blocks = self.blocks.as_mut()?;
                    let end = options.iter().position(|o| *o == Opt::Done)?;
                    blocks.players.remove(d.player);
                    return Some(end);
                };
                self.aiming = Some(self.left.remove(at));
                Some(found)
            }
            Part::Aim => {
                // A mandatory blocker may have been chosen without asking.
                let pair = if let Some(pair) = self.aiming.take() {
                    pair
                } else {
                    self.blocks?;
                    let at = self.left.iter().position(|pair| {
                        L::Slot::from_num(pair.from.0).is_some_and(|slot| d.about.contains(slot))
                    })?;
                    self.left.remove(at)
                };
                let Subject::Object { slot: aimed } = pair.to else {
                    return named(s, d, options, pair.to);
                };
                let taken = (self.taken.iter()).find(|&&(from, _)| from == aimed);
                if let Some(&(_, took)) = taken {
                    return named(s, d, options, card(took));
                }
                let found = named(s, d, options, pair.to).or_else(|| alike(s, options, pair.to))?;
                if let Opt::Object(took) = options[found] {
                    self.take(aimed, ObjectId(took.num()));
                }
                Some(found)
            }
            _ => None,
        }
    }
}
