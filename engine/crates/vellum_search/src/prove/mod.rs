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
//! Its work is counted in engine steps and added to the caller's `Scratch::counts`, as a combo's
//! trial run is (`crate::combo`), so the same seed gives the same answer on any machine.

mod search;
pub(crate) mod threat;

use vellum_engine::card::ComboDef;
use vellum_engine::definition::Definition;
use vellum_engine::{Choice, Decision, GameTable, Layout, Opt, Scratch, Seat, State};

use search::Attempt;

/// The life at or below which an opponent is in reach of a win by damage, such as an attack
/// with a creature that pumps the team or a storm of life loss: in a table with no other way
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
pub enum Planned<L: Layout> {
    Option(Opt<L>),
    Object(L::Slot),
    /// A number, a yes or no, or anything else with neither an option nor an object.
    Index(Choice),
}

impl<L: Layout> Planned<L> {
    /// The answer `c` to `d`, kept by what it does.
    fn of(d: &Decision<L>, c: Choice) -> Self {
        if let Some(slot) = d.candidates.object(c) {
            return Planned::Object(slot);
        }
        match d.candidates.option(c) {
            Some(Opt::Number(_) | Opt::Yes | Opt::No) | None => Planned::Index(c),
            Some(option) => Planned::Option(option),
        }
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
}

/// Proves wins for one player of one game.
pub struct Prover<'t, L: Layout> {
    t: &'t GameTable,
    me: Seat,
    settings: ProveSettings,
    /// The table's combos, whose loops a line may run as one move ([`crate::combo::run`]).
    combos: Vec<&'static ComboDef>,
    /// The engine's scratch for the copies the prover plays, kept between attempts so that
    /// no attempt allocates one. Its counts are moved to the caller's after each attempt.
    own: Scratch<L>,
}

impl<'t, L: Layout> Prover<'t, L> {
    pub fn new(t: &'t GameTable, me: Seat, settings: ProveSettings) -> Self {
        let mut own = Scratch::new();
        // The prover's own chance, so the game's record of what chance produced is left alone.
        own.events
            .set_chance(Some(vellum_engine::chance::Chance::default()));
        Self {
            t,
            me,
            settings,
            combos: t.combos().collect(),
            own,
        }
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

    /// Up to `n` proofs that differ in their first answer or their pile.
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
        if n == 0 || d.decider != self.me {
            return Vec::new();
        }
        let proofs = Attempt::new(self.t, self.me, self.settings, &self.combos, &mut self.own)
            .run(world, d, n);
        x.counts.add(&std::mem::take(&mut self.own.counts));
        proofs
    }
}

/// The candidate of `d` that `planned` names, if any: the same option, the same object
/// slot, or the same index for [`Planned::Index`].
pub fn find<L: Layout>(d: &Decision<L>, planned: &Planned<L>) -> Option<Choice> {
    let choices = (0..d.len()).map(|i| Choice(u16::try_from(i).unwrap_or(u16::MAX)));
    match *planned {
        Planned::Option(option) => choices
            .into_iter()
            .find(|&c| d.candidates.option(c) == Some(option)),
        Planned::Object(slot) => choices.into_iter().find(|&c| {
            d.candidates.object(c) == Some(slot)
                || d.candidates.option(c) == Some(Opt::Object(slot))
        }),
        Planned::Index(c) => d.accepts(c).then_some(c),
    }
}

/// How much `card` matters to the table's ways to win, higher first: the prover tries the
/// candidates that name more relevant cards first and fills a pile's unchosen places with the
/// most relevant ([`GameTable::relevance`]).
fn relevance<L: Layout>(t: &GameTable, card: Definition<L>) -> u8 {
    t.relevance(card.record(t).0)
}
