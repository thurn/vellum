//! A public top card that goes straight into its owner's hand with the other players' draws.
//! The rules remember the revealed face. Keep it off the opposing hand fan until a later
//! reveal, a new move or a decision that actually shows that hand.

use vellum_protocol::protocol::{ObjectId, ObjectView, PlayerView, Side, Status, Why, ZoneName};
use vellum_protocol::script::{Act, Fact, Script, Step};

/// Only the next move of this card can take it from the reveal. A later draw after a
/// shuffle or a zone change has no connection to the earlier face.
pub(super) fn drawn(script: &Script, beat: usize, step: &Step) -> bool {
    let Act::Showcase { object } = &step.act else {
        return false;
    };
    if object.zone != ZoneName::Library
        || !script.beats[beat].iter().any(|other| {
            other.cause == step.cause
                && matches!(&other.act, Act::Showcase { object: card }
            if card.zone == ZoneName::Library && card.owner != object.owner)
        })
    {
        return false;
    }
    script.beats[beat + 1..].iter().flatten()
        .find(|next| match &next.act {
            Act::Set { fact: Fact::ShuffledLibrary { cards, .. } } => cards.iter().any(|card| card.slot == object.slot),
            act => act.object().is_some_and(|card| card.slot == object.slot),
        })
        .is_some_and(|next| matches!(&next.act, Act::Fly { from: ZoneName::Library, why: Why::Draw, object: card, .. }
            if card.zone == ZoneName::Hand && card.owner == object.owner))
}

fn back(card: &mut ObjectView) {
    card.name = None;
    card.other_face = None;
    card.printing = None;
    card.doors = None;
}

pub(super) fn arrange(view: &mut PlayerView, hidden: &mut Vec<ObjectId>) {
    if let Some(script) = &mut view.script {
        if script.reset.is_some() {
            hidden.clear();
        }
        // The relay lays out the same script again as it begins. Give the pause to
        // the first step after the reveals so both layouts agree on the time of the draws.
        let mut number = 0;
        let mut holding = false;
        for i in 0..script.beats.len() {
            for j in 0..script.beats[i].len() {
                let step = &script.beats[i][j];
                if holding && !matches!(step.act, Act::Showcase { .. }) {
                    if let Some(timing) = script.timing.get_mut(number) {
                        timing.delay += 1_600.0;
                    }
                    holding = false;
                }
                number += 1;
                if let Act::Showcase { object } = &step.act {
                    hidden.retain(|&slot| slot != object.slot);
                    if drawn(script, i, step) {
                        holding = true;
                        if object.owner != Side::YOU {
                            hidden.push(object.slot);
                        }
                    }
                } else if !hidden.is_empty()
                    && let Some(card) = step.act.object()
                    && hidden.contains(&card.slot)
                {
                    if matches!(
                        step.act,
                        Act::Fly {
                            from: ZoneName::Library,
                            why: Why::Draw,
                            ..
                        }
                    ) {
                        if let Act::Fly { object, .. } = &mut script.beats[i][j].act {
                            back(object);
                        }
                    } else {
                        hidden.retain(|&slot| slot != card.slot);
                    }
                }
            }
        }
    }
    hidden.retain(|&slot| {
        let Some(card) = view.objects.iter_mut().find(|o| o.slot == slot) else {
            return false;
        };
        if card.zone != ZoneName::Hand || card.owner == Side::YOU || card.playable_from_their_hand {
            return false;
        }
        if let Status::Deciding { decision } = &view.status
            && decision
                .prompt
                .from
                .is_some_and(|from| from.player == card.owner && from.zone == ZoneName::Hand)
        {
            return false;
        }
        back(card);
        true
    });
}
