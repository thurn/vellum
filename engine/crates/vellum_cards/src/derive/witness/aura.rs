//! Cast Auras before the opening so they enter attached to legal hosts.

use vellum_card::words::Words;
use vellum_card::{CardDef, Filter, Node, Objects, Subtype, TargetKind, Zone};
use vellum_engine::Seat;
use vellum_scenario::{P1, Permanent};
use vellum_scenario_types::{ME, Resolve, THEM};

use super::Witness;
use crate::derive::position::partners::{matches, sides};
use crate::{names, props};

/// A spell that targets an Aura needs one cast onto a creature. A loose Aura on the starting
/// battlefield would go to the graveyard before the spell could target it.
const ATTACHED_AURA: Witness = Witness {
    words: "with an attached Aura",
    mine: &[Permanent::new(props::THIEF.card)],
    theirs: &[],
    hand: &[names::HOLY_STRENGTH],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.casts(names::HOLY_STRENGTH),
        ME.targets(props::THIEF.card),
        Resolve,
    ],
};

pub(in crate::derive) fn requires_aura(filter: Filter) -> bool {
    match filter {
        Filter::SubtypeWord(word) => word.read(&Words::NONE) == Subtype::Aura,
        Filter::All(parts) => parts.iter().copied().any(requires_aura),
        Filter::AnyOf(parts) => parts.iter().copied().all(requires_aura),
        _ => false,
    }
}

/// Whether `filter` can only be met by an Aura on `seat`: like [`requires_aura`], except an
/// `AnyOf` alternative that `seat` rules out (such as an enchantment you control, for an
/// opponent) does not count.
pub(in crate::derive) fn requires_aura_on(filter: Filter, seat: Seat) -> bool {
    match filter {
        Filter::SubtypeWord(word) => word.read(&Words::NONE) == Subtype::Aura,
        Filter::All(parts) => parts
            .iter()
            .copied()
            .any(|part| requires_aura_on(part, seat)),
        Filter::AnyOf(parts) => {
            let mut possible = parts
                .iter()
                .copied()
                .filter(|&part| matches(part, seat, &|_| None) != Some(false))
                .peekable();
            possible.peek().is_some() && possible.all(|part| requires_aura_on(part, seat))
        }
        _ => false,
    }
}

/// A group effect or a target can tell Auras apart by controller. The opponent casts an Aura
/// with flash using the two Islands in the starting position.
const BOTH_AURAS: Witness = Witness {
    words: "with an Aura controlled by each player",
    // With an instant in hand player 0 receives priority over the opponent's Aura, which
    // would otherwise resolve before the script's `Resolve`.
    hand: &[names::HOLY_STRENGTH, props::INSTANT.card],
    prelude: &[
        ME.casts(names::HOLY_STRENGTH),
        ME.targets(props::THIEF.card),
        Resolve,
        ME.passes(),
        THEM.casts(names::BUOYANCY),
        THEM.targets(props::VANILLA.card),
        Resolve,
    ],
    ..ATTACHED_AURA
};

pub(super) fn witness(def: &CardDef) -> Option<&'static Witness> {
    let mut group = false;
    def.walk(&mut |node| {
        if let Node::Objects(
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            }
            | Objects::InZoneOf {
                zone: Zone::Battlefield,
                filter,
                ..
            },
        ) = node
        {
            group |= sides(*filter).any(|seat| requires_aura_on(*filter, seat));
        }
    });
    if group {
        return Some(&BOTH_AURAS);
    }
    let targeted: Vec<Filter> = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::targets)
        .filter(|t| t.kind == TargetKind::Permanent && requires_aura(t.filter))
        .map(|t| t.filter)
        .collect();
    // "Target Aura" may be the opponent's, so they get one too.
    if targeted
        .iter()
        .any(|&filter| sides(filter).any(|seat| seat == P1))
    {
        return Some(&BOTH_AURAS);
    }
    (!targeted.is_empty()).then_some(&ATTACHED_AURA)
}
