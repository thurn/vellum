//! A recording, and the session's recorded answers to the commands a test's presses send.
//!
//! The answers follow the web interface's fixture transport (`fixtureTransport` in
//! ui/src/ipc.ts): each command has a queue of recorded responses, the first answers it and is
//! used up unless it is the last, and a response recorded with its request answers that
//! request alone. A `choose`, or a `click` whose reply says it answered, plays the recording
//! on to its next views.

use crate::client;
use app_screens::screens::bug_report;
use app_screens::screens::settings::Message as SettingsMessage;
use app_screens::screens::start::Continuable;
use app_screens::screens::testing::playground::Card;
use client::{Failure, Reply, SessionCommand};
use kit_ui::element::Action;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vellum_protocol::GameUpdate;
use vellum_protocol::card_records::CardRecords;
use vellum_protocol::ipc::{
    self, CancelRequest, ChooseRequest, ConcedeRequest, DelegateRequest, FixtureMessage,
    PassOnRequest, SetStopsRequest, UndoRequest,
};
use vellum_protocol::match_play::SideboardReply;
use vellum_protocol::multiplayer::RoomView;
use vellum_protocol::prompt::{Click, ClickReply};
use vellum_protocol::{AgentView, CandidateIndex, SessionId};

use game_hud::navigation::{Screen, Sheet};
use game_probe::driver::{
    ARRIVE, COLOURBLIND, EFFORT, FAILURE, HANDOFF, LINKS, LOBBIES, MULTIPLAYER, OPEN, RECORDINGS,
    ROOM, SAVED_GAME, SUPPLEMENTS, UPDATE,
};

/// One recording's messages for one seat: the session's views, as `game-update` events, and
/// its responses to commands. Other events are ignored.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording(pub Vec<FixtureMessage>);

impl std::ops::Deref for Recording {
    type Target = [FixtureMessage];

    fn deref(&self) -> &[FixtureMessage] {
        &self.0
    }
}

// The inspector used to compile its own JSON readers for prompt discovery and relabeling.
// Borrowing the values here lets both share the replay driver's compiled readers.
impl Recording {
    /// Reads the payload of a `game-update` event.
    ///
    /// # Errors
    ///
    /// When the value is not a game update.
    pub fn decode_update(value: &Value) -> Result<GameUpdate, serde_json::Error> {
        game_json::game_update(value)
    }

    /// Reads the answer to a `click` command.
    ///
    /// # Errors
    ///
    /// When the value is not a click reply.
    pub fn decode_click(value: &Value) -> Result<ClickReply, serde_json::Error> {
        game_json::click_reply(value)
    }

    /// Reads the answer to a `list_agents` command.
    ///
    /// # Errors
    ///
    /// When the value is not a list of agents.
    pub fn decode_agents(value: &Value) -> Result<Vec<AgentView>, serde_json::Error> {
        game_json::agents(value)
    }

    /// Reads the answer to a `card_records` command.
    ///
    /// # Errors
    ///
    /// When the value is not a set of card records.
    pub fn decode_card_records(value: &Value) -> Result<CardRecords, serde_json::Error> {
        game_json::card_records(value)
    }
}

impl Recording {
    /// The recording's views, in order.
    ///
    /// # Errors
    ///
    /// When a `game-update` event does not hold a view.
    pub fn views(&self) -> Result<Vec<GameUpdate>, String> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(at, message)| match message {
                FixtureMessage::Event { event, payload } if event == ipc::GAME_UPDATE => Some(
                    Recording::decode_update(payload)
                        .map_err(|error| format!("message {at} is not a view: {error}")),
                ),
                _ => None,
            })
            .collect()
    }
}

impl Recording {
    /// For each view, in order, how long after the view before it the session sent it, in
    /// nanoseconds, where an `ARRIVE` event just before the view says so.
    ///
    /// # Errors
    ///
    /// When an `ARRIVE` event's payload is not a whole number of milliseconds, or no view
    /// follows it.
    pub fn arrivals(&self) -> Result<Vec<Option<u64>>, String> {
        let mut arrivals = Vec::new();
        let mut next = None;
        for (at, message) in self.0.iter().enumerate() {
            match message {
                FixtureMessage::Event { event, payload } if event == ARRIVE => {
                    let milliseconds = payload.as_u64().ok_or_else(|| {
                        format!("message {at}: {ARRIVE} needs a whole number of milliseconds")
                    })?;
                    next = Some(milliseconds * 1_000_000);
                }
                FixtureMessage::Event { event, .. } if event == ipc::GAME_UPDATE => {
                    arrivals.push(next.take());
                }
                _ => {}
            }
        }
        match next {
            Some(_) => Err(format!("no view follows the last {ARRIVE} event")),
            None => Ok(arrivals),
        }
    }
}

