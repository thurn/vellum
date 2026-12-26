//! Which objects are a whole zone of one player's, so that they are named by the zone alone.

use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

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
        | Objects::LastOfThose
        | Objects::Sacrificed
        | Objects::DestroyedBySpell
        | Objects::CounteredSources
        | Objects::Tapped
        | Objects::Milled
        | Objects::Discarded
        | Objects::ExiledThisWay
        | Objects::PutIntoGraveyardThisWay
        | Objects::TriggeredOn
        | Objects::TriggeredOnIn(_)
        | Objects::TriggeringSpellTarget
        | Objects::ThisIn(_)
        | Objects::Granter
        | Objects::ExiledWithThis
        | Objects::ChosenPermanent
        | Objects::Pair
        | Objects::And(..)
        | Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::Matching(..)
        | Objects::ExceptThose(_)
        | Objects::ExceptThoseOf(..)
        | Objects::PutOntoBattlefieldWithThis
        | Objects::Convoked
        | Objects::WasAttachedToThis(_)
        | Objects::RevealedBy(_)
        | Objects::DrawnThisTurn(_)
        | Objects::Carried
        | Objects::CarriedYouControl
        | Objects::All { .. }
        | Objects::InZoneOf { .. }
        | Objects::CardsIn { .. }
        | Objects::Everywhere(_)
        | Objects::Paid(_)
        | Objects::Other(_) => None,
    }
}
