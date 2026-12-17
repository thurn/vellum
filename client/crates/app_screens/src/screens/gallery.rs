//! Browses the stories the host provides and reserves a pane for the selected scene, on the
//! menu's card.

mod menu;

use super::tools::Tool;
use kit_ui::widgets::FieldState;
use std::convert::Infallible;
use std::sync::Arc;

use game_table::words::Words;
use kit_base::geometry::Window;
use kit_scene::{Context, Feature};
use kit_ui::element::Element;

pub const SEARCH: &str = "story search";
pub const PREVIEW: &str = "Story preview";

pub struct GalleryScreen;

#[derive(Clone, Debug, PartialEq)]
pub struct Inputs {
    pub tool: Tool,
    pub compact: bool,
    pub search: FieldState,
    pub window: Window,
    /// Turns the screen's messages into text.
    pub words: Words,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Story {
    pub name: String,
    pub feature: Option<String>,
}

#[derive(Debug, Default)]
pub struct State {
    filter: String,
    stories: Arc<[Story]>,
    selected: Option<String>,
    details: Option<String>,
    timed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    Filter(String),
    Preview(String),
    Stories(Arc<[Story]>),
    Open(String),
    Details { text: String, timed: bool },
    Restart,
}

pub enum Request {
    Preview(String),
    Open(String),
    Restart,
}

impl Feature for GalleryScreen {
    const SOURCE: &'static str = file!();

    type State = State;
    type Message = Message;
    type Inputs<'a> = Inputs;
    type ViewKey = Inputs;
    type Command = Infallible;
    type Request = Request;

    fn update(
        state: &mut State,
        message: &Message,
        context: &mut Context<'_, Infallible, Request>,
    ) -> bool {
        match message {
            Message::Filter(text) => state.filter.clone_from(text),
            Message::Preview(name) => {
                if !state.stories.iter().any(|story| &story.name == name) {
                    return false;
                }
                state.selected = Some(name.clone());
                state.details = None;
                state.timed = false;
                context.request(Request::Preview(name.clone()));
            }
            Message::Stories(stories) => {
                state.stories = Arc::clone(stories);
                if state
                    .selected
                    .as_ref()
                    .is_some_and(|selected| stories.iter().any(|story| &story.name == selected))
                {
                    return true;
                }
                state.selected = stories
                    .iter()
                    .find(|story| story.name == "story/kit_ui/button-states")
                    .or_else(|| stories.first())
                    .map(|story| story.name.clone());
                state.details = None;
                state.timed = false;
                if let Some(name) = &state.selected {
                    context.request(Request::Open(name.clone()));
                }
            }
            Message::Open(name) if state.stories.iter().any(|story| &story.name == name) => {
                state.selected = Some(name.clone());
                context.request(Request::Open(name.clone()));
            }
            Message::Details { text, timed } => {
                state.details = Some(text.clone());
                state.timed = *timed;
            }
            Message::Restart => context.request(Request::Restart),
            Message::Open(_) => return false,
        }
        true
    }

    fn view_key(_: &State, inputs: &Inputs) -> Inputs {
        inputs.clone()
    }

    fn view(state: &State, input: Inputs) -> Element {
        let tool = input.tool;
        menu::view(state, input, tool)
    }
}
