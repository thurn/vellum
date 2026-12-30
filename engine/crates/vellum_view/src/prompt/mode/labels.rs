//! Choice buttons and the label assigned to an attacker.

use vellum_engine::card::Purpose;
use vellum_messages::Msg;
use vellum_protocol::prompt::{ModeSelection, PlaceName};

use super::super::held::labelled;
use super::{ButtonId, ButtonKind, Marked, Mode, Pile, PromptButton};
use crate::protocol::{Candidate, CandidateView, DecisionView, ObjectId};
use crate::script::{Mark, Subject};

/// What the button of a pile says: "Choose" under a pile that has a label of its own, and the
/// label itself for the piles "left" and "right".
pub(super) fn pile_button<'a>(
    piles: &[Pile],
    choose: &'a Msg,
    candidate: &'a CandidateView,
) -> &'a Msg {
    match piles.first() {
        Some(pile) if pile.place == Some(PlaceName::LeftPile) => &candidate.label,
        _ => choose,
    }
}

/// The choices that answer a mode, using the prompt's words for shared actions.
pub(super) fn mode_buttons(
    purpose: Purpose,
    decision: &DecisionView,
    selection: Option<&ModeSelection>,
    end: Option<&Candidate>,
    piles: &[Pile],
    first: Option<usize>,
    use_cast_label: bool,
) -> Vec<PromptButton> {
    let words = &decision.prompt.words;
    // A yes or no shown as a chooser names its answers by what they do, not "Yes" and "No",
    // and puts neither forward: the player weighs the counters against the tokens.
    // Nor is one of several additional costs put forward (`g_Oit-lEcs4` 12:05.5).
    let which_cost = matches!(purpose, Purpose::CostChoice | Purpose::MayPayEither);
    let answers = purpose.answers_are_modes();
    let answer = |index: u16| {
        (selection.iter().flat_map(|selection| &selection.options))
            .find(|option| answers && option.candidate == Some(index))
            .map(|option| &option.label)
    };
    decision
        .candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| Some(&candidate.option) != end)
        .map(|(i, candidate)| {
            let index = u16::try_from(i).expect("at most 64 candidates");
            let label = match &candidate.option {
                Candidate::Yes if purpose == Purpose::Madness => &words.yes,
                Candidate::No if purpose == Purpose::Madness => &words.no,
                Candidate::Pass if !words.decline.is_empty() => &words.decline,
                _ if purpose.chooses_pile() => pile_button(piles, &words.confirm, candidate),
                Candidate::Cast { .. } if use_cast_label => &words.confirm,
                _ => answer(index).unwrap_or(&candidate.label),
            };
            let mut button = labelled(
                ButtonId::Option { index },
                label.clone(),
                true,
                // Neither pile is put forward over the other (`QPaMM489gGE 1:01:24`).
                purpose.chooses_pile()
                    || (end.is_none() && !answers && !which_cost && first == Some(i)),
            );
            button.kind = match candidate.option {
                Candidate::Mulligan => ButtonKind::Mulligan,
                Candidate::FreeMulligan => ButtonKind::FreeMulligan,
                _ => ButtonKind::Other,
            };
            button
        })
        .collect()
}

impl Mode {
    /// This choice of a label for `attacker`, if it is one
    /// ([`vellum_engine::card::Prompt::labelled_attacker`]), which is marked as chosen.
    pub(in crate::prompt) fn labelling(self, attacker: Option<ObjectId>) -> Mode {
        let marked = attacker.map(|slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Selected,
        });
        Mode {
            counted: marked.or(self.counted),
            ..self
        }
    }
}
