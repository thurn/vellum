//! The native recording of a spec includes the intermediate picks a player sees
//! before a single confirmation sends several answers to the engine.

use vellum_engine::card::Purpose;
use vellum_session::ipc::FixtureMessage;
use vellum_session::prompt::{ButtonId, PromptView, ShapeBody};
use vellum_session::protocol::{Candidate, CastingName};
use vellum_session::script::{Mark, Subject};
use vellum_session::{GameUpdate, Status};

use super::describe::play_to_decision;
use super::{Moment, View};
use crate::Catalog;
use crate::fixture::clicks::{self, Written};

/// Record the same opening views as the live spec. For a range of modes or an
/// optional multi-card look, also record the first two presses and confirmation. For a
/// sacrifice that can take something behind another permanent, record that pick without its
/// confirmation, so that a replay rests on the selected strip.
/// The other seat sees only the actions its own session publishes.
pub fn recording(
    catalog: &'static Catalog,
    moment: &'static Moment,
    view: View,
) -> Result<Vec<FixtureMessage>, String> {
    let reached = play_to_decision(catalog, moment, view)?;
    let session = reached.update.session;
    let mut messages: Vec<_> = reached
        .earlier
        .into_iter()
        .map(|view| FixtureMessage::game_update(&GameUpdate { session, view }))
        .collect();
    messages.push(FixtureMessage::game_update(&reached.update));
    if view == View::Yours
        && let Status::Deciding { decision } = &reached.update.view.status
    {
        let attached = super::auto::sacrifices(&reached.update.view)
            .into_iter()
            .find(|object| object.attached_to.is_some());
        // Record opening the offer and choosing Reveal. This lets the client replay
        // both the question and the next decision without committing a hand card.
        let reveal = decision
            .candidates
            .iter()
            .enumerate()
            .find_map(|(i, candidate)| {
                if moment.title == "Ways to play"
                    && let Candidate::Cast {
                        slot,
                        casting_costs,
                        ..
                    } = &candidate.option
                    && casting_costs
                        .iter()
                        .any(|cost| cost.kind == CastingName::Reveal)
                {
                    Some((*slot, u16::try_from(i).ok()?))
                } else {
                    None
                }
            });
        let picks = if let Some((slot, index)) = reveal {
            vec![
                Written::On(Subject::Object { slot }),
                Written::Press(ButtonId::Option { index }),
            ]
        } else if let Some(object) = attached {
            vec![Written::On(Subject::Object { slot: object.slot })]
        } else {
            presses(&decision.prompt)
        };
        if !picks.is_empty() {
            clicks::play(
                &picks,
                &mut |request| reached.sessions.click(request).map_err(|e| e.to_string()),
                &reached.update,
                &mut || {
                    let (update, _) = reached
                        .received
                        .recv_timeout(std::time::Duration::from_secs(30))
                        .map_err(|e| e.to_string())??;
                    Ok(update)
                },
                &mut messages,
            )?;
        }
    }
    Ok(messages)
}

fn presses(prompt: &PromptView) -> Vec<Written> {
    let mut picks: Vec<_> = match &prompt.body {
        ShapeBody::Mode {
            selection: Some(selection),
            ..
        } if (selection.range || selection.budget.is_some())
            && selection.picked.iter().all(|&n| n == 0) =>
        {
            selection
                .options
                .iter()
                .filter_map(|o| o.candidate)
                .take(2)
                .map(|index| Written::Press(ButtonId::Option { index }))
                .collect()
        }
        ShapeBody::Pick {
            least: 0,
            most,
            picked,
            ..
        } if prompt.is(Purpose::Look) && *most > 1 && picked.is_empty() => prompt
            .marks
            .iter()
            .filter(|m| m.mark == Mark::Eligible)
            .take(2)
            .map(|m| Written::On(m.on))
            .collect(),
        _ => return Vec::new(),
    };
    if picks.len() == 2 {
        picks.push(Written::Press(ButtonId::Confirm));
    }
    picks
}
