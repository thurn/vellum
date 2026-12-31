//! Which objects are a whole zone of one player's, so that they are named by the zone alone.

use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

/// "There are ten or more cards in a single graveyard" (see CR 404.1): you have that many in
/// yours, or an opponent has that many in theirs.
pub(super) fn in_a_single_graveyard(conditions: &[Condition]) -> Option<String> {
    let [
        Condition::Compare(yours, Comparison::AtLeast, Amount::Fixed(n)),
        Condition::Compare(
            Amount::Most(Players::EachOpponent, theirs),
            Comparison::AtLeast,
            Amount::Fixed(of_theirs),
        ),
    ] = *conditions
    else {
        return None;
    };
    let graveyard = |amount: Amount| {
        matches!(
            amount,
            Amount::Count(&Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter: Filter::Any,
            })
        )
    };
    (n == of_theirs && graveyard(yours) && graveyard(*theirs)).then(|| {
        format!(
            "there are {} or more cards in a single graveyard",
            super::super::words::number(n)
        )
    })
}

/// The player and zone of objects that are a whole zone of one player's: "your library".
pub(super) fn whole_zone(objects: Objects) -> Option<(Players, Zone)> {
    match objects {
        Objects::InZoneOf {
            zone,
            players,
            filter: Filter::Any,
        }
        | Objects::All {
            zone: zone @ (Zone::Library | Zone::Hand | Zone::Graveyard | Zone::Exile),
            filter: Filter::Whose(players),
        } => Some((*players, zone)),
        Objects::This
        | Objects::Target(_)
        | Objects::AttachedTo
        | Objects::Those
        | Objects::Each
        | Objects::VoteLeaders
        | Objects::LastOfThose
        | Objects::GotCounters
        | Objects::LookedAt
        | Objects::Sacrificed
        | Objects::DestroyedBySpell
        | Objects::CounteredSources
        | Objects::SourcesToCounter
        | Objects::Tapped
        | Objects::Milled
        | Objects::Discarded
        | Objects::DiscardedBy(_)
        | Objects::MovedForPlayer(_)
        | Objects::ExiledThisWay
        | Objects::ExiledForThisCost
        | Objects::CreatedThisWay
        | Objects::PutIntoGraveyardThisWay
        | Objects::TriggeredOn
        | Objects::TriggeredOnIn(_)
        | Objects::TriggeringSpellTarget
        | Objects::TriggeredDealer
        | Objects::ThisIn(_)
        | Objects::Granter
        | Objects::Creator
        | Objects::AttachedToOf(_)
        | Objects::ExiledWithThis
        | Objects::LastExiledCreatureWithThis
        | Objects::ChosenPermanent
        | Objects::Pair
        | Objects::And(..)
        | Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::AllButLibraryBottom { .. }
        | Objects::TopOfYourGraveyard(_)
        | Objects::GraveyardTop { .. }
        | Objects::GraveyardBottom(_)
        | Objects::Matching(..)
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
        | Objects::Other(_) => None,
    }
}
