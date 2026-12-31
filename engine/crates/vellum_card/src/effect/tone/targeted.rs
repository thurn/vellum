//! Whether what an instruction names is one target of its spell or ability.

use super::{Objects, Players, Recipients};
use crate::index::SpecIx;

/// The second of two sets of objects, as the target is in "Kang and that creature are goaded", or
/// the one set.
pub(super) const fn last_of(objects: Objects) -> Objects {
    if let Objects::And(_, last) = objects {
        *last
    } else {
        objects
    }
}

pub(super) const fn is_target_obj(objects: Objects, target: SpecIx) -> bool {
    match objects {
        Objects::Target(n) => n.get() == target.get(),
        Objects::Matching(inner, _) => is_target_obj(*inner, target),
        Objects::This
        | Objects::AttachedTo
        | Objects::AttachedToOf(_)
        | Objects::Those
        | Objects::VoteLeaders
        | Objects::LastOfThose
        | Objects::GotCounters
        | Objects::LookedAt
        | Objects::Sacrificed
        | Objects::DestroyedBySpell
        | Objects::CounteredSources
        | Objects::SourcesToCounter
        | Objects::Tapped
        | Objects::CreatedThisWay
        | Objects::Milled
        | Objects::Discarded
        | Objects::DiscardedBy(_)
        | Objects::MovedForPlayer(_)
        | Objects::ExiledThisWay
        | Objects::ExiledForThisCost
        | Objects::PutIntoGraveyardThisWay
        | Objects::Each
        | Objects::TriggeredOn
        | Objects::TriggeredOnIn(_)
        | Objects::TriggeringSpellTarget
        | Objects::TriggeredDealer
        | Objects::ThisIn(_)
        | Objects::Granter
        | Objects::Creator
        | Objects::ExiledWithThis
        | Objects::LastExiledCreatureWithThis
        | Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::AllButLibraryBottom { .. }
        | Objects::TopOfYourGraveyard(_)
        | Objects::GraveyardTop { .. }
        | Objects::GraveyardBottom(_)
        | Objects::ExceptThose(_)
        | Objects::BandedWith(_)
        | Objects::BlockedEarlierBy(_)
        | Objects::BlockedThisTurnBy(_)
        | Objects::BlockedOrWasBlockedByThisTurn(_)
        | Objects::ExceptThoseOf(..)
        | Objects::PutOntoBattlefieldWithThis
        | Objects::AssimilatedWithThis
        | Objects::DiedThisTurnDamagedByThis
        | Objects::NotedByThisStill(_)
        | Objects::Convoked
        | Objects::WasAttachedToThis(_)
        | Objects::WasAttachedToTarget(..)
        | Objects::HostOfTarget(_)
        | Objects::OtherExiledWithThis
        | Objects::RevealedBy(_)
        | Objects::RevealedAsNamed
        | Objects::DrawnThisTurn(_)
        | Objects::Carried
        | Objects::CarriedPart(_)
        | Objects::CarriedYouControl
        | Objects::All { .. }
        | Objects::InZoneOf { .. }
        | Objects::CardsIn { .. }
        | Objects::Everywhere(_)
        | Objects::Paid(_)
        | Objects::Other(_)
        | Objects::ChosenPermanent
        | Objects::Pair => false,
        Objects::And(one, other) => is_target_obj(*one, target) || is_target_obj(*other, target),
    }
}

pub(super) const fn is_target_player(players: Players, target: SpecIx) -> bool {
    matches!(players, Players::Target(n) if n.get() == target.get())
}

pub(super) const fn is_target_recipient(to: Recipients, target: SpecIx) -> bool {
    match to {
        Recipients::Players(p) | Recipients::PlayersWho(p, _) => is_target_player(p, target),
        Recipients::Permanents(o) | Recipients::AttackedBy(o) => is_target_obj(o, target),
        Recipients::Both(p, o) => is_target_player(p, target) || is_target_obj(o, target),
        Recipients::TargetAndCreatures(n) => n.get() == target.get(),
        Recipients::RandomOpponent => false,
    }
}
