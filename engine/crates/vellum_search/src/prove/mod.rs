//! The win prover: a search that proves a win for one player while every other player passes,
//! such as a Doomsday pile cracked this turn or next. It plays the real engine on copies of a
//! world its player could be in, branching on that player's own decisions and answering every
//! other player's with a pass ([`search`] says how).
//!
//! The prover never uses hidden information its player lacks. Its caller hands it a world dealt
//! from the player's observation, and a line on which the player learns part of their own
//! library's order (a draw or a look at unknown cards) is cut there, unproven. Learning the whole
//! library, as a search of it does, is allowed: the decklist already says what is there.
//!
//! Its work is counted in engine steps and added to the caller's `Scratch::counts`, as a shortcut's
//! trial run is (`crate::shortcut`), so the same seed gives the same answer on any machine.

mod search;
pub(crate) mod threat;

use vellum_engine::card::ShortcutDef;
use vellum_engine::state::StackEntry;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Layout, Opt, Scratch, Seat, State, StepPosition,
};

use search::Attempt;
pub(crate) use search::passive;

/// The life at or below which an opponent is in reach of a win by damage, such as an attack
/// with a creature that pumps the team or a storm of life loss: for a player with no other way
/// to win ([`GameTable::has_win_goal`]), the agent looks for a proof only then.
pub const LETHAL_WATCH: i64 = 10;

/// How far a proof may look and how much it may spend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProveSettings {
    /// Turns the line may run past the current one: 0 is this turn only, 2 is through the
    /// prover's player's next turn in a two-player game.
    pub turns: u16,
    /// Engine steps the whole attempt may spend.
    pub steps: u64,
    /// Most own decisions in a line.
    pub max_depth: u16,
}

/// One of the prover's own answers along a proven line, kept by what it does so the agent
/// can find it again among a later decision's candidates.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer<L: Layout> {
    Option(Opt<L>),
    Object(L::Slot),
    /// A number, a yes or no, or anything else with neither an option nor an object.
    Index(Choice),
}

impl<L: Layout> Answer<L> {
    /// The answer `c` to `d`, kept by what it does.
    fn of(d: &Decision<L>, c: Choice) -> Self {
        if let Some(slot) = d.candidates.object(c) {
            return Answer::Object(slot);
        }
        match d.candidates.option(c) {
            Some(Opt::Number(_) | Opt::Yes | Opt::No) | None => Answer::Index(c),
            Some(option) => Answer::Option(option),
        }
    }

    /// The slot the answer names, if any.
    pub fn slot(&self) -> Option<L::Slot> {
        match *self {
            Answer::Object(slot) => Some(slot),
            Answer::Option(option) => crate::long::names_slot(option),
            Answer::Index(_) => None,
        }
    }
}

/// One step of a proven line: the prover's answer and what the decision it answered looked
/// like. The agent gives the answer only at a decision that looks the same, since the line
/// assumed every other player passed: a pass planned with the agent's own spell on the stack
/// is no answer to an opponent's counterspell on top of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Planned<L: Layout> {
    pub answer: Answer<L>,
    /// The card in the slot the answer names, where it names one, when it was given: its
    /// definition's index ([`vellum_engine::definition::Definition::key`]). A shuffle deals a
    /// library's cards anew among its slots, so a library slot can hold another card at this
    /// point of the line than when the line began, and another again in the real game.
    pub card: Option<usize>,
    /// The kind of the decision answered.
    pub kind: DecisionKind,
    /// When the proof expected this decision. An attack can give the player
    /// priority before a draw the next answer depends on.
    pub(crate) when: (u16, vellum_engine::TurnStep),
    /// How many spells and abilities on the stack other players controlled then.
    pub opposed: usize,
    /// When this decision occurred, so a replay can recognize a priority
    /// window that closed without the player having a choice.
    pub step: StepPosition,
    /// The number of stack entries at that decision.
    pub depth: usize,
}

impl<L: Layout> Planned<L> {
    /// The answer `c` to `d`, a decision of `me` in `s`.
    pub(crate) fn of(s: &State<L>, d: &Decision<L>, c: Choice) -> Self {
        let answer = Answer::of(d, c);
        Self {
            card: answer.slot().map(|slot| s.definition(slot).key().index()),
            answer,
            kind: d.kind,
            when: (s.turn().number(), s.turn().step()),
            opposed: opposed(s.stack(), d.decider),
            step: s.step_position(),
            depth: s.stack().len(),
        }
    }

    /// Whether `d`, a decision of its player's with `stack`, looks like the decision this step
    /// answered: the same kind, with as many spells and abilities of other players on the
    /// stack.
    pub fn fits(&self, stack: &[StackEntry<L>], d: &Decision<L>) -> bool {
        self.kind == d.kind && self.opposed == opposed(stack, d.decider)
    }
}

