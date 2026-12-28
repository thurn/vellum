//! The start screen's new-game controls (the format and, for Commander, the opponent count;
//! each player's deck, the AI's effort and the fair deal) and navigation. The opponent is always
//! the agent the host offers first: the ladder's champion.
//!
//! The screen shows no seed. A game's seed comes from the command line (`--seed`) or from the
//! form an earlier version of the library handed over (`Form::seed`), and is otherwise dealt from
//! the clock.

mod deck;
mod effort;
mod keys;
pub mod menu;
mod multiplayer;
mod room;
mod view;

pub use deck::{DeckPick, FormatPick};
pub use effort::{NotASeed, effort_label, effort_level, seed, work};
pub use keys::{SHORTCUTS, tool_press};
pub use room::{RoomCommand, RoomMessage};

use crate::links::PeerLink;
use crate::screens::amethyst;
use game_table::table::Window;
use game_table::words::Words;
use kit_scene::{Context, Feature};
use kit_ui::element::Element;
use kit_ui::widgets::Fields;
use kit_ui::widgets::screen::ScreenColumn;
use vellum_protocol::multiplayer::LobbyOffer;
use vellum_protocol::protocol::Status;
use vellum_protocol::{AgentView, COMMANDER_FORMAT, SessionId, StartRequest};

use super::Screen;

/// The name of the field in the player's own seat of a room, which holds the player's name.
pub const NAME: &str = "your name";

/// The name of the Multiplayer page's field holding the invite link or code to join.
pub const INVITE: &str = "invite";

/// What the main menu's Continue goes back to: the newest unfinished game of the single-player
/// saves, the room this app hosts, and the game it last joined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Continuable {
    /// The newest unfinished single-player save (`Command::Continue`).
    Solo,
    /// The room this app hosts, in its lobby or with its game unfinished
    /// (`Command::ResumeHosted`).
    Hosted,
    /// The game this app last joined, hosted by the player named `host` (`Command::Rejoin`).
    Joined { host: String },
}

/// The fewest and most seats of a hosted game that has no fixed count: a two-player game up to
/// the table's six seats.
pub const SEATS: std::ops::RangeInclusive<u8> = 2..=6;

/// The name of the seed field that earlier versions of the screen showed, which the focus an
/// earlier version handed over can still name.
pub const SEED: &str = "seed";

/// The engine steps a decision the opponent searches for each level of the effort slider:
/// 400k, so that the slider's 100 is 40M and its default is 30M.
const WORK_PER_LEVEL: u64 = 400_000;

/// The effort slider's level when the screen opens: 75, which is 30M engine steps a decision,
/// the work the champion searched with before the slider existed.
pub const DEFAULT_EFFORT: u8 = 75;

/// The effort slider's lowest level, 5, which is 2M engine steps a decision: no search at all
/// would not be the champion.
const LEAST_EFFORT: u8 = kit_ui::widgets::STEP;

/// The opponent count the screen opens with in a Commander game: a pod of four.
pub const DEFAULT_OPPONENTS: u8 = 3;

/// The fewest and most AI opponents a Commander game from the screen seats.
pub const OPPONENTS: std::ops::RangeInclusive<u8> = 1..=5;

pub struct StartScreen;

#[derive(Debug)]
pub struct State {
    /// The agent the host offers first, which every game the screen starts is played against.
    agent: Option<String>,
    /// The effort level the player chose with the slider, saved in the settings, or `None`
    /// until they move it.
    own_effort: Option<u8>,
    /// The effort level calibration measured for this machine, or `None` before it has run.
    calibrated_effort: Option<u8>,
    format: FormatPick,
    /// How many AI opponents a Commander game seats.
    opponents: u8,
    /// The player's Commander deck, which the Commander format plays instead of `deck`.
    commander: DeckPick,
    /// The player's constructed deck. The shared deck is a format of its own (`FormatPick::Dandan`).
    deck: DeckPick,
    /// The opponent's deck, which a shared deck ignores.
    opponent_deck: DeckPick,
    /// The deck dropdown whose list is open, if any.
    open: Option<Side>,
    fair: bool,
    /// Whether the Fair deal explanation is pinned open.
    fair_info: bool,
    /// Only another press for this same session can concede it.
    confirming: Option<SessionId>,
    /// The seed the next game is dealt from, as text, which only a handoff or a test sets: blank,
    /// or text that is not a seed, deals from the clock.
    seed: String,
    /// What a view from a new session should do while the start screen is up.
    waiting: Waiting,
    /// The Multiplayer page's state: the host setup's choices and what the page offers.
    multiplayer: multiplayer::Multiplayer,
    /// Ephemeral interactive demo state for the Amethyst design system gallery.
    amethyst: amethyst::Demo,
}

