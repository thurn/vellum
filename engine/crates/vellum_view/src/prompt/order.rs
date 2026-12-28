//! The order shape: things put in an order, which the player changes by moving one at a time.
//!
//! It orders the copies of one spell that each have a target of their own, each named by its target
//! ([`Purpose::CopyTargetOrder`]), and a player's waiting triggered abilities
//! ([CR 603.3b](https://yawgatog.com/resources/magic-rules/#R6033b): "each player, in APNAP
//! order, puts each triggered ability they control with a trigger condition that isn't
//! another ability triggering on the stack in any order they choose"). The prompt lists them as they will resolve, first
//! to last, and opens in the order the session itself would put them in
//! ([`trigger_to_stack`]). The engine takes them as they go on the stack, so the picks run
//! from the last to resolve up
//! ([CR 405.2](https://yawgatog.com/resources/magic-rules/#R4052): "Each time an object is put
//! on the stack, it's put on top of all objects already there"), and the first to resolve
//! goes on unasked as the one left.

use vellum_engine::card::{Part, Purpose};
use vellum_engine::layout::Queue as _;
use vellum_engine::sorting;
use vellum_engine::{
    Candidates, Choice, Decision, GameTable, Layout, Opt, SlotId as _, State, interchangeable,
};
use vellum_messages::Msg;

use super::held::{Clicked, Run, Step, Table, Want};
use super::{ButtonId, ButtonKind, Click, PromptButton, PromptView, ShapeBody};
use crate::protocol::ObjectId;
use crate::protocol::{Candidate, DecisionView};
use crate::script::Subject;

/// The state of a prompt of the order shape.
#[derive(Clone, Debug)]
pub struct Order {
    /// The waiting triggers or copies as they will resolve, the first first: each by the index of
    /// its candidate in the open decision.
    items: Vec<u16>,
    named: Named,
    confirm: Msg,
}

/// What names each candidate in the decisions after the first, as the indexes shift.
#[derive(Clone, Debug)]
enum Named {
    /// A waiting trigger: the slot of its source and which of the source's abilities it is.
    Triggers(Vec<(Option<ObjectId>, u8)>),
    /// A copy of a spell: the permanent or player it targets, and the index of the first candidate
    /// that is interchangeable with it.
    Targets(Vec<(Subject, usize)>),
}

