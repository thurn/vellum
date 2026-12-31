//! Game sessions (architecture §19.2, decisions D12 to D14): a human against an agent, one
//! game at a time on its own thread ([`Sessions`]), the [`PlayerView`] protocol the UI draws
//! from, the app's IPC names ([`ipc`]) and the replay files that reproduce a game.
//!
//! The UI never sees a `State`: each view is built from the human's `Observation`, so it
//! holds only what they know.

pub mod ai;
pub mod bugs;
pub mod console;
pub mod corpus;
pub mod fair;
pub mod fault;
pub mod format;
mod game;
pub mod ipc;
pub mod journal;
mod ledger;
pub mod match_play;
pub mod migrate;
pub mod printings;
pub mod replay;
mod session;
mod sessions;
mod supplement;
mod writer;

use vellum_save::json;
pub use vellum_save::{checkpoint, perturb, save};
pub use vellum_view::{auto_pay, card_records, preview, prompt, protocol, script};

pub use game::{
    Answer, Game, OpenDecision, Rewind, RewindTo, UNDO_POINTS, with_stops, with_stops_for,
};
pub use match_play::MatchState;
pub use prompt::trigger_to_stack;
pub use protocol::{CandidateIndex, DecisionId, PlayerView, SessionId, Status, StopsSetting};
pub use replay::ReplayFile;
pub use session::{Progress, THREAD as SESSION_THREAD};
pub use sessions::{
    AbandonOutcome, InspectSnapshot, InspectState, OpenDecisionSummary, PauseError, PauseGuard,
    Resumed, Rewound, RoomMode, SaveGeneration, SaveInfo, SessionStatus, Sessions, SnapshotPhase,
    ThreadState, check_resume, inspect_replay_file, list_saves, newest_save, start_game,
    start_match,
};
pub use supplement::{check_supplement, listed_supplement};
pub use vellum_engine::{Format, Seat};
use vellum_engine::{GameTable, Small, State};
pub use writer::{GENERATIONS, is_backup_generation};

pub use perturb::Deal;
use vellum_messages::{MessageId, Msg};
pub use vellum_protocol::{
    AgentView, GameUpdate, SeatSupplement, SessionError, SessionIds, StartRequest, WIRE_HASH,
    wire_hash,
};
use vellum_search::GameAgent;

/// How to start a game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartGame {
    /// The game's seed; each agent's is derived from it.
    pub seed: u64,
    /// The rules the game starts with. In a shared-deck game, `decks[0]`
    /// is the shared list, and `decks[1]` and both sideboards are empty.
    pub format: Format,
    /// Each seat's decklist, seat `i` playing `decks[i]`: (count, card name). The game seats
    /// one player for each.
    pub decks: Vec<Vec<(u8, String)>>,
    /// The human seats, distinct, the local player's first: its views go to the sessions' own
    /// callback ([`Sessions::new`]), and those of the others to [`Sessions::set_seat_views`].
    /// Empty in a game every seat of which an agent plays (a recording's).
    pub humans: Vec<Seat>,
    /// The agent that plays each seat but the humans', by its name
    /// ([`vellum_search::AGENTS`]), in seat order.
    pub agents: Vec<(Seat, String)>,
    pub stops: StopsSetting,
    /// Each seat's sideboard, its cards outside the game (in a Commander game, its one or
    /// two commanders, which start in the command zone, and then its companion if it has one):
    /// (count, card name), seat `i` having `sideboards[i]`, and a seat past its end none. A wish such as Burning Wish picks from
    /// it, and a companion such as Lurrus of the Dream-Den is revealed from it before the game.
    pub sideboards: Vec<Vec<(u8, String)>>,
    /// The Attraction deck and sticker sheets each seat brings beside its deck, seat `i` bringing
    /// `supplements[i]`, and a seat past its end nothing.
    pub supplements: Vec<SeatSupplement>,
    /// Whether the game is played for ante ([`vellum_engine::GameTable::play_for_ante`]).
    pub ante: bool,
}

impl StartGame {
    /// Allocate the seat lists after checking the format's seat range. A shared library
    /// occupies the first list and leaves the other seats' lists empty.
    fn table(format: Format, seed: u64, seats: usize, humans: Vec<Seat>, agent: &str) -> Self {
        let count = u8::try_from(seats).expect("the format seats at most six");
        Self {
            seed,
            format,
            decks: vec![Vec::new(); seats],
            agents: Self::others(count, &humans, agent),
            humans,
            stops: StopsSetting::SMART,
            sideboards: vec![Vec::new(); seats],
            ante: false,
            supplements: Vec::new(),
        }
    }

