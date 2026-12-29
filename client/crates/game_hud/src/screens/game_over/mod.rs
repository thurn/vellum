//! The result and the control that puts it aside to show the battlefield.

mod editor;
pub mod fx;
mod sideboard;
mod view;

pub use sideboard::{Pile, SideboardDraft};

use game_table::faces::FaceList;
use game_table::profiles::Profile;
use game_table::table::Window;
use game_table::words::Words;
use kit_base::data::Card;
use kit_base::data::profiles::ResultLayout;
use kit_base::data::profiles::SlotName;
use kit_scene::{Context, Feature};
use kit_ui::element::Element;
use kit_ui::input::{FaceId, Rect};
use kit_ui::widgets::screen::ScreenColumn;
use vellum_protocol::ipc::SubmitSideboardRequest;
use vellum_protocol::match_play::{MatchPhase, MatchView, MatchWins, SideboardReply};
use vellum_protocol::protocol::{AbilityClass, OutcomeView, PlayerView, Status, TransferView};

pub struct GameOver;

#[derive(Debug, Default)]
pub struct State {
    aside: bool,
    preview: Option<CardPreview>,
    /// Whether a human who has left a game of more than two chose to keep watching it.
    watching: bool,
    sideboard: Option<SideboardDraft>,
}

impl State {
    #[must_use]
    pub fn sideboard(&self) -> Option<&SideboardDraft> {
        self.sideboard.as_ref()
    }

    /// Whether the result is put aside to show the battlefield.
    #[must_use]
    pub fn aside(&self) -> bool {
        self.aside
    }
}

/// A card being read in place or carried to the other pile.
#[derive(Clone, Debug, PartialEq)]
pub struct CardPreview {
    pub name: String,
    pub drag: Option<(glam::Vec2, Pile)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Shown(bool),
    Preview(Option<CardPreview>),
    NewGame,
    /// "Keep watching": back to the table of a game that goes on without the viewer.
    Watch,
    /// "Leave": ends the session of a game the viewer has already left.
    Leave,
    /// Refreshes the private editor from the current match view.
    Match(Box<MatchView>),
    /// Both a successful drop and activation move one copy from its current pile.
    MoveCopy {
        name: String,
        from: Pile,
    },
    ChooseBasic {
        name: String,
        add: bool,
    },
    Done,
    Submission(SideboardReply),
    Reset,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Concede again: the second concession of a player who has left ends the session.
    Leave,
    SubmitSideboard(SubmitSideboardRequest),
}

pub struct OpenStart;

#[derive(Clone, Debug, PartialEq)]
pub struct Inputs {
    window: Window,
    area: Rect,
    dock: Rect,
    column: Option<ScreenColumn>,
    layout: ResultLayout,
    card: Card,
    outcome: Option<OutcomeView>,
    /// The cards whose owner the game changed, empty while it goes on.
    settlement: Vec<TransferView>,
    editor: Option<editor::Editor>,
    match_score: Option<MatchWins>,
    match_finished: bool,
    result_intro: bool,
    /// The viewer has left a game of more than two that goes on, and has not yet chosen to keep
    /// watching it (no result is shown yet).
    left: bool,
    culprit: Option<FaceId>,
    /// Turns the messages of the result into text.
    words: Speech,
}

/// The formatter, which is the same for every view of one client, so that two views are equal
/// whatever it is.
#[derive(Clone, Debug)]
struct Speech(Words);

