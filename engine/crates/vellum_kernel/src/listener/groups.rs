//! The trigger events that share an [`crate::event::EventKind`], one enum for each such group, which
//! [`super::ClassifiedTrigger`] holds.
//!
//! Implements: none. Groups trigger events by listener kind.

use vellum_card::{CounterKind, Dealing, DealtTo, Declared, Filter, TurnStep, Zone, ZoneSet};

#[cfg(doc)]
use crate::event::EventKind;
#[cfg(doc)]
use vellum_card::TriggerEvent;

/// The [`TriggerEvent`] variants indexed under [`EventKind::Enters`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntersTrigger {
    Enters,
    EntersFrom(Zone),
    /// Entered from the zone, or was cast from it ([`TriggerEvent::EntersFromOrCastFrom`]).
    EntersFromOrCastFrom(Zone),
    EntersUntapped,
    /// Entered, and is no land just played ([`TriggerEvent::EntersUnplayed`]).
    EntersUnplayed,
    EntersFromOutsideHand,
    /// Entered, carrying its counters of the kind ([`TriggerEvent::EntersCounting`]).
    EntersCounting(CounterKind),
    /// Entered attacking ([`TriggerEvent::EntersAttacking`]).
    EntersAttacking,
    PlaysLand,
    /// "Enters or transforms into [this face]": matched against an entry and against a
    /// transform ([`crate::event::Event::Transformed`]).
    EntersOrTransforms,
    /// These two [`TriggerEvent::AbilityTriggers`] causes match on the stack, not an entry.
    AbilityTriggers,
    /// "[A creature] entering causes a triggered ability of that creature to trigger"
    /// ([`vellum_card::Cause::OwnEntry`]): matched as [`EntersTrigger::AbilityTriggers`] is.
    OwnAbilityTriggers,
    FinalChapterTriggers,
    /// Entered attached to a permanent the filter accepts ([`TriggerEvent::EntersAttached`]).
    EntersAttached(&'static Filter),
    /// "Enters transformed": with its back face up ([`TriggerEvent::EntersTransformed`]).
    EntersTransformed,
    /// Put onto the battlefield by a player ([`TriggerEvent::PutOntoBattlefieldBy`]).
    PutOntoBattlefieldBy,
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Attack`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackTrigger {
    Attacks,
    PlayerAttacks(Declared),
    AbilityTriggers,
    AttacksBattle,
    AttacksWith(Declared),
    AttacksWithOther(&'static Filter),
    AttacksWithAtLeast(u8, &'static Filter),
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Damage`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageTrigger {
    /// [`TriggerEvent::DealsDamage`]: which damage it counts, and whom it is dealt to. The
    /// rules' matcher reads the filter of a [`DealtTo::Permanent`] or a [`DealtTo::SoleTarget`]
    /// from the trigger.
    Source { dealing: Dealing, to: Toward },
}

/// Whom a [`DamageTrigger::Source`] trigger's damage is dealt to: [`DealtTo`] without its
/// filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toward {
    Anything,
    Player,
    PlayerOrPlaneswalker,
    PlayerOrBattle,
    Permanent,
    /// A permanent or a player, which the trigger then carries.
    Each,
}

impl Toward {
    pub(super) const fn of(to: DealtTo) -> Self {
        match to {
            DealtTo::Anything => Self::Anything,
            DealtTo::Player => Self::Player,
            DealtTo::PlayerOrPlaneswalker => Self::PlayerOrPlaneswalker,
            DealtTo::PlayerOrBattle => Self::PlayerOrBattle,
            DealtTo::Permanent(_) | DealtTo::SoleTarget(_) => Self::Permanent,
        }
    }
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepTrigger {
    Step(TurnStep),
    FirstStep(TurnStep),
    MainPhase,
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Cast`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastTrigger {
    Casts,
    CastsFrom(Zone),
    UsingTeamwork,
    /// [`TriggerEvent::PlaysFrom`] of spells alone.
    CastsFromAmong(ZoneSet),
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Targeted`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetedTrigger {
    BecomesTarget,
    BecomesTargetOfSpell,
    BecomesTargetOfSpellPermanent,
    BecomesTargetOfSpellOf(&'static Filter),
    BecomesTargetOfSpellPermanentOf(&'static Filter),
    BecomesTargetOfAbilityOf(&'static Filter),
    /// Matched against all the targets of the ability together, not through the event of each.
    BecomeTargetOfActivatedAbility,
    AbilityTargetingOnly,
    BecomesTargetOfSpellOrAbility,
    BecomesTargetOfBackupAbility,
    /// Also matched when a player becomes a target, which no other entry here is.
    PlayerOrPermanentOfAbility,
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Blocked`]. `by` is the filter the
/// opposing creature must pass: `None` triggers once per creature, `Some` once for each
/// opposing creature the filter accepts.
#[derive(Clone, Copy, Debug)]
pub enum BlockedTrigger {
    /// "Blocks a [filter] creature": the blocker's side of each pair whose attacker the filter
    /// accepts.
    Blocks {
        what: &'static Filter,
    },
    BecomesBlocked {
        by: Option<&'static Filter>,
    },
    BlocksOrBecomesBlocked {
        by: Option<&'static Filter>,
    },
    /// "Blocks or becomes blocked by one or more creatures": once per creature, about all those on
    /// the other side.
    BlocksOrBecomesBlockedOnce,
    /// "Becomes blocked by [n] or more creatures": once per attacker so blocked.
    BecomesBlockedByAtLeast(u8),
    /// "Attacks and isn't blocked": an attacker no blocker was declared for
    /// ([`crate::event::Event::Unblocked`]).
    Unblocked,
}

/// A [`TriggerEvent`] that is matched outside the listener table or invoked directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventlessTrigger {
    Miracle,
    PutIntoGraveyardByResolving,
    RevealFirstDraw,
    /// The chosen player draws a card with the chosen name ([`TriggerEvent::DrawsChosenName`]).
    DrawsChosenName,
    Reflexive,
    Room,
    ReturnedByThis,
    /// Its cumulative upkeep is paid or isn't.
    CumulativeUpkeep,
    /// A player pays for it ([`TriggerEvent::PaidAction`]).
    PaidAction,
}
