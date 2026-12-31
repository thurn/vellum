//! Whether objects are one or several.

use super::super::Ctx;
use super::zone_of;
use crate::effect::{Amount, CarriedPart, Objects, Players};
use crate::filter::Filter;

impl Ctx {
    /// Whether the objects may be several, so a verb about them is plural.
    pub(in crate::render) fn is_plural(&self, objects: Objects) -> bool {
        match objects {
            Objects::Target(n) => self.target_is_plural(n),
            Objects::Those => self.plural,
            Objects::CarriedPart(part) => part == CarriedPart::Others,
            // "That permanent": one target ability has one source.
            // Nor does the one card in either of two zones.
            Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Matching(&(Objects::CounteredSources | Objects::SourcesToCounter), _)
            | Objects::And(&Objects::TriggeredOnIn(_), &Objects::TriggeredOnIn(_))
            // "This card" and "the other exiled card".
            | Objects::Matching(
                &Objects::ExiledThisWay,
                Filter::OneOf(&Objects::ThisIn(_))
                | Filter::Not(&Filter::OneOf(&Objects::ThisIn(_))),
            )
            // One card of each graveyard named.
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_) => false,
            Objects::Carried
                if self.carried_exiled
                    || self.carried_milled
                    || self.carries_attackers()
                    || self.carries_entrants() =>
            {
                true
            }
            Objects::All { .. } if self.says_each() => false,
            Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::DestroyedBySpell
            | Objects::Tapped
            | Objects::Milled
            | Objects::VoteLeaders
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::CreatedThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::LookedAt
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::AllButLibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::And(..)
            | Objects::ExceptThose(_)
            | Objects::BandedWith(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::WasAttachedToTarget(..)
            // "Each opponent exiles the top card of their library": one card of each.
            | Objects::LibraryTop {
                players: Players::EachOpponent | Players::EachPlayer,
                ..
            } => true,
            Objects::TopOfYourGraveyard(count) => count != 1,
            Objects::LibraryTop { count, .. } | Objects::LibraryBottom { count, .. } => {
                *count != Amount::Fixed(1)
            }
            // "Each nonland card in your graveyard has": one at a time.
            Objects::Everywhere(filter) => zone_of(filter).is_none(),
            // "Each other creature is" and "each of those creatures gets": one at a time.
            Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::Each
            | Objects::This
            | Objects::AttachedTo
            | Objects::LastOfThose | Objects::GotCounters
            | Objects::Sacrificed
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::AttachedToOf(_)
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::Paid(_)
            | Objects::Other(_) => false,
        }
    }
}