/// Whose deck a dropdown chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Own,
    Opponent,
}

/// What the start screen waits for a new session's view to do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Waiting {
    /// Nothing: a view arriving now leaves the screen as it is.
    #[default]
    Nothing,
    /// Take the player from Start to the game the host resumed at launch, or that Continue
    /// resumed.
    Resume,
    /// The session confirmed a saved game. Keep Start hidden until the first board.
    Board,
    /// Enter the game of a fair deal, which the session judges for seconds before the game
    /// starts. Meanwhile the start screen stays up with its start button disabled, rather than
    /// the game screen showing the previous game.
    Deal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    Menu(menu::MenuAction),
    /// Go back to the game the main menu offers (`Inputs::saved_game`).
    Continue(Continuable),
    Agents(Vec<AgentView>, bool),
    Resuming,
    /// A view arrived from a session newer than any the client had shown: the first view at
    /// launch, or the first of a game just started.
    NewSession {
        resuming: bool,
    },
    /// The session refused the game the start button asked for: nothing is waited for any
    /// more, and the form stays as it was.
    StartRefused,
    Leave,
    Open(Screen),
    Start(Option<SessionId>),
    /// Set the effort slider to this level. The slider's own press carries its current level.
    /// The level becomes the player's own and is saved (`Request::SaveEffort`).
    Effort(u8),
    /// The saved effort levels: the player's own and calibration's, as the settings hold them.
    /// The slider shows the player's own level if there is one, else calibration's, else
    /// `DEFAULT_EFFORT`.
    SavedEffort {
        own: Option<u8>,
        calibrated: Option<u8>,
    },
    /// Choose the format of the game.
    Format(FormatPick),
    /// Choose how many AI opponents a Commander game seats, from `OPPONENTS`.
    Opponents(u8),
    /// Choose the player's deck, and close its dropdown. A Commander deck sets the deck the
    /// Commander format plays, and a constructed deck the constructed one. The shared deck is
    /// not offered: it is the Dandân format.
    Deck(DeckPick),
    /// Choose the opponent's deck, and close its dropdown. A shared deck is not offered.
    OpponentDeck(DeckPick),
    /// Open this side's deck dropdown, or close it if it is open.
    Dropdown(Side),
    /// Close the open setup popup, as a press outside it or Escape does.
    CloseDropdown,
    FairDeal,
    /// Pin or dismiss the Fair deal explanation.
    FairDealInfo,
    /// Set the seed the next game is dealt from, as text (`State::seed`).
    Seed(String),
    /// The player's name as the settings hold it, which fills the name field of their seat.
    SavedName(Option<String>),
    /// The name field of the player's own seat changed. The name is saved, and the room shows
    /// it.
    Name(String),
    /// The invite field changed.
    Invite(String),
    /// Join the game named by the invite.
    Join,
    /// Join the open lobby whose row supplied this invite.
    JoinLobby(String),
    /// The current open lobbies from peer discovery.
    Lobbies(Vec<LobbyOffer>),
    /// The connections to the other players' apps now.
    Links(Vec<PeerLink>),
    /// Watch for open lobbies while the Multiplayer page offers games to join.
    WatchLobbies(bool),
    /// Open a room for a hosted game of this format.
    Host(FormatPick),
    /// Go back to the game of this host, which the app joined last.
    Rejoin,
    /// Stop the join in progress.
    CancelJoin,
    /// The player left the Multiplayer page, which stops a join in progress.
    LeftMultiplayer,
    /// The join in progress reached its room, failed or was refused.
    JoinEnded,
    /// Resume the hosted game that was left unfinished.
    ResumeHosted,
    /// What the Multiplayer page offers besides hosting and joining: Rejoin and the host's name
    /// it names, and whether Resume is offered.
    Offers {
        rejoin: Option<String>,
        resumable: bool,
    },
    /// The room of a game with several human players, and the presses on its card.
    Room(RoomMessage),
    /// Interactive controls inside the Amethyst design system gallery.
    Amethyst(amethyst::Message),
    /// Set every control of the new-game form at once, as when a new version of the library
    /// takes over the form the previous version showed.
    Restore(Form),
}

