//! Which triggered abilities the engine matches when another object grants them to a permanent.
//!
//! Implements: none. Says what the rules find among the abilities a permanent has.

use vellum_card::{Ability, Subject, ZoneSet};

use super::listens_to;
use crate::event::EventKind;

/// The kind of event a triggered ability that another object grants to a permanent listens
/// to, if the engine matches it as a granted one (`vellum_rules`' `trigger`): one that works on
/// the battlefield and listens to an event matched against each permanent as the event happens
/// (see [CR 603.2]): "Whenever a game event or game state matches a triggered ability's trigger
/// event, that ability automatically triggers." Every matcher of such an event walks the rows
/// of the table of grants as well as the faces' own abilities (`vellum_rules`' `visit_kind`),
/// so an ability that an object gains (see [CR 113.2c]): "An object may also be granted
/// additional abilities by a spell or ability.") triggers as a printed one does.
///
/// A trigger that looks back in time, "dies", "leaves the battlefield" or "is sacrificed", is
/// matched against the permanents of the event just before they leave (see [CR 603.10a]),
/// while the table of grants still says what each was granted (`vellum_rules`'
/// `look_back_granted`). Of those, one about "one or more" of them is matched on a path of its
/// own that reads only a face's own abilities, and so is a sacrifice of anything but the
/// permanent with the ability, and exploit, which shares the sacrifice's kind: each is
/// refused. So are the abilities only an object's own rules text has (a chapter ability, a Class
/// level, a mutation, becoming monstrous), and a card becoming plotted, which is matched in exile,
/// where no grant applies. Counters removed are matched in exile too, for suspend, but an ability
/// that works on the battlefield, such as the last one of vanishing that a permanent gains (see
/// [CR 702.63b]): "When the last time counter is removed from this permanent, sacrifice it.", is
/// matched through the table of grants. The kinds that other
/// paths raise (an act, a mana ability's tap, a batch of discards) are accepted, because each
/// of those paths walks the table of grants too. So does the check for state triggers
/// (`vellum_rules`' `match_states`), which no event raises.
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
/// [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
/// [CR 702.63b]: https://yawgatog.com/resources/magic-rules/#R70263b
pub fn granted_kind(ability: &Ability) -> Option<EventKind> {
    let trigger = ability.trigger()?;
    if ability.zones() != ZoneSet::BATTLEFIELD {
        return None;
    }
    match listens_to(trigger, ability.zones()) {
        Ok(Some(
            kind @ (EventKind::Enters
            | EventKind::Attack
            | EventKind::Block
            | EventKind::Damage
            | EventKind::Step
            | EventKind::Tokens
            | EventKind::Cast
            | EventKind::Discard
            | EventKind::Draw
            | EventKind::Targeted
            | EventKind::TurnedFaceUp
            | EventKind::Blocked
            | EventKind::Acted
            | EventKind::DealtDamage
            | EventKind::Tapped
            | EventKind::Untapped
            | EventKind::LifeGained
            | EventKind::LifeLost
            | EventKind::LifeLostExactly
            | EventKind::PlayerLost
            | EventKind::CountersPut
            | EventKind::CountersRemoved
            | EventKind::Crime
            | EventKind::SpellCopied
            | EventKind::Cycled
            | EventKind::CombatDamageBatch
            | EventKind::PutIntoGraveyard
            | EventKind::LeavesGraveyard
            | EventKind::PutIntoExile
            | EventKind::ExiledToCraft
            | EventKind::Transformed
            | EventKind::DoorUnlocked
            | EventKind::RingTempted
            | EventKind::DieRolled
            | EventKind::FlipWon
            | EventKind::DesignationTaken
            | EventKind::DealtTotal
            | EventKind::DiscardBatch
            | EventKind::TappedForMana
            | EventKind::ManaAbilityResolved
            | EventKind::ControlChanged
            | EventKind::BecomesAttached
            | EventKind::BecomesUnattached
            | EventKind::TappedTogether
            | EventKind::ExcessDamage
            | EventKind::UntappedInStep
            | EventKind::Played
            | EventKind::PlayerCounters
            | EventKind::PhasesIn
            | EventKind::BecomesRenowned
            | EventKind::Fights
            | EventKind::DestroyedByOpponent
            | EventKind::PutIntoLibrary
            | EventKind::FinalSagaChapter
            | EventKind::State),
        )) => Some(kind),
        Ok(Some(kind @ (EventKind::Dies | EventKind::Leaves))) if !trigger.batched => Some(kind),
        Ok(Some(kind @ EventKind::Sacrificed))
            if trigger.event.is_sacrifice()
                && matches!(trigger.subject, Subject::This)
                && !trigger.batched =>
        {
            Some(kind)
        }
        Ok(
            Some(
                EventKind::Dies
                | EventKind::Leaves
                | EventKind::Sacrificed
                | EventKind::Mutated
                | EventKind::Chapter
                | EventKind::ClassLevel
                | EventKind::BecomesMonstrous
                | EventKind::BecomesPlotted
                | EventKind::DiscardedByOpponent,
            )
            | None,
        )
        | Err(_) => None,
    }
}