/// How many entries of `stack` players other than `me` control.
fn opposed<L: Layout>(stack: &[StackEntry<L>], me: Seat) -> usize {
    stack.iter().filter(|e| e.controller() != me).count()
}

/// How much life a line can spare for an attack after later payments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Win {
    turn: u16,
    life: Option<i32>,
}

impl Win {
    /// Life breaks ties only for plans that win on the same turn.
    pub(crate) fn safer_than(self, other: Self) -> bool {
        self.turn == other.turn && self.life > other.life
    }
}

/// A proven win: the line of the prover's own answers that reaches it.
#[derive(Clone, Debug, PartialEq)]
pub struct Proof<L: Layout> {
    /// The prover's own decisions in order, from the decision it was asked.
    pub line: Vec<Planned<L>>,
    /// The cards committed to the top of a library, top first, when the line built a pile
    /// (empty otherwise). Two proofs with different piles are different plans.
    pub pile: Vec<L::Slot>,
    pub(crate) win: Win,
}

/// Proves wins for one player of one game.
pub struct Prover<'t, L: Layout> {
    t: &'t GameTable,
    me: Seat,
    settings: ProveSettings,
    /// The table's shortcuts, whose loops a line may run as one move ([`crate::shortcut::run`]).
    shortcuts: Vec<&'static ShortcutDef>,
    /// The rollout policy that blocks for the opponents in the attack after a shortcut that wins
    /// by attacking ([`vellum_engine::card::Finish::AttackWithAll`]): built only for a table
    /// that has one, so no other game pays for it.
    finisher: Option<crate::RolloutPolicy>,
    /// The engine's scratch for the copies the prover plays, kept between attempts so that
    /// no attempt allocates one. Its counts are moved to the caller's after each attempt.
    own: Scratch<L>,
    /// Whether the last attempt was cut short ([`Prover::exhausted`]).
    aborted: bool,
}

impl<'t, L: Layout> Prover<'t, L> {
    pub fn new(t: &'t GameTable, me: Seat, settings: ProveSettings) -> Self {
        let mut own = Scratch::new();
        // The prover's own chance, so the game's record of what chance produced is left alone.
        own.events
            .set_chance(Some(vellum_engine::chance::Chance::default()));
        let shortcuts: Vec<&'static ShortcutDef> = t.shortcuts().collect();
        let finisher = (shortcuts.iter())
            .any(|shortcut| crate::shortcut::finishes(shortcut))
            .then(|| crate::RolloutPolicy::new(t));
        Self {
            t,
            me,
            settings,
            shortcuts,
            finisher,
            own,
            aborted: false,
        }
    }

    /// Whether the last attempt searched every line within its settings, so that finding no
    /// proof shows there is none within them. A budget of steps spent, or a world that ran
    /// out of its layout's capacity, leaves lines unsearched.
    pub fn exhausted(&self) -> bool {
        !self.aborted
    }

    /// The first proven win from `d`, a decision of `me` in `world`, within the settings.
    pub fn prove(
        &mut self,
        world: &State<L>,
        d: &Decision<L>,
        x: &mut Scratch<L>,
    ) -> Option<Proof<L>> {
        self.attempt(world, d, 1, x).pop()
    }

    /// Up to `n` proofs. Another line with the same first answer and pile
    /// must leave more life for an attack and win on the same turn.
    pub fn prove_several(
        &mut self,
        world: &State<L>,
        d: &Decision<L>,
        n: usize,
        x: &mut Scratch<L>,
    ) -> Vec<Proof<L>> {
        self.attempt(world, d, n, x)
    }

    /// Up to `n` proofs from `d`, all paid from one budget of steps, whose work is added to
    /// `x`'s counts.
    fn attempt(
        &mut self,
        world: &State<L>,
        d: &Decision<L>,
        n: usize,
        x: &mut Scratch<L>,
    ) -> Vec<Proof<L>> {
        self.aborted = false;
        if n == 0 || d.decider != self.me {
            return Vec::new();
        }
        let (proofs, aborted) = Attempt::new(
            self.t,
            self.me,
            self.settings,
            &self.shortcuts,
            self.finisher.as_ref(),
            &mut self.own,
        )
        .run(world, d, n);
        self.aborted = aborted;
        x.counts.add(&std::mem::take(&mut self.own.counts));
        proofs
    }
}

/// The candidate of `d` that `answer` names, if any: the same option, the same object slot,
/// or the same index for [`Answer::Index`].
pub fn find<L: Layout>(d: &Decision<L>, answer: &Answer<L>) -> Option<Choice> {
    let choices = (0..d.len()).map(Choice::at);
    match *answer {
        Answer::Option(option) => choices
            .into_iter()
            .find(|&c| d.candidates.option(c) == Some(option)),
        Answer::Object(slot) => choices.into_iter().find(|&c| {
            d.candidates.object(c) == Some(slot)
                || d.candidates.option(c) == Some(Opt::Object(slot))
        }),
        Answer::Index(c) => d.accepts(c).then_some(c),
    }
}