/// The new-game form's values: what a player set on the start screen before starting a game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    /// The player's deck's key (`DeckPick::key`), which stays the same when `DECKS` is
    /// reordered.
    pub deck: String,
    /// The opponent's deck's key.
    pub opponent_deck: String,
    /// The format, and the Commander deck's key and opponent count it plays with.
    pub format: FormatPick,
    pub commander: String,
    pub opponents: u8,
    /// The effort slider's level.
    pub effort: u8,
    pub fair: bool,
    /// The seed's text (`State::seed`).
    pub seed: String,
}

pub enum Command {
    Concede(SessionId),
    /// Resume the newest unfinished saved game.
    Continue,
    WatchLobbies(bool),
    Start(StartRequest),
    /// Join the room of the invite link or code, under the name saved in settings.
    Join {
        invite: String,
        name: String,
    },
    /// Open a room for a hosted game, played by this host under this name. `deck` is the host's
    /// deck key (`DeckPick::key`), as in a `StartRequest`.
    OpenRoom {
        format: FormatPick,
        seats: u8,
        deck: String,
        name: String,
    },
    /// Rejoin the game this app last joined, under this name.
    Rejoin {
        name: String,
    },
    /// Resume the hosted game that was left unfinished.
    ResumeHosted,
    /// A command of the room's card, for the hosted room or the guest's seat.
    /// Stop the dial of the join in progress.
    CancelJoin,
    Room(RoomCommand),
}

pub enum Request {
    ConfirmReplacement,
    Menu(menu::MenuAction),
    Open(Screen),
    /// Show the start screen until a session view arrives.
    AwaitGame,
    /// Enter the new game after sending the session commands.
    EnterGame,
    /// Let the first session view show the resumed game.
    ResumeGame,
    /// Save this level as the player's own effort (`Settings::effort`).
    SaveEffort(u8),
    /// Save the player's name (`Settings::name`).
    SaveName(String),
    /// Copy this invite link to the clipboard, or on a phone offer it to the share sheet.
    ShareInvite(String),
}

#[derive(Clone, Copy)]
#[allow(clippy::struct_excessive_bools)] // Each is one independent fact the page shows.
pub struct Inputs<'a> {
    pub page: menu::Page,
    pub build: menu::Build,
    pub tooltip: kit_base::data::flat::Tooltip,
    pub window: Window,
    pub column: Option<ScreenColumn>,
    pub in_progress: bool,
    /// What the main menu's Continue goes back to, if it offers Continue: an unfinished saved
    /// game the host did not resume at launch, a hosted room or a joined game.
    pub saved_game: Option<&'a Continuable>,
    pub session: Option<SessionId>,
    pub has_recordings: bool,
    /// Whether `Settings::always_relay` is on.
    pub always_relay: bool,
    /// Whether an update notice footer will be appended to the card, so the main menu reserves
    /// its height without scrolling.
    pub update_notice: bool,
    pub fields: &'a Fields,
    /// Turns the screen's messages into text.
    pub words: &'a Words,
}

#[derive(PartialEq)]
#[allow(clippy::struct_excessive_bools)] // As in `Inputs`.
pub struct ViewKey {
    page: menu::Page,
    build: menu::Build,
    tooltip: kit_base::data::flat::Tooltip,
    window: Window,
    column: Option<ScreenColumn>,
    in_progress: bool,
    saved_game: Option<Continuable>,
    session: Option<SessionId>,
    has_recordings: bool,
    always_relay: bool,
    update_notice: bool,
    words: Words,
}

impl Feature for StartScreen {
    const SOURCE: &'static str = file!();

    type State = State;
    type Message = Message;
    type Inputs<'a> = Inputs<'a>;
    type ViewKey = ViewKey;
    type Command = Command;
    type Request = Request;