impl Recording {
    /// The card store's records that the recording answered `card_records` with, if it holds
    /// them: every recording in the pack starts with them (`card_records::fixture_message`).
    ///
    /// # Errors
    ///
    /// When the recorded answer is not card records.
    pub fn card_records(&self) -> Result<Option<CardRecords>, String> {
        let Some(value) = self.0.iter().find_map(|message| match message {
            FixtureMessage::Response { command, value, .. } if command == ipc::CARD_RECORDS => {
                Some(value)
            }
            _ => None,
        }) else {
            return Ok(None);
        };
        Recording::decode_card_records(value)
            .map(Some)
            .map_err(|error| format!("the recorded `card_records` answer is not one: {error}"))
    }
}

impl Recording {
    /// The agents the recording answered `list_agents` with, if it holds them: a screen's
    /// recording does, so that the start screen has opponents to offer.
    ///
    /// # Errors
    ///
    /// When the recorded answer is not a list of agents.
    pub fn agents(&self) -> Result<Option<Vec<AgentView>>, String> {
        let Some(value) = self.0.iter().find_map(|message| match message {
            FixtureMessage::Response { command, value, .. } if command == ipc::LIST_AGENTS => {
                Some(value)
            }
            _ => None,
        }) else {
            return Ok(None);
        };
        Recording::decode_agents(value)
            .map(Some)
            .map_err(|error| format!("the recorded `list_agents` answer is not one: {error}"))
    }
}

impl Recording {
    /// The names its `RECORDINGS` event lists, if it has one.
    #[must_use]
    pub fn recordings(&self) -> Option<Vec<String>> {
        self.0.iter().find_map(|message| match message {
            FixtureMessage::Event { event, payload } if event == RECORDINGS => {
                Vec::<String>::deserialize(payload).ok()
            }
            _ => None,
        })
    }

    /// The Colourblind indicators preference the recording starts with, if specified.
    pub(super) fn colourblind(&self) -> Option<bool> {
        self.0.iter().find_map(|message| match message {
            FixtureMessage::Event { event, payload } if event == COLOURBLIND => payload.as_bool(),
            _ => None,
        })
    }

    /// The saved effort levels its `EFFORT` event gives, the player's own and calibration's,
    /// if it has one.
    pub(super) fn effort(&self) -> Option<(Option<u8>, Option<u8>)> {
        let level = |payload: &Value, key: &str| {
            (payload.get(key).and_then(Value::as_u64)).and_then(|level| u8::try_from(level).ok())
        };
        self.0.iter().find_map(|message| match message {
            FixtureMessage::Event { event, payload } if event == EFFORT => {
                Some((level(payload, "own"), level(payload, "calibrated")))
            }
            _ => None,
        })
    }

    /// The state its `HANDOFF` event hands over, if it has one.
    #[must_use]
    pub fn handoff(&self) -> Option<&Value> {
        self.0.iter().find_map(|message| match message {
            FixtureMessage::Event { event, payload } if event == HANDOFF => Some(payload),
            _ => None,
        })
    }

    /// What Continue goes back to, if it holds a `SAVED_GAME` event, so the main menu offers
    /// Continue.
    #[must_use]
    pub fn saved_game(&self) -> Option<Continuable> {
        self.0.iter().find_map(|message| match message {
            FixtureMessage::Event { event, payload } if event == SAVED_GAME => {
                Some(match payload {
                    Value::String(kind) if kind == "hosted" => Continuable::Hosted,
                    _ => match payload.get("joined").and_then(Value::as_str) {
                        Some(host) => Continuable::Joined {
                            host: host.to_owned(),
                        },
                        None => Continuable::Solo,
                    },
                })
            }
            _ => None,
        })
    }

    /// The Multiplayer page's offers its `MULTIPLAYER` event gives, if it has one.
    #[must_use]
    pub fn multiplayer(&self) -> Option<client::Input> {
        self.0.iter().find_map(|message| match message {
            FixtureMessage::Event { event, payload } if event == MULTIPLAYER => {
                Some(client::Input::Multiplayer {
                    rejoin: payload
                        .get("rejoin")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    resumable: payload
                        .get("resumable")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                })
            }
            _ => None,
        })
    }

