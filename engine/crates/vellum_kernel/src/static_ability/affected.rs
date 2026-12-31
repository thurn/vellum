//! Which sets of permanents a static ability can affect as the layers apply.
//!
//! Implements: none. Checks which objects the layers can find.

use vellum_card::{Filter, Objects, Zone};

use super::{Settled, read_when};

/// Whether the layers find the permanents a static ability affects
/// ([`super::Unapplied::Affected`]): the permanent it is on, the one that permanent is attached to,
/// the permanents a filter of what the layers read accepts, and those but the permanent with
/// the ability ([`Objects::Other`]).
pub(super) fn found_by_the_layers(affected: Objects, settled: Settled) -> bool {
    match affected {
        // Soulbond's "each of those creatures": the permanent and the one it is paired with.
        Objects::This | Objects::AttachedTo | Objects::Pair | Objects::ChosenPermanent => true,
        // Everywhere: every permanent the filter accepts. The objects off the battlefield
        // it reaches are the kernel's to read (`crate::query::zone_characteristics`).
        // It reads no keyword there that an effect gives, so layer 6 asks for none.
        Objects::Everywhere(filter) if settled == Settled::BeforeAbilities => {
            read_everywhere(filter, Settled::Some)
        }
        Objects::Everywhere(filter) => read_everywhere(filter, settled),
        Objects::All {
            zone: Zone::Battlefield,
            filter,
        } => read_beside_this(filter, settled),
        Objects::Other(&objects) => {
            matches!(objects, Objects::All { .. }) && found_by_the_layers(objects, settled)
        }
        Objects::Target(_)
        | Objects::Those
        | Objects::VoteLeaders
        | Objects::Each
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
        | Objects::Carried
        | Objects::CarriedPart(_)
        | Objects::CarriedYouControl
        | Objects::ExiledWithThis
        | Objects::LastExiledCreatureWithThis
        | Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::AllButLibraryBottom { .. }
        | Objects::TopOfYourGraveyard(_)
        | Objects::GraveyardTop { .. }
        | Objects::GraveyardBottom(_)
        | Objects::Matching(..)
        | Objects::And(..)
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
        | Objects::InZoneOf { .. }
        | Objects::CardsIn { .. }
        | Objects::All { .. }
        | Objects::Paid(_) => false,
    }
}

/// Whether the layers can read `filter` of an ability that affects objects in every zone. One of
/// spells alone may ask which spell of the turn each was, or which zone it was cast from
/// ("enchantment spells you cast from your hand"): a spell keeps both for as long as it is on the
/// stack, so no input of the layers changes them, and no permanent passes such a filter. The zone
/// is the one the card left as its player began to cast it (see [CR 601.2a]): "To propose the
/// casting of a spell, a player first moves that card (or that copy of a card) from where it is to
/// the stack."
///
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
fn read_everywhere(filter: Filter, settled: Settled) -> bool {
    if let Filter::All(parts) = filter
        && parts.contains(&Filter::InZone(Zone::Stack))
    {
        (parts.iter()).all(|&part| {
            matches!(
                part,
                Filter::SpellCastOrdinalThisTurn(_) | Filter::CastFrom(_)
            ) || read_when(part, settled)
        })
    } else {
        read_when(filter, settled)
    }
}

/// Whether the layers find the permanents `filter` accepts for a static ability, which may also
/// name the permanent it is on. "Yuna and enchantment creatures you control" is that permanent
/// and a group, and "Skeletons you control and other Zombies you control" is two groups, the
/// second without it. "Other creatures you control" beside "enchanted creature" leaves out what the
/// Aura is attached to, and attaching it elsewhere marks the results stale. Each is one set, which has a permanent of both groups once
/// (see [CR 611.3a](https://yawgatog.com/resources/magic-rules/#R6113a)): the effect "applies
/// at any given moment to whatever its text indicates." It may also compare the permanents' colors
/// with the top card of a library, whose changes mark the results stale ([`super::Inputs::LIBRARY`]).
fn read_beside_this(filter: Filter, settled: Settled) -> bool {
    if let Filter::OneOf(Objects::This | Objects::AttachedTo) | Filter::SharesColorWithLibraryTop =
        filter
    {
        true
    } else if let Filter::Not(filter) = filter {
        read_beside_this(*filter, settled)
    } else if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        filters
            .iter()
            .all(|&filter| read_beside_this(filter, settled))
    } else {
        read_when(filter, settled)
    }
}