    fn update(
        state: &mut State,
        message: &Message,
        context: &mut Context<'_, Command, Request>,
    ) -> bool {
        // Leaving or changing the setup requires a fresh confirmation.
        let reset = !matches!(message, Message::Start(_)) && state.confirming.take().is_some();
        if let Message::Room(message) = message {
            return room::update(state, message, context);
        }
        if let Message::Amethyst(message) = message {
            return state.amethyst.update(message) || reset;
        }
        if multiplayer::handles(message) {
            return multiplayer::update(state, message, context);
        }
        match message {
            Message::Menu(action) => return navigate(state, *action, context, reset),
            Message::Agents(agents, before_view) => {
                state.agent = agents.first().map(|agent| agent.name.clone());
                if *before_view && !state.resuming() {
                    state.waiting = Waiting::Resume;
                    context.request(Request::AwaitGame);
                }
            }
            Message::Continue(continuable) => {
                return continue_saved(state, continuable, context, reset);
            }
            Message::Resuming => {
                state.waiting = Waiting::Board;
                context.request(Request::ResumeGame);
                return reset;
            }
            Message::NewSession { resuming } => {
                match std::mem::take(&mut state.waiting) {
                    Waiting::Deal => {
                        context.request(Request::EnterGame);
                        return true;
                    }
                    Waiting::Resume => context.request(Request::ResumeGame),
                    Waiting::Nothing if *resuming => context.request(Request::ResumeGame),
                    Waiting::Nothing | Waiting::Board => {}
                }
                return reset;
            }
            Message::Leave => {
                state.waiting = Waiting::Nothing;
                return reset;
            }
            Message::StartRefused => {
                state.waiting = Waiting::Nothing;
                return true;
            }
            Message::Open(screen) => {
                state.waiting = Waiting::Nothing;
                context.request(Request::Open(*screen));
                return reset;
            }
            Message::Start(_) if state.dealing() => return false,
            Message::Start(going_on) => return start(state, *going_on, context),
            Message::Effort(level) => {
                let level = (*level).clamp(LEAST_EFFORT, 100);
                state.own_effort = Some(level);
                context.request(Request::SaveEffort(level));
            }
            Message::SavedEffort { own, calibrated } => {
                state.own_effort = own.map(|level| level.clamp(LEAST_EFFORT, 100));
                state.calibrated_effort = calibrated.map(|level| level.clamp(LEAST_EFFORT, 100));
            }
            Message::Format(format) => {
                state.open = None;
                state.fair_info = false;
                state.format = *format;
            }
            Message::Opponents(count) => {
                if OPPONENTS.contains(count) {
                    state.opponents = *count;
                }
            }
            Message::Deck(pick) => choose_deck(state, *pick, Side::Own),
            Message::OpponentDeck(pick) => choose_deck(state, *pick, Side::Opponent),
            Message::Dropdown(side) => {
                state.fair_info = false;
                state.open = (state.open != Some(*side)).then_some(*side);
            }
            Message::CloseDropdown => {
                let closed = state.open.take().is_some()
                    | std::mem::take(&mut state.fair_info)
                    | state.amethyst.close_popups();
                if !closed {
                    return reset;
                }
            }
            Message::FairDeal => state.fair = !state.fair,
            Message::FairDealInfo => {
                state.open = None;
                state.fair_info = !state.fair_info;
            }
            Message::Seed(text) => state.seed.clone_from(text),
            Message::Restore(form) => restore(state, form),
            // The Multiplayer page's messages went to `multiplayer::update` above.
            _ => {}
        }
        true
    }

    fn view_key(_: &State, inputs: &Inputs) -> ViewKey {
        ViewKey {
            page: inputs.page,
            build: inputs.build,
            tooltip: inputs.tooltip,
            window: inputs.window,
            column: inputs.column,
            in_progress: inputs.in_progress,
            saved_game: inputs.saved_game.cloned(),
            session: inputs.session,
            has_recordings: inputs.has_recordings,
            always_relay: inputs.always_relay,
            update_notice: inputs.update_notice,
            words: inputs.words.clone(),
        }
    }

    fn view(state: &State, inputs: Inputs) -> Element {
        view::start(state, &inputs)
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            agent: None,
            own_effort: None,
            calibrated_effort: None,
            format: FormatPick::Constructed,
            opponents: DEFAULT_OPPONENTS,
            commander: DeckPick::first_commander(),
            deck: DeckPick::Random,
            opponent_deck: DeckPick::Random,
            open: None,
            fair: true,
            fair_info: false,
            confirming: None,
            seed: String::new(),
            waiting: Waiting::Nothing,
            multiplayer: multiplayer::Multiplayer::default(),
            amethyst: amethyst::Demo::default(),
        }
    }
}

impl State {
    /// The new-game form's values as the player has set them.
    #[must_use]
    pub fn form(&self) -> Form {
        Form {
            deck: self.deck.key().to_owned(),
            opponent_deck: self.opponent_deck.key().to_owned(),
            format: self.format,
            commander: self.commander.key().to_owned(),
            opponents: self.opponents,
            effort: self.effort(),
            fair: self.fair,
            seed: self.seed.clone(),
        }
    }

