//! A prompt answered by the decision's candidates, with no shape state.

mod view;

use std::convert::Infallible;

use kit_scene::{Context, Feature};
use kit_ui::element::Element;
use vellum_protocol::prompt::{ButtonId, Click};
use vellum_protocol::protocol::CandidateIndex;

use super::feature::{self, Command, Details, Inputs};
use super::{Shown, Span, Steps, begin_spans, end_spans, mark_spans};

pub(super) use view::{CandidateButton, bar_buttons, bar_details, on_stack};

/// Actions routed to an unheld (`ShapeBody::Candidates`) prompt feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    Choose(CandidateIndex),
    Cancel,
}

/// The controls and presentation for an unheld (`ShapeBody::Candidates`) prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidates;

impl Candidates {
    #[must_use]
    pub const fn choose(index: CandidateIndex) -> Message {
        Message::Choose(index)
    }

    #[must_use]
    pub const fn cancel() -> Message {
        Message::Cancel
    }

    /// Draws the marks the client gave the targets on the stack (`Router::mark_stack_targets`).
    pub(super) fn own(shown: Option<Shown>, was: Option<Shown>, steps: &mut Steps) {
        end_spans(spans, shown, was, steps);
        begin_spans(spans, shown, was, steps);
    }
}

fn spans(prompt: Option<Shown<'_>>) -> impl Iterator<Item = Span> + '_ {
    prompt
        .into_iter()
        .flat_map(|shown| mark_spans(shown.prompt))
}

impl Feature for Candidates {
    const SOURCE: &'static str = file!();

    type State = ();
    type Message = Message;
    type Inputs<'a> = Inputs<'a>;
    type ViewKey = feature::ViewKey;
    type Command = Command;
    type Request = Infallible;

    fn update(
        (): &mut (),
        message: &Message,
        context: &mut Context<'_, Command, Self::Request>,
    ) -> bool {
        context.command(match *message {
            Message::Choose(index) => Command::Choose(index),
            Message::Cancel => Command::Click(Click::Button {
                button: ButtonId::Cancel,
            }),
        });
        false
    }

    fn view_key((): &(), inputs: &Inputs<'_>) -> Self::ViewKey {
        Self::ViewKey::new(inputs, Details::None)
    }

    fn view((): &(), inputs: Inputs<'_>) -> Element {
        let prompt = inputs
            .hud
            .prompt
            .expect("only the open prompt's shape is mounted");
        let bar = inputs
            .bar
            .expect("the bar is drawn before the shape")
            .clone();
        view::view(prompt, &inputs.hud, bar)
    }
}
