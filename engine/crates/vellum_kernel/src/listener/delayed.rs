//! Which delayed triggered abilities the engine can match to an event.
//!
//! Implements: none. Checks whether the engine supports the trigger of a delayed ability.

use super::{Unmatched, raised};
use crate::event::EventKind;
use vellum_card::{Subject, Trigger, TriggerEvent};

/// Where a delayed trigger whose event is of `kind` waits: in the state (`None`), for a step's
/// beginning or its source's leaving, which their own paths match, or for another event, which
/// is offered to the delayed-trigger store as it happens (`vellum_rules`' `trigger`).
#[allow(clippy::too_many_lines, reason = "every kind of event is listed")]
pub(super) fn delayed(trigger: &Trigger, kind: EventKind) -> Result<Option<EventKind>, Unmatched> {
    let once = trigger.until.is_none();
    let carried = matches!(trigger.subject, Subject::Carried(_));
    match kind {
        // The next such step, or with a stated duration each one until then: "at the beginning of
        // each combat this turn".
        EventKind::Step if !matches!(trigger.event, TriggerEvent::FirstStep(_)) => Ok(None),
        // "When it dies" or "Whenever you play a land or cast a spell this way", of the
        // objects the delayed ability carries.
        EventKind::Dies | EventKind::Leaves | EventKind::Played if carried => Ok(None),
        // "When you lose control of that Equipment this turn": the delayed-trigger store
        // compares the permanent with the one the ability carries.
        EventKind::ControlChanged if once && carried => Ok(None),
        // "When this creature becomes untapped or you lose control of this creature": the store
        // compares the permanent with the ability's own source.
        EventKind::Untapped | EventKind::ControlChanged if trigger.waits_on_its_source() => {
            Ok(None)
        }
        // "When this creature leaves the battlefield this turn" too, which ends with the turn
        // (see CR 603.7b).
        EventKind::Leaves
            if (once || matches!(trigger.until, Some(vellum_card::Duration::EndOfTurn)))
                && trigger.event == TriggerEvent::Leaves
                && matches!(trigger.subject, Subject::This) =>
        {
            Ok(None)
        }
        // "Whenever a creature dies this turn": offered each permanent as it leaves, before it
        // moves (see CR 603.10a). "Whenever a card is put into an opponent's graveyard from anywhere
        // this turn": offered each card once it has arrived. "One or more" are matched together
        // elsewhere.
        EventKind::Dies
        | EventKind::Leaves
        | EventKind::PutIntoGraveyard
        | EventKind::DiscardedByOpponent
            if !once && raised::watches_each_departure(trigger, kind) =>
        {
            Ok(None)
        }
        // "Whenever a spell or ability an opponent controls causes you to discard cards this turn".
        EventKind::DiscardBatch if !once && matches!(trigger.subject, Subject::A(_)) => Ok(None),
        // "Until your next turn, whenever a creature deals combat damage to [this]": offered each
        // source's damage on its own.
        EventKind::DealtDamage if !once && raised::damages_its_source(trigger) => Ok(None),
        // "Until your next turn, whenever either of those creatures deals combat damage": offered
        // what each source dealt in all, once the damage is dealt.
        EventKind::DealtTotal if !once && carried => Ok(None),
        // "Whenever a creature attacks and isn't blocked this combat", "whenever this creature
        // blocks or becomes blocked by a creature this combat", and "this turn, when [that
        // creature] attacks and isn't blocked": offered each blocking pair and each unblocked
        // attacker. The delayed-trigger store compares the source and the carried object.
        EventKind::Blocked
            if !once
                && !trigger.batched
                && (matches!(trigger.subject, Subject::This | Subject::A(_))
                    || watches_one_unblocked(trigger)) =>
        {
            Ok(None)
        }
        // "When that creature becomes blocked this turn", once, of the creature the delayed
        // ability carries.
        EventKind::Blocked if watches_one_blocked(trigger) => Ok(None),
        // Other events are offered to the delayed-trigger store as they happen, matched as a
        // permanent's ability is but with no source permanent to name ("this").
        EventKind::Enters
        | EventKind::Attack
        | EventKind::Block
        | EventKind::Damage
        | EventKind::Tokens
        | EventKind::Cast
        | EventKind::Discard
        | EventKind::Draw
        | EventKind::Targeted
        | EventKind::TurnedFaceUp
        | EventKind::DesignationTaken
        | EventKind::CombatDamageBatch
        | EventKind::Acted
        | EventKind::DealtDamage
        | EventKind::LifeGained
        | EventKind::Tapped
            if !matches!(trigger.subject, Subject::This | Subject::AttachedTo)
                && !raised::counts_each_source(trigger) =>
        {
            Ok(None)
        }
        EventKind::PlayerLost
            if matches!(
                trigger.until,
                Some(vellum_card::Duration::WhilePlayerHas(_))
            ) =>
        {
            Ok(None)
        }
        EventKind::Enters
        | EventKind::Attack
        | EventKind::Block
        | EventKind::Damage
        | EventKind::Tokens
        | EventKind::Cast
        | EventKind::Discard
        | EventKind::Draw
        | EventKind::Targeted
        | EventKind::TurnedFaceUp
        | EventKind::DesignationTaken
        | EventKind::CombatDamageBatch
        | EventKind::Step
        | EventKind::Leaves
        | EventKind::Dies
        | EventKind::State
        | EventKind::Mutated
        | EventKind::Chapter
        | EventKind::ClassLevel
        | EventKind::BecomesMonstrous
        | EventKind::BecomesPlotted
        | EventKind::DiscardedByOpponent
        | EventKind::FinalSagaChapter
        | EventKind::PhasesIn
        | EventKind::BecomesRenowned
        | EventKind::Fights
        | EventKind::DestroyedByOpponent
        | EventKind::PutIntoLibrary
        | EventKind::PutIntoGraveyard
        | EventKind::LeavesGraveyard
        | EventKind::PutIntoExile
        | EventKind::Blocked
        | EventKind::CountersRemoved
        | EventKind::DealtDamage
        | EventKind::Tapped
        | EventKind::Untapped
        | EventKind::LifeGained
        | EventKind::LifeLost
        | EventKind::LifeLostExactly
        | EventKind::PlayerLost
        | EventKind::Sacrificed
        | EventKind::Cycled
        | EventKind::CountersPut
        | EventKind::Crime
        | EventKind::SpellCopied
        | EventKind::Transformed
        | EventKind::DoorUnlocked
        | EventKind::RingTempted
        | EventKind::DieRolled
        | EventKind::FlipWon
        | EventKind::Acted
        | EventKind::TappedForMana
        | EventKind::ManaAbilityResolved
        | EventKind::DealtTotal
        | EventKind::DiscardBatch
        | EventKind::ControlChanged
        | EventKind::BecomesAttached
        | EventKind::BecomesUnattached
        | EventKind::TappedTogether
        | EventKind::ExcessDamage
        | EventKind::UntappedInStep
        | EventKind::Played
        | EventKind::ExiledToCraft
        | EventKind::PlayerCounters => Err(Unmatched::Delayed),
    }
}

/// Whether `trigger` is "when [that creature] attacks and isn't blocked", of the creature a delayed
/// ability carries.
pub(super) const fn watches_one_unblocked(trigger: &Trigger) -> bool {
    matches!(trigger.event, TriggerEvent::AttacksAndIsntBlocked)
        && matches!(trigger.subject, Subject::Carried(_))
}

/// Whether `trigger` is "when [that creature] becomes blocked this turn", of the creature a delayed
/// ability carries.
pub(super) const fn watches_one_blocked(trigger: &Trigger) -> bool {
    trigger.delayed
        && trigger.this_turn
        && !trigger.batched
        && matches!(trigger.event, TriggerEvent::BecomesBlocked { by: None })
        && matches!(trigger.subject, Subject::Carried(_))
}