    /// The discovery snapshots the story delivers when the player starts watching.
    pub(super) fn lobbies(&self) -> impl Iterator<Item = client::Input> + '_ {
        self.0.iter().enumerate().filter_map(|(at, message)| {
            let FixtureMessage::Event { event, payload } = message else {
                return None;
            };
            (event == LOBBIES).then(|| {
                let lobbies = game_json::lobbies(payload).unwrap_or_else(|error| {
                    panic!("message {at} has invalid lobby offers: {error}")
                });
                client::Input::Lobbies(lobbies)
            })
        })
    }

    /// The connections its `LINKS` event gives, if it has one.
    ///
    /// # Panics
    ///
    /// When the event's payload is not an array of connections.
    #[must_use]
    pub fn links(&self) -> Option<client::Input> {
        self.0.iter().find_map(|message| match message {
            FixtureMessage::Event { event, payload } if event == LINKS => {
                Some(client::Input::Links(
                    Vec::deserialize(payload)
                        .unwrap_or_else(|error| panic!("invalid connections: {error}")),
                ))
            }
            _ => None,
        })
    }

    /// What its `SUPPLEMENTS` event offers, if it has one.
    ///
    /// # Panics
    ///
    /// When the event's payload is not what the session can take.
    #[must_use]
    pub fn supplements(&self) -> Option<client::Input> {
        self.0.iter().find_map(|message| match message {
            FixtureMessage::Event { event, payload } if event == SUPPLEMENTS => {
                Some(super::supplements::input(payload))
            }
            _ => None,
        })
    }

    /// The rooms its `ROOM` events give, in order.
    ///
    /// # Panics
    ///
    /// When a `ROOM` event's payload is not a room.
    #[must_use]
    pub fn rooms(&self) -> Vec<client::Input> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(at, message)| match message {
                FixtureMessage::Event { event, payload } if event == ROOM => {
                    Some(game_json::room(payload).map_or_else(
                        |error| panic!("message {at} is not a room: {error}"),
                        client::Input::Room,
                    ))
                }
                _ => None,
            })
            .collect()
    }

    /// The inputs its `UPDATE` events stand for, in order.
    ///
    /// # Panics
    ///
    /// When an `UPDATE` event's payload is none of `"updating"`, `{"updated": <number>}` and `{"version": <number>}`.
    #[must_use]
    pub fn updates(&self) -> Vec<client::Input> {
        let mut inputs = Vec::new();
        for message in &self.0 {
            let FixtureMessage::Event { event, payload } = message else {
                continue;
            };
            if event != UPDATE {
                continue;
            }
            let input = if payload.as_str() == Some("updating") {
                client::Input::Updating(true)
            } else if payload.as_str() == Some("ready") {
                client::Input::UpdateReady(true)
            } else if let Some(serial) = payload.get("version").and_then(Value::as_u64) {
                client::Input::Version(serial)
            } else if let Some(serial) = payload.get("updated").and_then(Value::as_u64) {
                client::Input::Updated(serial)
            } else {
                panic!("{UPDATE} has an unknown payload: {payload}");
            };
            inputs.push(input);
        }
        inputs
    }

    /// The failures its `FAILURE` events name, in order.
    ///
    /// # Panics
    ///
    /// When a `FAILURE` event names no failure.
    #[must_use]
    pub fn failures(&self) -> Vec<Failure> {
        let named = |payload: &Value| {
            let name = payload.as_str().unwrap_or_default();
            Failure::named(name).unwrap_or_else(|| panic!("{FAILURE} names no failure: {name:?}"))
        };
        (self.0.iter())
            .filter_map(|message| match message {
                FixtureMessage::Event { event, payload } if event == FAILURE => {
                    Some(named(payload))
                }
                _ => None,
            })
            .collect()
    }

    /// The presses that its `OPEN` events stand for, in order.
    ///
    /// # Panics
    ///
    /// When an `OPEN` event names no screen or sheet.
    #[must_use]
    pub fn opens(&self) -> Vec<Action> {
        let name_of = |payload: &Value| payload.as_str().unwrap_or_default().to_owned();
        (self.0.iter())
            .filter_map(|message| match message {
                FixtureMessage::Event { event, payload } if event == OPEN => Some(name_of(payload)),
                _ => None,
            })
            .map(|name| {
                let screen = Screen::ALL.into_iter().find(|screen| screen.name() == name);
                let sheet = Sheet::ALL.into_iter().find(|sheet| sheet.name() == name);
                match (screen, sheet) {
                    (Some(screen), _) => {
                        Action::new(app_screens::screens::start::Message::Open(screen))
                    }
                    (None, Some(Sheet::Settings)) => Action::new(SettingsMessage::Open),
                    (None, Some(Sheet::BugReport)) => Action::new(bug_report::Message::Open),
                    (None, Some(Sheet::GameMenu)) => {
                        Action::new(app_screens::screens::game_menu::Message::Open)
                    }
                    (None, Some(Sheet::Analytics)) => {
                        Action::new(app_screens::screens::analytics::Message::Open)
                    }
                    (None, None) => panic!("{OPEN} names no screen or sheet: {name:?}"),
                }
            })
            .collect()
    }
}