impl PartialEq for Speech {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Inputs {
    /// A stopped game has a result screen without an outcome. An ongoing game
    /// has no result screen.
    #[must_use]
    pub fn new(
        profile: Profile<'_>,
        view: Option<&PlayerView>,
        faces: &FaceList,
        words: &Words,
        room: &crate::hud::waiting::Room,
        result_intro: bool,
    ) -> Option<Self> {
        let view = view?;
        let left = view.players.you().left.is_some();
        let outcome = match &view.status {
            Status::Over { outcome } => Some(
                view.match_view
                    .as_ref()
                    .filter(|game| game.phase != MatchPhase::Playing)
                    .and_then(|game| game.last_result.as_ref())
                    .unwrap_or(outcome),
            ),
            Status::Stopped => None,
            // A game of more than two goes on after the viewer has left it.
            _ if left => None,
            _ => return None,
        };
        let left = left && !matches!(view.status, Status::Over { .. } | Status::Stopped);
        let culprit = outcome.and_then(|outcome| match outcome {
            OutcomeView::Win { by: Some(by), .. } => {
                let plate = by.ability.and_then(|ability| {
                    let triggered = match ability.kind {
                        AbilityClass::Triggered => true,
                        AbilityClass::Activated => false,
                        AbilityClass::Static => return None,
                    };
                    // The culprit names a card, not an object, so it shows the card's ordinary
                    // printing.
                    faces.plate(&by.name, None, triggered, ability.nth)
                });
                plate.or_else(|| faces.find(&by.name))
            }
            _ => None,
        });
        Some(Self {
            window: profile.window(),
            area: profile.slot(SlotName::Result)?.rect,
            dock: profile.slot(SlotName::ResultDock)?.rect,
            column: profile.screen_column(),
            layout: profile.data().hud.result,
            card: profile.card(),
            outcome: outcome.cloned(),
            settlement: view.settlement.clone(),
            editor: view
                .match_view
                .as_ref()
                .filter(|_| outcome.is_some())
                .and_then(|m| editor::Editor::new(m, faces, words, room)),
            match_score: view.match_view.as_ref().map(|game| game.wins),
            match_finished: view.match_view.as_ref().is_some_and(|game| {
                game.phase == MatchPhase::Finished && matches!(view.status, Status::Over { .. })
            }),
            result_intro,
            left,
            culprit,
            words: Speech(words.clone()),
        })
    }
}

impl Feature for GameOver {
    const SOURCE: &'static str = file!();

    type State = State;
    type Message = Message;
    type Inputs<'a> = Inputs;
    type ViewKey = Inputs;
    type Command = Command;
    type Request = OpenStart;

    fn update(
        state: &mut State,
        message: &Message,
        context: &mut Context<'_, Self::Command, OpenStart>,
    ) -> bool {
        match message {
            Message::Preview(preview) => {
                if state.preview == *preview {
                    return false;
                }
                state.preview.clone_from(preview);
                true
            }
            Message::Shown(shown) => {
                state.preview = None;
                state.aside = !shown;
                true
            }
            Message::NewGame => {
                context.request(OpenStart);
                false
            }
            Message::Watch => {
                state.watching = true;
                true
            }
            Message::Leave => {
                context.command(Command::Leave);
                context.request(OpenStart);
                false
            }
            Message::Match(view) => {
                let changed = SideboardDraft::refresh(&mut state.sideboard, view);
                if changed {
                    state.preview = None;
                }
                changed
            }
            Message::MoveCopy { name, from } => state
                .sideboard
                .as_mut()
                .is_some_and(|draft| draft.move_copy(name, *from)),
            Message::ChooseBasic { name, add } => state
                .sideboard
                .as_mut()
                .is_some_and(|draft| draft.choose_basic(name, *add)),
            Message::Done => {
                let Some(draft) = &mut state.sideboard else {
                    return false;
                };
                let Some(request) = draft.submission() else {
                    return false;
                };
                context.command(Command::SubmitSideboard(request));
                draft.begin_submission();
                true
            }
            Message::Submission(reply) => state
                .sideboard
                .as_mut()
                .is_some_and(|draft| draft.receive_submission(reply)),
            Message::Reset => {
                state.preview = None;
                state.watching = false;
                let had_draft = state.sideboard.take().is_some();
                std::mem::take(&mut state.aside) || had_draft
            }
        }
    }

    fn view_key(_: &State, inputs: &Inputs) -> Inputs {
        inputs.clone()
    }

    fn view(state: &State, inputs: Inputs) -> Element {
        view::game_over(state, &inputs)
    }
}
