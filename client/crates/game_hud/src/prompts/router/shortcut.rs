//! What the player has chosen in the Propose Shortcut modal, which the prompt bar's "Shortcut"
//! button opens over a priority that offers shortcuts (`DecisionView::shortcuts`). The modal
//! is the client's own: the session sees nothing until "Propose" sends the selected offer with
//! its picks, count and opponent, and "Cancel" returns to the priority with nothing sent.

use vellum_protocol::ipc::{CancelProposalRequest, ProposeRequest, RespondRequest};
use vellum_protocol::protocol::{
    DecisionId, ProposalView, ShortcutOffer, ShortcutResponse, ShortcutRun,
};

use super::Router;

/// The choices in the open Propose Shortcut modal, over the priority `decision`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposing {
    pub decision: DecisionId,
    /// The selected offer, by its index in `DecisionView::shortcuts`.
    pub selected: usize,
    /// One alternative index for each of the selected offer's options.
    pub picks: Vec<u8>,
    /// How many iterations a `Times` offer runs, from 1 to its `max`.
    pub count: u32,
    /// The chosen opponent, by its index in the selected offer's `opponents`.
    pub opponent: u8,
    /// Whether the opponent dropdown's list is open.
    pub choosing_opponent: bool,
}

impl Proposing {
    /// The selected offer `selected` of `offers` with its defaults: each option's first
    /// alternative that works, the offer's default count and the first opponent.
    fn new(decision: DecisionId, offers: &[ShortcutOffer], selected: usize) -> Self {
        let offer = &offers[selected];
        let picks = (offer.options.iter())
            .map(|option| {
                let works = option.alternatives.iter().position(|alt| alt.works);
                u8::try_from(works.unwrap_or(0)).unwrap_or(0)
            })
            .collect();
        let count = match offer.outcome {
            ShortcutRun::Win => 0,
            ShortcutRun::Times { default, max } => default.clamp(1, max.max(1)),
        };
        Self {
            decision,
            selected,
            picks,
            count,
            opponent: 0,
            choosing_opponent: false,
        }
    }
}

/// The iteration in the responder modal's stepper, over the proposal `proposal` another player
/// made. [CR 733.2b]: a responder may "shorten it by naming a place where they will make a game
/// choice that's different than what's been proposed", and that place is this iteration.
///
/// [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Responding {
    pub proposal: u32,
    /// The iteration, counted from 1 up to the proposal's count.
    pub at: u32,
    /// Whether "Accept" or "Respond at" has sent the viewer's answer. A player answers a
    /// proposal once, so the modal takes no more presses until the session's next view closes
    /// it: a second press would send an answer to a proposal that is no longer open.
    pub answered: bool,
}

/// The most iterations the responder's stepper reaches for a loop that runs until someone wins.
pub const UNBOUNDED: u32 = 1_000_000;

/// A press in the Propose Shortcut modal, or on the bar's button that opens it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutMessage {
    /// The bar's "Shortcut" button: opens the modal with the first offer selected.
    Open,
    /// Selects the offer at this index of `DecisionView::shortcuts`.
    Select(u16),
    /// Picks the alternative `alternative` of the selected offer's option `option`.
    Pick { option: u8, alternative: u8 },
    /// Adds this many iterations to the count, which stays from 1 to the offer's `max`.
    Step(i32),
    /// Opens or closes the opponent dropdown's list.
    ToggleOpponents,
    /// Chooses the opponent at this index of the selected offer's `opponents`.
    Opponent(u8),
    /// Sends the selected offer with its picks, count and opponent.
    Propose,
    /// Closes the modal, returning to the priority with nothing sent.
    Cancel,
    /// The responder modal's "Accept": sends `ShortcutResponse::Accept`.
    Accept,
    /// The responder modal's "Respond at": sends `ShortcutResponse::RespondAt` the stepper's
    /// iteration.
    RespondAt,
    /// Adds this many to the responder modal's iteration, which stays from 1 to the count.
    Iteration(i32),
    /// The proposer's "Cancel" while the others answer: takes the proposal back.
    CancelProposal,
}

impl Router {
    /// The open Propose Shortcut modal's choices, while its priority is the open decision.
    #[must_use]
    pub fn proposing(&self) -> Option<&Proposing> {
        (self.proposing.as_ref()).filter(|proposing| Some(proposing.decision) == self.decision())
    }