/// The recorded answer to a command.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub reply: Reply,
    /// The room confirmation delivered after a Join in a screen story.
    pub room: Option<RoomView>,
    /// Whether the answer plays the recording on to its next views.
    pub plays_on: bool,
}

/// The recorded responses, one queue per command.
///
/// A queue holds the indices of its responses in the recording rather than copies of them. A
/// test plays its recording several times and makes a new `Responses` each time, and copying
/// every response, the card store's records among them, took about a tenth of a test's time.
#[derive(Clone, Debug, Default)]
pub struct Responses {
    recording: Arc<Recording>,
    queues: BTreeMap<String, VecDeque<usize>>,
}

impl Responses {
    #[must_use]
    pub fn new(recording: &Recording) -> Self {
        Self::shared(Arc::new(recording.clone()))
    }

    /// The responses of a recording that other pages share.
    #[must_use]
    pub fn shared(recording: Arc<Recording>) -> Self {
        let mut queues: BTreeMap<String, VecDeque<usize>> = BTreeMap::new();
        for (at, message) in recording.0.iter().enumerate() {
            if let FixtureMessage::Response { command, .. } = message {
                queues.entry(command.clone()).or_default().push_back(at);
            }
        }
        Self { recording, queues }
    }

    /// The recorded answer to `command`.
    ///
    /// # Errors
    ///
    /// When the recording has no response for the command, when its response was recorded for
    /// another request, or when the command is an undo or a cancel, which the driver does not
    /// replay.
    pub fn answer(&mut self, command: &SessionCommand) -> Result<Answer, String> {
        let (name, request) = wire(command);
        // Screen recordings made before discovery have no answer to a watch request.
        if name == WATCH_LOBBIES && !self.queues.contains_key(name) {
            return Ok(Answer {
                reply: reply(name),
                room: None,
                plays_on: false,
            });
        }
        if matches!(name, ipc::UNDO | ipc::CANCEL) {
            return Err(format!(
                "the recording cannot replay `{name}`: the test driver does not rewind a \
                 recording"
            ));
        }
        if let SessionCommand::Click(click) = command
            && matches!(click.click, Click::Button { .. })
            && !self.queues.contains_key(ipc::CLICK)
            && self.queues.contains_key(ipc::CHOOSE)
        {
            // A recording made without clicks (`pay-default`) holds the stand-in's answer to
            // each prompt as a `choose`, and the views that answer led to. A press on one of
            // the prompt's buttons answers the prompt, so it takes the recorded answer and
            // plays on to those views, as any candidate's `choose` would.
            self.answer(&SessionCommand::Choose(ChooseRequest {
                decision: click.decision,
                index: CandidateIndex(0),
                continuation: None,
            }))?;
            return Ok(Answer {
                reply: Reply::Click(Ok(ClickReply::Answered)),
                room: None,
                plays_on: true,
            });
        }
        let queue = self
            .queues
            .get_mut(name)
            .filter(|queue| !queue.is_empty())
            .ok_or_else(|| format!("the recording has no response for `{name}` ({command:?})"))?;
        // A click on a later decision than the recorded clicks at the front of the queue was
        // made by a test that let the recording play past the decisions those answered, which
        // the recording's own views answered instead: they are skipped.
        if let SessionCommand::Click(click) = command {
            let recording = &self.recording;
            while queue.len() > 1
                && seq_of(&recording.0[queue[0]])
                    .is_some_and(|seq| seq < u64::from(click.decision.seq))
            {
                queue.pop_front();
            }
        }
        let at = *queue.front().expect("the queue is not empty");
        let FixtureMessage::Response {
            request: recorded,
            value,
            ..
        } = &self.recording.0[at]
        else {
            unreachable!("only responses are queued");
        };
        if let Some(recorded) = recorded
            && Some(recorded) != request.as_ref()
        {
            let asked = request.map_or_else(|| "nothing".to_owned(), |r| r.to_string());
            return Err(format!("`{name}` was recorded for {recorded}, not {asked}"));
        }
        if queue.len() > 1 {
            queue.pop_front();
        }
        recorded_answer(name, command, value)
    }
}

