//! A source of damage may have no card on the table to click when it left the zone
//! it was in, and what it became is a different object ([CR 400.7]): "An object that moves from one
//! zone to another becomes a new object with no memory of, or relation to, its previous existence."
//! The sources on the table are picked where they lie, as when none has left, and each other one
//! by a button.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007

use vellum_engine::Layout;
use vellum_engine::card::Purpose;

use super::sight::lie_in_sight;
use super::{ButtonId, Candidate, DecisionView, Objects, PromptButton, Subject, Table, labelled};

/// Keep table picks available even when some sources are in piles. A copy choice can
/// also offer a departed object by number.
pub(in crate::prompt) fn offered(purpose: Purpose, decision: &DecisionView) -> bool {
    purpose == Purpose::DamageSource
        || purpose == Purpose::Choose
            && (decision.candidates.iter()).any(|c| matches!(c.option, Candidate::Number { .. }))
}

impl Objects {
    /// The choice among the sources on the table, with a button for each that is not there.
    pub(super) fn sources<L: Layout>(table: &Table<'_, L>, decision: &DecisionView) -> Objects {
        let purpose = decision.prompt.purpose;
        let seen = |slot| lie_in_sight(table, purpose, &[slot]);
        let mut sources = Objects::on_table(table, purpose, decision);
        sources.tray.clear();
        (sources.eligible).retain(|on| !matches!(*on, Subject::Object { slot } if !seen(slot)));
        if purpose == Purpose::DamageSource {
            order_sources(table.view, &mut sources.eligible);
        }
        sources.elsewhere = (decision.candidates.iter().enumerate())
            .filter(|(_, c)| !matches!(c.option, Candidate::Object { slot } if seen(slot)))
            .map(|(i, c)| {
                let index = u16::try_from(i).expect("at most 64 candidates");
                labelled(ButtonId::Option { index }, c.label.clone(), true, false)
            })
            .collect::<Vec<PromptButton>>();
        sources
    }
}

/// The order of eligible marks is the order in which navigation visits the cards. An
/// ability's source, rather than the ability, can be chosen (see CR 609.7a).
fn order_sources(view: &vellum_protocol::PlayerView, eligible: &mut [Subject]) {
    use vellum_protocol::protocol::{Combat, Side, StackItem};

    let mut first = Vec::new();
    for item in view.stack.iter().rev() {
        let source = match item {
            StackItem::Spell { slot, .. } => super::object(&view.objects, *slot)
                .filter(|o| o.controller != Side::YOU)
                .map(|_| *slot),
            StackItem::Ability {
                source, controller, ..
            } if *controller != Side::YOU => *source,
            StackItem::Ability { .. } => None,
        };
        if let Some(slot) = source {
            first.push(Subject::Object { slot });
        }
    }
    for &slot in &view.battlefield {
        if let Some(o) = super::object(&view.objects, slot)
            && o.controller != Side::YOU
            && let Some(Combat::Attacking {
                planeswalker: None,
                player,
                target_departed,
                ..
            }) = &o.combat
            && *target_departed != Some(true)
            && player.is_none_or(|seat| seat == Side::YOU)
        {
            first.push(Subject::Object { slot });
        }
    }
    eligible.sort_by_key(|on| first.iter().position(|s| s == on).unwrap_or(usize::MAX));
}