    /// Takes a press in the Propose Shortcut modal, where `offers` are the open decision's
    /// shortcuts. Returns whether the modal changed, and the request "Propose" sends.
    pub fn shortcut(
        &mut self,
        message: ShortcutMessage,
        offers: &[ShortcutOffer],
    ) -> (bool, Option<ProposeRequest>) {
        let Some(decision) = self.decision().filter(|_| !offers.is_empty()) else {
            return (false, None);
        };
        if message == ShortcutMessage::Open {
            let opens = self.proposing().is_none() && self.decision_action.is_none();
            if opens {
                self.proposing = Some(Proposing::new(decision, offers, 0));
            }
            return (opens, None);
        }
        let Some(proposing) = self.proposing.as_mut().filter(|p| p.decision == decision) else {
            return (false, None);
        };
        let Some(offer) = offers.get(proposing.selected) else {
            self.proposing = None;
            return (true, None);
        };
        match message {
            ShortcutMessage::Open
            | ShortcutMessage::Accept
            | ShortcutMessage::RespondAt
            | ShortcutMessage::Iteration(_)
            | ShortcutMessage::CancelProposal => (false, None),
            ShortcutMessage::Select(index) => {
                let index = usize::from(index);
                let changes = index != proposing.selected && index < offers.len();
                if changes {
                    *proposing = Proposing::new(decision, offers, index);
                }
                (changes, None)
            }
            ShortcutMessage::Pick {
                option,
                alternative,
            } => {
                let works = (offer.options.get(usize::from(option)))
                    .and_then(|view| view.alternatives.get(usize::from(alternative)))
                    .is_some_and(|alt| alt.works);
                let pick = proposing.picks.get_mut(usize::from(option));
                match pick.filter(|pick| works && **pick != alternative) {
                    Some(pick) => {
                        *pick = alternative;
                        (true, None)
                    }
                    None => (false, None),
                }
            }
            ShortcutMessage::Step(by) => {
                let ShortcutRun::Times { max, .. } = offer.outcome else {
                    return (false, None);
                };
                let count =
                    (i64::from(proposing.count) + i64::from(by)).clamp(1, i64::from(max.max(1)));
                let count = u32::try_from(count).unwrap_or(1);
                let changes = count != proposing.count;
                proposing.count = count;
                (changes, None)
            }
            ShortcutMessage::ToggleOpponents => {
                proposing.choosing_opponent = !proposing.choosing_opponent;
                (true, None)
            }
            ShortcutMessage::Opponent(index) => {
                if usize::from(index) < offer.opponents.len() {
                    proposing.opponent = index;
                }
                proposing.choosing_opponent = false;
                (true, None)
            }
            ShortcutMessage::Cancel => {
                self.proposing = None;
                (true, None)
            }
            ShortcutMessage::Propose => {
                let request = ProposeRequest {
                    decision,
                    offer: offer.offer,
                    count: proposing.count,
                    picks: proposing.picks.clone(),
                    // The first opponent is the default, which the request leaves out.
                    opponent: (proposing.opponent > 0)
                        .then(|| {
                            offer
                                .opponents
                                .get(usize::from(proposing.opponent))
                                .copied()
                        })
                        .flatten(),
                };
                if self.begin_decision_action(decision).is_none() {
                    return (false, None);
                }
                self.proposing = None;
                (true, Some(request))
            }
        }
    }

    /// The responder modal's stepper, once the viewer has moved it.
    #[must_use]
    pub fn responding(&self) -> Option<Responding> {
        self.responding
    }

    /// The iteration the responder modal's stepper holds for `proposal`: 1 until stepped.
    #[must_use]
    pub fn responding_at(&self, proposal: u32) -> u32 {
        (self.responding)
            .filter(|responding| responding.proposal == proposal)
            .map_or(1, |responding| responding.at)
    }

    /// Whether the viewer has already sent an answer to `proposal`.
    fn answered(&self, proposal: u32) -> bool {
        (self.responding)
            .is_some_and(|responding| responding.proposal == proposal && responding.answered)
    }

    /// Takes a press in the responder modal for `proposal`, another player's shortcut. Returns
    /// whether the modal changed, and the answer "Accept" or "Respond at" sends.
    pub fn respond(
        &mut self,
        message: ShortcutMessage,
        proposal: &ProposalView,
    ) -> (bool, Option<RespondRequest>) {
        let at = self.responding_at(proposal.proposal);
        if self.answered(proposal.proposal) {
            return (false, None);
        }
        let mut answer = |response| {
            self.responding = Some(Responding {
                proposal: proposal.proposal,
                at,
                answered: true,
            });
            let request = RespondRequest {
                proposal: proposal.proposal,
                response,
            };
            (true, Some(request))
        };
        match message {
            ShortcutMessage::Accept => answer(ShortcutResponse::Accept),
            ShortcutMessage::RespondAt => answer(ShortcutResponse::RespondAt(at)),
            ShortcutMessage::Iteration(by) => {
                let max = proposal.count.unwrap_or(UNBOUNDED).max(1);
                let next = (i64::from(at) + i64::from(by)).clamp(1, i64::from(max));
                let next = u32::try_from(next).unwrap_or(1);
                self.responding = Some(Responding {
                    proposal: proposal.proposal,
                    at: next,
                    answered: false,
                });
                (next != at, None)
            }
            _ => (false, None),
        }
    }

    /// The request that takes `proposal` back, which the proposer's "Cancel" sends. `None`
    /// once it has been sent, until the session's next view: a second press would ask to take
    /// back a proposal that is no longer open.
    pub fn cancel_proposal(&mut self, proposal: &ProposalView) -> Option<CancelProposalRequest> {
        if self.withdrawn == Some(proposal.proposal) {
            return None;
        }
        self.withdrawn = Some(proposal.proposal);
        Some(CancelProposalRequest {
            proposal: proposal.proposal,
        })
    }
}