fn recorded_answer(name: &str, command: &SessionCommand, value: &Value) -> Result<Answer, String> {
    if name == ipc::CLICK {
        let reply = Recording::decode_click(value)
            .map_err(|error| format!("the recorded `click` reply is not one: {error}"))?;
        let plays_on = reply == ClickReply::Answered;
        return Ok(Answer {
            reply: Reply::Click(Ok(reply)),
            room: None,
            plays_on,
        });
    }
    let recorded = |what: &str, error: serde_json::Error| {
        format!("the recorded `{what}` answer is not one: {error}")
    };
    let reply = match (name, command) {
        (ipc::SUBMIT_SIDEBOARD, _) => Reply::Sideboard(
            SideboardReply::deserialize(value).map_err(|error| recorded(name, error))?,
        ),
        (PLAYGROUND_FIND, SessionCommand::PlaygroundFind(text)) => Reply::PlaygroundFound(
            text.clone(),
            Option::<String>::deserialize(value).map_err(|error| recorded(name, error))?,
        ),
        (PLAYGROUND_EXAMPLES, _) => Reply::PlaygroundExamples(Ok(
            Card::deserialize(value).map_err(|error| recorded(name, error))?
        )),
        (PLAYGROUND_START, _) => Reply::PlaygroundStarted(Ok(
            SessionId::deserialize(value).map_err(|error| recorded(name, error))?
        )),
        _ => reply(name),
    };
    // A Join can reply before the remote host confirms that the guest has a seat.
    // A story can supply the later room here to deliver it after the Join press.
    let room = if name == JOIN {
        game_json::joined_room(value).map_err(|error| recorded(name, error))?
    } else {
        None
    };
    Ok(Answer {
        reply,
        room,
        plays_on: name == ipc::CHOOSE,
    })
}

/// Decode the recorded response for commands whose replies do not advance play.
fn reply(name: &str) -> Reply {
    match name {
        ipc::START_GAME => Reply::Started(Ok(())),
        _ => Reply::Done(Ok(())),
    }
}

/// The sequence number of the decision a recorded click was made on, if `message` is one.
fn seq_of(message: &FixtureMessage) -> Option<u64> {
    let FixtureMessage::Response {
        request: Some(request),
        ..
    } = message
    else {
        return None;
    };
    request.get("decision")?.get("seq")?.as_u64()
}

/// The names a story's recorded answers to the playground's commands go by: the web app's IPC
/// has none, its playground page having had a server of its own.
pub const PLAYGROUND_FIND: &str = "playground_find";
pub const PLAYGROUND_EXAMPLES: &str = "playground_examples";
pub const PLAYGROUND_START: &str = "playground_start";
/// The name a story's recorded answer to joining another player's game goes by: the web app
/// never joined one.
pub const JOIN: &str = "join";

/// The names a story's recorded answers to the Multiplayer page's commands go by: the web app's
/// IPC has no multiplayer.
pub const OPEN_ROOM: &str = "open_room";
pub const REJOIN_ROOM: &str = "rejoin_room";
pub const RESUME_ROOM: &str = "resume_room";
pub const CANCEL_JOIN: &str = "cancel_join";
pub const SEAT_AGENT: &str = "seat_agent";
pub const ADD_SEAT: &str = "add_seat";
pub const REMOVE_SEAT: &str = "remove_seat";
pub const RENAME: &str = "rename";
pub const START_ROOM: &str = "start_room";
pub const PLAY_AGAIN: &str = "play_again";
pub const LET_AGENT_PLAY: &str = "let_agent_play";
pub const REOPEN_SEAT: &str = "reopen_seat";
pub const PICK_DECK: &str = "pick_deck";
pub const PICK_SUPPLEMENT: &str = "pick_supplement";
pub const READY: &str = "ready";
pub const LEAVE_ROOM: &str = "leave_room";
pub const WATCH_LOBBIES: &str = "watch_lobbies";

