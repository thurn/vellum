//! Buttons for an unheld (`ShapeBody::Candidates`) prompt, drawn in the prompt bar.

use vellum_protocol::PlayerView;
use vellum_protocol::prompt::{PromptView, Purpose, ShapeBody};
use vellum_protocol::protocol::{
    Candidate, CandidateIndex, CandidateView, DecisionView, Status, ZoneName,
};

use super::Message;
use crate::hud::HudIn;

pub(super) use crate::prompts::feature::bar_only as view;

/// One button drawn in the prompt bar for an unheld (`ShapeBody::Candidates`) decision.
pub(in crate::prompts) struct CandidateButton {
    pub label: String,
    pub primary: bool,
    pub message: Message,
}

fn unheld_decision<'a>(prompt: &PromptView, input: &'a HudIn<'_>) -> Option<&'a DecisionView> {
    if prompt.body != ShapeBody::Candidates || !prompt.buttons.is_empty() {
        return None;
    }
    let Status::Deciding { decision } = &input.view?.status else {
        return None;
    };
    (!decision.candidates.is_empty()).then_some(decision)
}

/// Whether the player answers with `candidate` by pressing it on the stack: a spell or an
/// ability there that `prompt` may target, or that the player copies next. Every other candidate
/// has a button in the bar.
pub(in crate::prompts) fn on_stack(
    prompt: &PromptView,
    candidate: &CandidateView,
    view: &PlayerView,
) -> bool {
    matches!(
        prompt.purpose,
        Purpose::Target
            | Purpose::Retarget
            | Purpose::ChangeTarget
            | Purpose::CopyOrder
            | Purpose::Choose
    ) && match candidate.option {
        Candidate::Ability { .. } => true,
        Candidate::Object { slot } => (view.objects.iter())
            .any(|object| object.slot == slot && object.zone == ZoneName::Stack),
        _ => false,
    }
}

/// The candidates of `decision` that have a button in the bar, each with its index.
fn listed<'a>(
    prompt: &'a PromptView,
    decision: &'a DecisionView,
    view: &'a PlayerView,
) -> impl Iterator<Item = (usize, &'a CandidateView)> {
    (decision.candidates.iter().enumerate())
        .filter(move |(_, candidate)| !on_stack(prompt, candidate, view))
}

/// Candidate labels and whether Cancel is offered, for `PromptBar`'s view key.
pub(in crate::prompts) fn bar_details(input: &HudIn<'_>) -> (Vec<String>, bool) {
    let Some(prompt) = input.prompt else {
        return (Vec::new(), false);
    };
    let Some((decision, view)) = unheld_decision(prompt, input).zip(input.view) else {
        return (Vec::new(), false);
    };
    let labels = listed(prompt, decision, view)
        .map(|(_, candidate)| input.words.format(&candidate.label))
        .collect();
    (labels, decision.cancellable)
}

/// The buttons the prompt bar draws for an unheld (`ShapeBody::Candidates`) decision:
/// the first candidate (the engine's default payment plan) is primary, any remaining
/// candidates follow as secondary buttons, and Cancel is added when `decision.cancellable`.
/// A target on the stack has no button, because the player presses its card (`on_stack`).
pub(in crate::prompts) fn bar_buttons(
    prompt: &PromptView,
    input: &HudIn<'_>,
) -> Option<Vec<CandidateButton>> {
    let decision = unheld_decision(prompt, input)?;
    let view = input.view?;
    let mut out = Vec::with_capacity(decision.candidates.len() + usize::from(decision.cancellable));
    for (index, candidate) in listed(prompt, decision, view) {
        let Ok(index) = u16::try_from(index) else {
            break;
        };
        out.push(CandidateButton {
            label: input.words.format(&candidate.label),
            primary: index == 0,
            message: Message::Choose(CandidateIndex(index)),
        });
    }
    if decision.cancellable {
        let label = input.words.format(&prompt.words.cancel);
        out.push(CandidateButton {
            label: if label.is_empty() {
                "Cancel".to_owned()
            } else {
                label
            },
            primary: false,
            message: Message::Cancel,
        });
    }
    Some(out)
}
