//! Prohibitions on casting, playing and battlefield entry that depend on the source zone.

use vellum_card::{Governed, RuleChange};

use crate::card::{Face, FaceIx, Words};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State, Zone};
use crate::table::GameTable;

use super::accepts;
use crate::continuous::land_plays::cant_play_lands;

/// A casting permission loses to a prohibition (see CR 601.3): "no rule or effect
/// prohibits that player from casting it." Use the face being cast and the card's current zone.
#[inline]
pub(crate) fn prohibits_cast_from_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    let kind = t.rules_of(RuleKind::CantCastFromZone);
    !kind.is_empty()
        && cast_from_zone(
            t,
            s.rules_for(player).common(kind),
            played_from(s, player, slot),
            face,
        )
}

/// The zone the card in `slot` is in, as a rule about "your hand" reads it for `player`: another
/// player's hand is "anywhere other than your hand", so [`Zone::Outside`] stands for it, which
/// [`vellum_card::ZoneSet::takes_cast_from`] reads so.
pub(crate) fn played_from<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot) -> Zone {
    let object = s.object(slot);
    if object.zone() == Zone::Hand && object.owner() != Some(player) {
        Zone::Outside
    } else {
        object.zone()
    }
}

#[cold]
#[inline(never)]
fn cast_from_zone(t: &GameTable, rules: Rules, from: Zone, face: &Face) -> bool {
    rules.iter().any(|id| {
        matches!(t.rule(id).what, Governed::CastFromZone { zones, spells }
            if zones.takes_cast_from(from) && accepts(spells, face, 0))
            || stops_playing(t.rule(id), from)
    })
}

/// Whether `rule` stops cards in `from` from being played ([`Governed::PlayFromZone`]).
fn stops_playing(rule: &RuleChange, from: Zone) -> bool {
    matches!(rule.what, Governed::PlayFromZone { zones } if zones.contains(from))
}

/// Whether `player` can't play the land in `slot` from `from`, the zone it is in: because they
/// can't play lands from there ([`prohibits_play_land_from_zone`]), or because it can't enter the
/// battlefield from there ([`prohibits_enter_from_zone`]).
#[inline]
pub(crate) fn prohibits_land_from_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
    player: Seat,
) -> bool {
    prohibits_play_land_from_zone(s, t, player, played_from(s, player, slot))
        || prohibits_enter_from_zone(s, t, slot, from, Some(player))
}

/// Whether a rule change in force stops `player` from playing lands from `from`, whatever lets them
/// play one (see CR 101.2): "the 'can't' effect takes precedence." Because they can't play lands at
/// all ([`cant_play_lands`]), because no card may be played from there, as Memory Vessel's "they
/// can't play cards from their hand" says (see CR 701.18b), or because land cards can't be played
/// from there ([`Governed::PlayLandsFrom`] with `When::Never`).
#[inline]
pub(crate) fn prohibits_play_land_from_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    from: Zone,
) -> bool {
    let kind = t.rules_of(RuleKind::CantCastFromZone);
    !kind.is_empty() && play_land_from_zone(t, s.rules_for(player).common(kind), from)
        || cant_play_lands(s, t, player)
}

#[cold]
#[inline(never)]
fn play_land_from_zone(t: &GameTable, rules: Rules, from: Zone) -> bool {
    rules.iter().any(|id| {
        let rule = t.rule(id);
        stops_playing(rule, from)
            || matches!(rule.what, Governed::PlayLandsFrom(zone) if zone == from)
    })
}

/// Whether a prohibition applies to the card before it moves (see CR 101.2):
/// "the 'can't' effect takes precedence."
#[inline]
fn prohibits_enter_from_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
    controller: Option<Seat>,
) -> bool {
    let kind = t.rules_of(RuleKind::CantEnterFromZone);
    !kind.is_empty() && enter_from_zone(s, t, kind, slot, from, controller)
}

/// Read the card's characteristics before applying its own enters replacement effects.
#[inline]
pub(crate) fn prohibits_entry_move<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
    controller: Option<Seat>,
    face: FaceIx,
) -> bool {
    let kind = t.rules_of(RuleKind::CantEnterFromZone);
    !kind.is_empty() && entry_move(s, t, kind, slot, from, controller, face)
}

#[cold]
#[inline(never)]
fn entry_move<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    kind: Rules,
    slot: L::Slot,
    from: Zone,
    controller: Option<Seat>,
    face: FaceIx,
) -> bool {
    let prohibited = |state: &State<L>| enter_from_zone(state, t, kind, slot, from, controller);
    if face.is_face_down() {
        s.read_as_face_down(slot, face, prohibited)
    } else {
        prohibited(s)
    }
}

#[cold]
#[inline(never)]
fn enter_from_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: Rules,
    slot: L::Slot,
    from: Zone,
    controller: Option<Seat>,
) -> bool {
    let Some(player) = controller.or_else(|| s.object(slot).owner()) else {
        return false;
    };
    s.rules_for(player).common(kind).iter().any(|id| {
        matches!(t.rule(id).what, Governed::EnterFromZone { objects, from: zones }
            if zones.contains(from) && objects.matches(s, t, slot, player, &Words::NONE))
    })
}
