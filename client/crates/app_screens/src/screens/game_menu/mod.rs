//! The game menu: the card that the gear (desktop) and the Menu button (phone) open over a game.
//! It lists the game's actions, Return to Game, Settings, Choose for me, Log, Report bug and
//! Concede, and asks once before conceding.

mod view;

pub use view::NAME;

use game_table::table::Window;
use game_table::words::Words;
use kit_scene::{Context, Feature};
use kit_ui::element::Element;

pub struct GameMenu;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Whether the card asks whether to concede in place of its list of actions.
    pub confirm_concede: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    Open,
    Close,
    /// Opens Settings over the game.
    Settings,
    /// Has the AI answer the viewer's open decision ("Choose for me").
    Delegate,
    ShowLog,
    ReportBug,
    /// Asks whether to concede.
    Concede,
    /// The question's accepting answer: concedes the game.
    ConfirmConcede,
    /// The question's safe answer: returns to the list of actions.
    Back,
    /// Escape or the controller's cancel: closes the question first, then the card.
    Cancel,
    /// Puts the question away when navigation replaces or closes the card.
    Reset,
}

pub enum Command {
    Concede,
    Delegate,
}

pub enum Request {
    Open,
    Close,
    Settings,
    ReportBug,
    /// The card changed between its list and the question, so focus starts again at its first
    /// control: the question's safe answer, or Return to Game.
    FocusFirst,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Inputs {
    pub window: Window,
    pub words: Words,
    /// Whether the window is compact, where the card also holds the log and the bug report.
    pub compact: bool,
    pub game_over: bool,
    /// Whether the viewer has a decision open at a table with an engine, so that the AI can
    /// answer it for them.
    pub can_delegate: bool,
    /// The first seven characters of the commit the app was built from, if the host knows it.
    pub commit: Option<&'static str>,
}

impl Feature for GameMenu {
    const SOURCE: &'static str = file!();

    type State = State;
    type Message = Message;
    type Inputs<'a> = Inputs;
    type ViewKey = (Inputs, State);
    type Command = Command;
    type Request = Request;

    fn update(
        state: &mut State,
        message: &Message,
        context: &mut Context<'_, Command, Request>,
    ) -> bool {
        match message {
            Message::Open => context.request(Request::Open),
            Message::Settings => context.request(Request::Settings),
            Message::Delegate => {
                context.request(Request::Close);
                context.command(Command::Delegate);
            }
            Message::ShowLog => context.send(game_hud::hud::log::GameLog::action(
                game_hud::hud::log::Message::Toggle,
            )),
            Message::ReportBug => context.request(Request::ReportBug),
            Message::Concede if !state.confirm_concede => {
                state.confirm_concede = true;
                context.request(Request::FocusFirst);
                return true;
            }
            Message::ConfirmConcede => {
                context.request(Request::Close);
                context.command(Command::Concede);
            }
            Message::Back | Message::Cancel if state.confirm_concede => {
                state.confirm_concede = false;
                context.request(Request::FocusFirst);
                return true;
            }
            Message::Reset => return std::mem::take(&mut state.confirm_concede),
            Message::Close | Message::Cancel => context.request(Request::Close),
            Message::Concede | Message::Back => {}
        }
        false
    }

    fn view_key(state: &State, inputs: &Inputs) -> (Inputs, State) {
        (inputs.clone(), *state)
    }

    fn view(state: &State, inputs: Inputs) -> Element {
        view::view(*state, &inputs)
    }
}