    /// The agent named `agent` in every seat of a game of `seats` but those of `humans`, in
    /// seat order: [`StartGame::agents`] for a game of humans against the AI.
    pub fn others(seats: u8, humans: &[Seat], agent: impl AsRef<str>) -> Vec<(Seat, String)> {
        Seat::ALL[..usize::from(seats)]
            .iter()
            .filter(|seat| !humans.contains(seat))
            .map(|&seat| (seat, agent.as_ref().to_owned()))
            .collect()
    }

    /// The local player's seat, whose views the sessions' own callback receives: the first of
    /// [`StartGame::humans`], if any.
    pub fn human(&self) -> Option<Seat> {
        self.humans.first().copied()
    }

    /// How many seats the game has: one for each deck.
    pub fn seats(&self) -> u8 {
        u8::try_from(self.decks.len()).expect("a seat count fits in u8")
    }
}

/// A game set up by hand rather than dealt from a seed (UI fixtures): its table, the state
/// before its next decision, and the agents that play it.
pub struct Prepared<L: Deal = Small> {
    pub table: GameTable,
    /// The state in the layout the game needs: [`Large`] for a Commander table.
    pub state: State<L>,
    pub human: Seat,
    pub stops: StopsSetting,
    /// The agent that plays each seat but the human's.
    pub agents: Vec<(Seat, Box<dyn GameAgent + Send>)>,
    /// The agent answering the human's decisions in their place.
    pub stand_in: Box<dyn GameAgent + Send>,
    /// Once this says so, the stand-in stops and the human answers their own decisions from
    /// there on (a spec's moment, played live from where its script ends). None keeps the
    /// stand-in to the end.
    pub hand_over: Option<HandOver>,
    /// Both seats follow scripts (a spec's moment, a fixture's board), so neither has the
    /// activations that would do nothing hidden
    /// ([`Profile::hides_pointless`](vellum_engine::Profile)), attackers declared in one pick
    /// (`Profile::group_picks`) nor priority skipped between identical triggers
    /// (`Profile::passes_identical_triggers`): either seat's script may take a decision the
    /// human could, and a moment plays the same seen from either chair.
    pub scripted: bool,
    /// The results the game's next die rolls come up with, in order, whoever rolls and
    /// whatever the die (a scenario's `rolls`); empty leaves them to chance.
    pub rolls: Vec<u8>,
}

impl Prepared<Small> {
    /// `agent` in the seat of a game of two that is not `human`'s: [`Prepared::agents`] for a
    /// prepared game of two.
    pub fn across(
        human: Seat,
        agent: Box<dyn GameAgent + Send>,
    ) -> Vec<(Seat, Box<dyn GameAgent + Send>)> {
        let seat = ([Seat::P0, Seat::P1].into_iter())
            .find(|&seat| seat != human)
            .expect("a game of two has a seat besides the human's");
        vec![(seat, agent)]
    }
}

/// Whether a stand-in should hand the human's decisions back to them ([`Prepared::hand_over`]).
pub type HandOver = Box<dyn Fn() -> bool + Send>;

/// Both seats' views of a prepared review game, in the prepared human's seat order.
pub type ReviewViews = Box<dyn Fn(SessionId, [PlayerView; 2]) + Send>;

/// The view of each update as the seat across the table from the human sees it, sent just
/// before the human's view of the same update ([`Sessions::with_across`]).
pub type AcrossViews = Box<dyn Fn(PlayerView) + Send>;

/// The view of each update as a human seat after the first sees it, with the seat
/// ([`Sessions::set_seat_views`]).
pub type SeatViews = Box<dyn Fn(Seat, PlayerView) + Send>;

/// Every agent, in the order a human is offered them.
pub fn agents() -> Vec<AgentView> {
    vellum_search::AGENTS.iter().map(agent_view).collect()
}

/// `agent` as a human is offered it. Its title and description are the messages
/// `agent-<name>-title` and `agent-<name>-description`; an agent with no such message shows the
/// registry's English text as it is.
pub fn agent_view(agent: &vellum_search::AgentInfo) -> AgentView {
    let said = |part: &str, fallback: &str| {
        MessageId::parse(&format!("agent-{}-{part}", agent.name))
            .map_or_else(|| Msg::literal(fallback), |id| Msg::Id(id, Vec::new()))
    };
    AgentView {
        name: agent.name.to_owned(),
        title: said("title", agent.title),
        description: said("description", agent.description),
    }
}