    /// The level the effort slider shows and a game is started at: the player's own level if
    /// they set one, else the level calibration measured for this machine, else
    /// `DEFAULT_EFFORT`.
    #[must_use]
    pub fn effort(&self) -> u8 {
        self.own_effort
            .or(self.calibrated_effort)
            .unwrap_or(DEFAULT_EFFORT)
    }

    /// Whether a press on the Multiplayer page is still joining its game.
    #[must_use]
    pub fn connecting(&self) -> bool {
        self.multiplayer.connecting.is_some()
    }

    /// Whether the screen starts a Commander game.
    #[must_use]
    pub fn commander_game(&self) -> bool {
        self.format == FormatPick::Commander
    }

    /// The deck dropdown whose list is open, if any.
    #[must_use]
    pub fn open_dropdown(&self) -> Option<Side> {
        self.open
    }

    /// Whether any dropdown or info popup on the start screen (including the Amethyst gallery)
    /// is currently open.
    #[must_use]
    pub fn has_open_popup(&self) -> bool {
        self.open.is_some() || self.fair_info || self.amethyst.popup_open()
    }

    /// Ephemeral interactive demo state for the Amethyst design system gallery.
    #[must_use]
    pub fn amethyst(&self) -> &amethyst::Demo {
        &self.amethyst
    }

    /// The host has announced a saved game but has not sent the board yet.
    #[must_use]
    pub fn resuming(&self) -> bool {
        self.waiting == Waiting::Board
    }

    /// The room of a game with several human players that this app hosts or has joined, as
    /// it last heard it.
    #[must_use]
    pub fn room(&self) -> Option<&vellum_protocol::multiplayer::RoomView> {
        self.multiplayer.room.as_ref()
    }

    #[must_use]
    /// Whether the screen waits for the session to judge a fair deal and start its game.
    pub fn dealing(&self) -> bool {
        self.waiting == Waiting::Deal
    }
}

/// Asks the client to go to another page of the menu, unless a fair deal is being judged. The
/// format selector's buttons also choose the format the deck screen they open sets up. Back
/// from the question whether to concede the game in progress (`reset`) returns to that game, as
/// its safe answer does. Returns `reset`, as `update` does.
fn navigate(
    state: &mut State,
    action: menu::MenuAction,
    context: &mut Context<'_, Command, Request>,
    reset: bool,
) -> bool {
    if state.dealing() {
        return reset;
    }
    match action {
        menu::MenuAction::Back if reset => {
            context.request(Request::Open(Screen::Game));
            return reset;
        }
        menu::MenuAction::Visit(menu::Page::Format(format)) => {
            state.open = None;
            state.format = format;
        }
        _ => {}
    }
    state.fair_info = false;
    state.amethyst.close_popups();
    context.request(Request::Menu(action));
    reset
}

/// Asks the session to resume the saved game the main menu offers. Its first view takes the
/// player to it (`Message::NewSession`). Returns `reset`, as `update` does.
/// Goes back to `continuable`: resumes the single-player save, reopens the hosted room (whose
/// Room page or game the host's reply shows), or rejoins the joined game under the name the
/// Multiplayer page holds.
fn continue_saved(
    state: &mut State,
    continuable: &Continuable,
    context: &mut Context<'_, Command, Request>,
    reset: bool,
) -> bool {
    match continuable {
        Continuable::Solo => {
            state.waiting = Waiting::Resume;
            context.command(Command::Continue);
        }
        Continuable::Hosted => context.command(Command::ResumeHosted),
        // The Multiplayer page shows the join, with its Cancel.
        Continuable::Joined { host } => {
            if state.multiplayer.connecting.is_none() {
                state.multiplayer.connecting = Some(multiplayer::Connecting::Rejoin);
                state.multiplayer.rejoin.get_or_insert_with(|| host.clone());
                let page = menu::Page::Multiplayer;
                context.request(Request::Menu(menu::MenuAction::Visit(page)));
                context.command(Command::Rejoin {
                    name: state.multiplayer.name.clone(),
                });
            }
        }
    }
    reset
}