/// The command's name as the app's IPC knows it, and its request as the app would receive it.
fn wire(command: &SessionCommand) -> (&'static str, Option<Value>) {
    fn value(request: &impl Serialize) -> Option<Value> {
        serde_json::to_value(request).ok()
    }
    match command {
        SessionCommand::Start(request) => (ipc::START_GAME, value(request)),
        SessionCommand::SubmitSideboard(request) => (ipc::SUBMIT_SIDEBOARD, value(request)),
        SessionCommand::Resume => (ipc::RESUME_GAME, None),
        SessionCommand::Choose(request) => (ipc::CHOOSE, value(request)),
        SessionCommand::Click(request) => (ipc::CLICK, value(request)),
        &SessionCommand::Cancel(decision) => (ipc::CANCEL, value(&CancelRequest { decision })),
        &SessionCommand::Undo(decision) => (ipc::UNDO, value(&UndoRequest { decision })),
        SessionCommand::Shortcut(request) => (ipc::PROPOSE_SHORTCUT, value(request)),
        SessionCommand::RespondShortcut(request) => (ipc::RESPOND_SHORTCUT, value(request)),
        SessionCommand::CancelProposal(request) => (ipc::CANCEL_PROPOSAL, value(request)),
        &SessionCommand::PassOn(decision) => (ipc::PASS_ON, value(&PassOnRequest { decision })),
        &SessionCommand::Delegate(decision) => {
            (ipc::DELEGATE, value(&DelegateRequest { decision }))
        }
        &SessionCommand::SetStops(session, stops) => {
            (ipc::SET_STOPS, value(&SetStopsRequest { session, stops }))
        }
        &SessionCommand::Concede(session) => (ipc::CONCEDE, value(&ConcedeRequest { session })),
        // The playground has no command of the web app's: a recording never answers one.
        SessionCommand::PlaygroundFind(text) => (PLAYGROUND_FIND, value(text)),
        SessionCommand::PlaygroundExamples(card) => (PLAYGROUND_EXAMPLES, value(card)),
        SessionCommand::PlaygroundStart { card, variant } => {
            (PLAYGROUND_START, value(&[card, variant]))
        }
        SessionCommand::Join { invite, name } => (JOIN, value(&(invite, name))),
        SessionCommand::OpenRoom(room) if !room.options.is_default() => (
            OPEN_ROOM,
            value(&(
                &room.format,
                room.seats,
                &room.deck,
                &room.name,
                room.options,
            )),
        ),
        SessionCommand::OpenRoom(room) => (
            OPEN_ROOM,
            value(&(&room.format, room.seats, &room.deck, &room.name)),
        ),
        SessionCommand::Rejoin { name } => (REJOIN_ROOM, value(name)),
        SessionCommand::ResumeRoom => (RESUME_ROOM, None),
        SessionCommand::CancelJoin => (CANCEL_JOIN, None),
        &SessionCommand::SeatAgent { seat, agent } => (SEAT_AGENT, value(&(seat, agent))),
        &SessionCommand::AddSeat { agent } => (ADD_SEAT, value(&agent)),
        SessionCommand::RemoveSeat(seat) => (REMOVE_SEAT, value(seat)),
        SessionCommand::Rename(name) => (RENAME, value(name)),
        SessionCommand::StartRoom => (START_ROOM, None),
        SessionCommand::PlayAgain => (PLAY_AGAIN, None),
        SessionCommand::LetAgentPlay(seat) => (LET_AGENT_PLAY, value(seat)),
        SessionCommand::ReopenSeat(seat) => (REOPEN_SEAT, value(seat)),
        SessionCommand::PickDeck(deck) => (PICK_DECK, value(deck)),
        SessionCommand::PickSupplement(supplement) => (PICK_SUPPLEMENT, value(supplement)),
        SessionCommand::Ready(ready) => (READY, value(ready)),
        SessionCommand::LeaveRoom => (LEAVE_ROOM, None),
        SessionCommand::WatchLobbies(watch) => (WATCH_LOBBIES, value(watch)),
    }
}
