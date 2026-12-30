//! What a decision shows: the cards its prompt shows, and what the opponent sees of the cards
//! it has its player look through.

use vellum_engine::card::{Purpose, Shape};
use vellum_engine::layout::Queue;
use vellum_engine::{Candidates, Decision, Layout, Observation, Opt, Zone};

use super::{CardHandling, side};

/// The first of the cards `d`'s prompt shows: a card of its object set, or else an object it
/// offers. The cards shown share an owner and a zone, so the first in candidate order says
/// whose they are and where they lie.
pub fn shown<L: Layout>(obs: Observation<'_, L>, d: &Decision<L>) -> Option<L::Slot> {
    // For a copy choice or the choice of what an Aura or Equipment is attached to, the object
    // set names the entering card. The cards to show are the candidates.
    let is_in_hand = |slot| obs.object(slot).zone() == Zone::Hand;
    let names_the_card = matches!(
        d.prompt.purpose,
        Purpose::EnterAsCopy | Purpose::Enchant | Purpose::AttachTo
    )
    // So it does for a card of a revealed hand that a permanent names as it enters.
    || d.prompt.purpose == Purpose::Choose
        && d.object_candidates().next().is_some_and(is_in_hand)
        && !d.about.any(is_in_hand);
    let about = (!names_the_card)
        .then(|| d.about.min(|slot| slot))
        .flatten();
    about.or_else(|| match &d.candidates {
        Candidates::Objects(_) => d.object_candidates().next(),
        Candidates::Options(opts) => opts.iter().find_map(|&o| match o {
            Opt::Object(slot) => Some(slot),
            _ => None,
        }),
        Candidates::Catalog(_) | Candidates::NumberRange(_) => None,
    })
}

/// What the opponent sees of the cards `d`'s prompt has its player look through: the hand or
/// the library its object set lies in, or else its candidates, and how much of it.
pub(super) fn card_handling<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<CardHandling> {
    // A yes or no, or a mode, about a card shows the opponent nothing more than the table
    // does: the card is revealed (an explore's) or being played (a land that may cost life, a
    // card offered to cast). The two that are looks at hidden cards do.
    if matches!(d.prompt.shape(), Shape::YesNo | Shape::Mode)
        && !matches!(d.prompt.purpose, Purpose::Fateseal | Purpose::Mulligan)
    {
        return None;
    }
    // Which zones contain a legal attachment belongs to the player making the choice.
    if d.prompt.purpose == Purpose::ChooseAttachment {
        return None;
    }
    let card = obs.object(shown(obs, d)?);
    // A shared library is no player's: the side named is the player who looks.
    let player = card.owner().unwrap_or(d.decider);
    match card.zone() {
        Zone::Library => {
            // The top cards the prompt counts, or the whole library.
            let size = obs.library(player).len();
            let count = (d.prompt.count > 0)
                .then(|| d.prompt.count.min(u16::try_from(size).unwrap_or(u16::MAX)));
            Some(CardHandling::Library {
                side: side(obs, player),
                count,
                scry: matches!(d.prompt.purpose, Purpose::Scry | Purpose::Surveil).then_some(true),
            })
        }
        // A choice from the viewer's hand belongs to the other player. The viewer keeps
        // their hand on the table while the decision is open.
        Zone::Hand if player == d.decider => Some(CardHandling::Hand {
            side: side(obs, player),
        }),
        _ => None,
    }
}