impl Order {
    /// The state the order prompt of `decision`, the open decision on `table`, opens in.
    pub fn open<L: Layout>(table: &Table<'_, L>, decision: &DecisionView) -> Option<Order> {
        if decision.prompt.is(Purpose::CopyTargetOrder) {
            let targets = copy_targets(decision)?;
            // Any players first, and then the permanents in the order they entered the
            // battlefield, until the player moves one.
            let place = |target: Subject| {
                (table.shown.battlefield().iter()).position(
                    |&other| matches!(target, Subject::Object { slot } if ObjectId::of(other) == slot),
                )
            };
            let mut items: Vec<u16> = (0..targets.len())
                .map(|i| u16::try_from(i).expect("a choice names its candidate"))
                .collect();
            sorting::by_key(&mut items, |&i| place(targets[usize::from(i)]));
            let slot = |i: usize| match targets[i] {
                Subject::Object { slot } => L::Slot::from_num(slot.0),
                _ => None,
            };
            let alike = |i: usize| {
                (0..i)
                    .find(|&j| {
                        (slot(i).zip(slot(j)))
                            .is_some_and(|(a, b)| interchangeable(table.shown, a, b))
                    })
                    .unwrap_or(i)
            };
            let named = (targets.iter().enumerate())
                .map(|(i, &target)| (target, alike(i)))
                .collect();
            return Some(Order {
                items,
                named: Named::Targets(named),
                confirm: decision.prompt.words.confirm.clone(),
            });
        }
        let named = (decision.candidates.iter())
            .map(|c| match c.option {
                Candidate::Trigger {
                    source, ability, ..
                } => Some((source, ability)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Order {
            items: resolving_order(table.s, table.t, table.d?),
            named: Named::Triggers(named),
            confirm: decision.prompt.words.confirm.clone(),
        })
    }

    pub fn click(&mut self, click: Click) -> Clicked {
        match click {
            Click::Drop {
                on: Subject::Ability { id },
                pile: 0,
                at,
            } => {
                let Some(from) = (self.items.iter()).position(|&item| u32::from(item) == id) else {
                    return Clicked::Same;
                };
                let at = usize::from(at);
                if at > self.items.len() {
                    return Clicked::Same;
                }
                // Before what is at `at` now: once the item is taken out, what lay after it
                // lies one sooner.
                let to = if at > from { at - 1 } else { at };
                if to == from {
                    return Clicked::Same;
                }
                let item = self.items.remove(from);
                self.items.insert(to, item);
                Clicked::Changed
            }
            Click::Button {
                button: ButtonId::Confirm,
            } => Clicked::Answers(self.run()),
            _ => Clicked::Same,
        }
    }

    /// The picks that put the triggers or copies on the stack in this order: the last to resolve,
    /// a candidate of the open decision, then each before it by its name, up to the second. The
    /// run waits through the targets each trigger asks for as it goes on the stack. The targets
    /// of a copy are fixed, and once all the permanents left are alike the engine asks no more, so
    /// the run ends there: a pick left over would answer the next question of this kind.
    fn run(&self) -> Run {
        let named = match &self.named {
            Named::Targets(targets) => {
                let target = |&item: &u16| targets[usize::from(item)];
                let first = self.items.first().map(target).map(|(_, alike)| alike);
                let unasked = (self.items.iter())
                    .take_while(|&item| Some(target(item).1) == first)
                    .count();
                let later = (self.items.iter().skip(unasked).rev())
                    .map(|item| target(item).0)
                    .collect();
                return Run::new(Purpose::CopyTargetOrder, [Step::InTurn(Part::Pick, later)]);
            }
            Named::Triggers(named) => named,
        };
        let mut later = self.items.iter().skip(1).rev();
        let first = later.next().map(|&item| Step::Index(item));
        let rest = later.map(|&item| {
            let (source, ability) = named[usize::from(item)];
            Step::One(Part::Pick, Want::Trigger { source, ability })
        });
        Run::new(Purpose::TriggerOrder, first.into_iter().chain(rest)).waiting()
    }

    /// Writes the state into `view`. Nothing is marked: a waiting trigger is not on the
    /// table yet.
    pub fn show(&self, view: &mut PromptView) {
        view.marks = Vec::new();
        view.buttons = vec![PromptButton {
            id: ButtonId::Confirm,
            label: self.confirm.clone(),
            caption: Msg::default(),
            enabled: true,
            primary: true,
            kind: ButtonKind::Other,
        }];
        let item = |&item: &u16| Subject::Ability { id: item.into() };
        view.body = ShapeBody::Order {
            items: self.items.iter().map(item).collect(),
        };
    }
}

/// What each candidate of `decision` has the next copy target: a permanent or a player.
fn copy_targets(decision: &DecisionView) -> Option<Vec<Subject>> {
    (decision.candidates.iter())
        .map(|c| match c.option {
            Candidate::Object { slot } => Some(Subject::Object { slot }),
            Candidate::Player { player } => Some(Subject::Player { player }),
            _ => None,
        })
        .collect()
}

/// Where a waiting trigger comes in the order the session resolves a player's simultaneous
/// triggers in, by what the engine knows of its ability:
///
/// 1. first, the triggers with neither targets nor a question as they resolve: plain effects
///    (cards, tokens, counters, life, a sacrifice), whose results the others may act on;
/// 2. then the ones with targets, which were chosen as they went on the stack (CR 603.3d);
/// 3. last, the ones that ask their controller something as they resolve, so the answer is
///    made seeing everything the others did;
///
/// and, within each group, in the order they triggered.
fn resolves<L: Layout>(s: &State<L>, t: &GameTable, opt: Opt<L>) -> (u8, L::Index) {
    let Opt::Trigger(i) = opt else {
        unreachable!("a trigger-order decision offers only triggers");
    };
    let tr = &s.triggers()[Into::<usize>::into(i)];
    let ability = tr.of.ability.of_face(t.def(tr.of.card).face(tr.of.face));
    let group = if ability.asks() {
        2
    } else {
        u8::from(!ability.targets().is_empty())
    };
    (group, i)
}

/// The triggers `d` offers, a trigger-order decision in the game `s`.
fn triggers<L: Layout>(d: &Decision<L>) -> &[Opt<L>] {
    let Candidates::Options(triggers) = &d.candidates else {
        unreachable!("a trigger-order decision offers options");
    };
    triggers.as_slice()
}

/// The candidates of `d`, by index, in the order the session would have their triggers
/// resolve ([`resolves`]), the first first.
fn resolving_order<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> Vec<u16> {
    let triggers = triggers(d);
    let mut order: Vec<u16> = (0..triggers.len())
        .map(|i| u16::try_from(i).expect("a choice names its candidate"))
        .collect();
    sorting::by_key(&mut order, |&i| resolves(s, t, triggers[usize::from(i)]));
    order
}

/// Which of the human's waiting triggers to put on the stack next, under the smart stops. Each
/// pick goes on the stack above the ones before, so the first picked resolves last
/// ([CR 603.3b](https://yawgatog.com/resources/magic-rules/#R6033b): "each player, in APNAP
/// order, puts each triggered ability they control with a trigger condition that isn't
/// another ability triggering on the stack in any order they choose"): the one the session's order ([`resolves`])
/// has resolve last of those waiting.
pub fn trigger_to_stack<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> Choice {
    let (last, _) = (triggers(d).iter().enumerate())
        .max_by_key(|&(_, &opt)| resolves(s, t, opt))
        .expect("a decision has a candidate");
    Choice::at(last)
}
