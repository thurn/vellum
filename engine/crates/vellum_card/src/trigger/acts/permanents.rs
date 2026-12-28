//! Triggers on what a permanent does or has done to it: crewing, saddling, enlisting, exploring,
//! conniving, championing, becoming crewed or saddled. And day and night changing.

use super::{Act, Acts};
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger, TriggerEvent};

impl Trigger {
    /// "Whenever [subject] crews a Vehicle" ([`Act::Crews`]): the subject is the creature
    /// tapped to pay the crew cost, and "that Vehicle" ([`crate::Objects::TriggeredOn`]) the
    /// Vehicle crewed. Speedway Fanatic's and Veteran Motorist's.
    pub const fn crews(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Acts(Acts::of(Act::Crews)), subject)
    }

    /// "Whenever [subject] saddles a Mount or crews a Vehicle" ([`Act::Saddles`],
    /// [`Act::Crews`]): Canyon Vaulter's and Reckless Velocitaur's.
    pub const fn saddles_or_crews(subject: Subject) -> Trigger {
        Trigger::of(
            TriggerEvent::Acts(Acts::of(Act::Saddles).or(Acts::of(Act::Crews))),
            subject,
        )
    }

    /// "Whenever [subject] becomes tapped to pay a teamwork cost" ([`Act::TapsForTeamwork`]).
    pub const fn tapped_for_teamwork(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Acts(Acts::of(Act::TapsForTeamwork)), subject)
    }

    /// "Whenever [subject] enlists a creature" ([`Act::Enlists`]): the creature tapped is
    /// [`crate::Objects::TriggeredOn`]. Guardian of New Benalia's.
    pub const fn enlists(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Acts(Acts::of(Act::Enlists)), subject)
    }

    /// "Whenever [subject] explores" ([`Acts::EXPLORES`]), with no card to reveal too: Merfolk
    /// Cave-Diver's.
    pub const fn explores(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Acts(Acts::EXPLORES), subject)
    }

    /// "Whenever [subject] explores a land card" ([`Act::ExploresLand`]): Nicanzil, Current
    /// Conductor's.
    pub const fn explores_land(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Acts(Acts::of(Act::ExploresLand)), subject)
    }

    /// "Whenever [subject] explores a nonland card" ([`Act::ExploresNonland`]): Nicanzil,
    /// Current Conductor's.
    pub const fn explores_nonland(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Acts(Acts::of(Act::ExploresNonland)), subject)
    }

    /// "Whenever [subject] connives" ([`Act::Connives`]): "that creature" is
    /// [`crate::Objects::TriggeredOn`]. Glorious Purpose's and Ultron, Unlimited's.
    pub const fn connives(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Acts(Acts::of(Act::Connives)), subject)
    }

    /// "When [a permanent `quality` accepts] is championed with this creature" ([`Act::Champions`]): Mistbind
    /// Clique's "When a Faerie is championed with this creature".
    pub const fn championed_with_this(quality: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::Acts(Acts::of(Act::Champions)),
            Subject::A(quality),
        )
    }

    /// "Whenever this Vehicle becomes crewed" ([`Act::BecomesCrewed`]): Ghost Ark's and
    /// Mobilizer Mech's.
    pub const BECOMES_CREWED: Trigger = Trigger::of(
        TriggerEvent::Acts(Acts::of(Act::BecomesCrewed)),
        Subject::This,
    );

    /// "Whenever this creature becomes saddled" ([`Act::BecomesSaddled`]): Alacrian Jaguar's
    /// and Bounding Felidar's.
    pub const BECOMES_SADDLED: Trigger = Trigger::of(
        TriggerEvent::Acts(Acts::of(Act::BecomesSaddled)),
        Subject::This,
    );

    /// "Whenever day becomes night or night becomes day" ([`Act::DayNightChanges`]):
    /// Firmament Sage's and Vadrik, Astral Archmage's. Nobody acts, so it is for each player.
    pub const DAY_NIGHT_CHANGES: Trigger = Trigger::of(
        TriggerEvent::Acts(Acts::of(Act::DayNightChanges)),
        Subject::A(Filter::Any),
    );
}