/// Updates the player's or opponent's chosen deck and closes the open dropdown.
fn choose_deck(state: &mut State, pick: DeckPick, side: Side) {
    state.open = None;
    match side {
        Side::Own if pick.is_commander() => state.commander = pick,
        Side::Own if !pick.shared() && (pick.deck().is_some() || pick == DeckPick::Random) => {
            state.deck = pick;
        }
        Side::Opponent
            if !pick.shared()
                && !pick.is_commander()
                && (pick.deck().is_some() || pick == DeckPick::Random) =>
        {
            state.opponent_deck = pick;
        }
        _ => {}
    }
}

/// Sets every control of the form to `form`'s values, as a new version of the library does.
fn restore(state: &mut State, form: &Form) {
    state.format = form.format;
    // A deck this version does not offer keeps the deck chosen now. A version that offered the
    // shared deck as a constructed deck meant the Dandân format.
    match DeckPick::of_key(&form.deck).filter(|pick| !pick.is_commander()) {
        Some(pick) if pick.shared() => {
            if form.format == FormatPick::Constructed {
                state.format = FormatPick::Dandan;
            }
        }
        Some(pick) => state.deck = pick,
        None => {}
    }
    if let Some(pick) = DeckPick::of_key(&form.commander).filter(|p| p.is_commander()) {
        state.commander = pick;
    }
    if OPPONENTS.contains(&form.opponents) {
        state.opponents = form.opponents;
    }
    if let Some(pick) =
        DeckPick::of_key(&form.opponent_deck).filter(|pick| !pick.shared() && !pick.is_commander())
    {
        state.opponent_deck = pick;
    }
    // The form the previous version showed is the level shown now. It is not saved:
    // the previous version saved the player's own level when they set it.
    let effort = form.effort.clamp(LEAST_EFFORT, 100);
    if effort != state.effort() {
        state.own_effort = Some(effort);
    }
    state.fair = form.fair;
    state.seed.clone_from(&form.seed);
}

/// Starts the game the form asks for, after asking to confirm when a game `going_on` would be
/// conceded first. Returns whether the screen changed.
fn start(
    state: &mut State,
    going_on: Option<SessionId>,
    context: &mut Context<'_, Command, Request>,
) -> bool {
    let Some(agent) = state.agent.clone() else {
        return false;
    };
    // Nothing shows the seed, so text that is not one deals from the clock.
    let seed = seed(&state.seed).unwrap_or(None);
    if let Some(session) = going_on {
        if state.confirming != Some(session) {
            state.confirming = Some(session);
            context.request(Request::ConfirmReplacement);
            return true;
        }
        context.command(Command::Concede(session));
    }
    let fair = state.fair;
    let request = match state.format {
        // The session seats the other Commander decks in the AI seats.
        FormatPick::Commander => StartRequest {
            mode: None,
            match_length: vellum_protocol::MatchLength::One,
            format: Some(COMMANDER_FORMAT.to_owned()),
            opponents: Some(state.opponents),
            agent,
            seed,
            fair,
            deck: state.commander.key().to_owned(),
            opponent_deck: None,
            work: Some(work(state.effort())),
            ante: false,
        },
        // Both players draw from the shared deck, so the opponent names no deck of their own.
        FormatPick::Dandan => StartRequest {
            mode: None,
            match_length: vellum_protocol::MatchLength::One,
            format: None,
            opponents: None,
            agent,
            seed,
            fair,
            deck: DeckPick::first_shared().key().to_owned(),
            opponent_deck: None,
            work: Some(work(state.effort())),
            ante: false,
        },
        FormatPick::Constructed => StartRequest {
            mode: None,
            match_length: vellum_protocol::MatchLength::One,
            format: None,
            opponents: None,
            agent,
            seed,
            fair,
            deck: state.deck.key().to_owned(),
            opponent_deck: Some(state.opponent_deck.key().to_owned()),
            work: Some(work(state.effort())),
            ante: false,
        },
    };
    context.command(Command::Start(request));
    state.confirming = None;
    state.open = None;
    if fair {
        // The game screen would show the previous game until the deal is judged.
        state.waiting = Waiting::Deal;
    } else {
        state.waiting = Waiting::Nothing;
        context.request(Request::EnterGame);
    }
    true
}

/// Whether `view` is of an engine game that goes on, which a new game concedes first: one
/// waiting on a player or playing through a step. A game that is over and a session that
/// stopped are not.
#[must_use]
pub fn in_progress(view: Option<&vellum_protocol::PlayerView>) -> bool {
    view.is_some_and(|view| {
        matches!(
            view.status,
            Status::Deciding { .. } | Status::Thinking | Status::WaitingForHuman | Status::Playing
        )
    })
}
