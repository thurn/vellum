//! Prohibitions on casting, playing and battlefield entry that depend on the source zone, and the
//! graveyards whose cards a player plays as their own.

use vellum_card::{Governed, PermitStatus, RuleChange};

use crate::bitboard::Bitboard;
use crate::card::{Face, FaceIx, Words};
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::state::{Permitted, RuleKind, Rules, State, Zone, ZoneKey};
use crate::table::GameTable;
use vellum_kernel::query::Copiable;

use super::{accepts_through, any_accepts, permissions};
use crate::casting::land::face::only_prohibited_names;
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
            s,
            t,
            player,
            s.rules_for(player).common(kind),
            zone_for(s, player, slot),
            face,
        )
}

/// The cards in graveyards that `player` plays as cards of their own graveyard: those of that
/// graveyard and, while a rule change lets them play other players' cards "as though those cards
/// were in your graveyard" ([`Governed::PlayOtherGraveyardsAsYours`]), those of every graveyard (see
/// CR 609.4). Whatever lets a player play a card from their graveyard reads its cards here. Nothing
/// else does: "This applies only to the stated action." One test while no card of the game says it.
#[inline]
pub(crate) fn graveyard_to_play<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let kind = t.rules_of(RuleKind::PlaysOtherGraveyards);
    let own = s.zone(ZoneKey::Of(player, Zone::Graveyard));
    if kind.is_empty() {
        own
    } else {
        own | other_graveyards(s, t, player)
    }
}

#[cold]
#[inline(never)]
fn other_graveyards<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if permissions(s, t, player, RuleKind::PlaysOtherGraveyards).is_empty() {
        return Bitboard::EMPTY;
    }
    (s.zone_owners(Zone::Graveyard).in_seat_order()).fold(Bitboard::EMPTY, |cards, seat| {
        cards | s.zone(ZoneKey::Of(seat, Zone::Graveyard))
    })
}

/// Whether `player` plays the card in `slot` as one in a zone of their own ([`State::holds`]), or in
/// their graveyard ([`graveyard_to_play`]).
#[inline]
pub(crate) fn plays_as_held<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    s.holds(player, slot)
        || (!t.rules_of(RuleKind::PlaysOtherGraveyards).is_empty()
            && other_graveyards(s, t, player).contains(slot))
}

/// Whether the permission `p` is one that `player` may use: their own, or the flashback or harmonize
/// that an effect gave a card in another player's graveyard, which that card has whoever casts it,
/// while they play such cards as their own ([`graveyard_to_play`]).
#[inline]
pub(crate) fn may_use<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    p: &Permitted<L>,
) -> bool {
    p.terms.player == player
        || (!t.rules_of(RuleKind::PlaysOtherGraveyards).is_empty()
            && (p.terms.is_flashback() || p.terms.status == PermitStatus::Harmonized)
            && s.is_current(p.card)
            && other_graveyards(s, t, player).contains(p.card.slot))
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

/// The permissions in force that `player` may use ([`may_use`]).
pub(crate) fn usable_permissions<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
) -> impl Iterator<Item = Permitted<L>> + 'a {
    (s.cast_permissions()).filter(move |p| may_use(s, t, player, p))
}

/// The zone the card in `slot` is in ([`played_from`]), and whether that is a zone of `player`'s own.
#[inline]
pub(crate) fn zone_for<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot) -> (Zone, bool) {
    (played_from(s, player, slot), s.holds(player, slot))
}

#[cold]
#[inline(never)]
fn cast_from_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    (from, own): (Zone, bool),
    face: &Face,
) -> bool {
    let stops = |id, words: &Words| {
        matches!(t.rule(id).what, Governed::CastFromZone { zones, spells }
            if zones.takes_cast_from(from) && accepts_through(spells, face, None, 0, words))
            || own && stops_playing(t.rule(id), from)
    };
    any_accepts(s, t, player, rules, &stops)
}

/// Whether `rule` stops a player from playing the cards of their own `from`, as "players can't play
/// cards from their hand" does ([`Governed::PlayFromZone`]).
fn stops_playing(rule: &RuleChange, from: Zone) -> bool {
    matches!(rule.what, Governed::PlayFromZone { zones } if zones.contains(from))
}

/// Whether `player` can't play the land in `slot` from `from`, the zone it is in: because they
/// can't play lands from there ([`prohibits_play_land_from_zone`]), because it can't enter the
/// battlefield from there ([`prohibits_enter_from_zone`]), or because of its name
/// ([`only_prohibited_names`]).
#[inline]
pub(crate) fn prohibits_land_from_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
    player: Seat,
) -> bool {
    prohibits_play_land_from_zone(s, t, player, zone_for(s, player, slot))
        || prohibits_enter_from_zone(s, t, slot, from, Some(player))
        || only_prohibited_names(s, t, player, slot)
}

/// Whether a rule change in force stops `player` from playing lands from a zone, `from.1` saying
/// whether it is their own ([`zone_for`]), whatever lets them play one (see CR 101.2): "the 'can't' effect takes precedence." Because they can't play lands at
/// all ([`cant_play_lands`]), because no card may be played from there, as Memory Vessel's "they
/// can't play cards from their hand" says (see CR 701.18b), or because land cards can't be played
/// from there ([`Governed::PlayLandsFrom`] with `When::Never`).
#[inline]
pub(crate) fn prohibits_play_land_from_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    from: (Zone, bool),
) -> bool {
    let kind = t.rules_of(RuleKind::CantCastFromZone);
    !kind.is_empty() && play_land_from_zone(t, s.rules_for(player).common(kind), from)
        || cant_play_lands(s, t, player)
}

#[cold]
#[inline(never)]
fn play_land_from_zone(t: &GameTable, rules: Rules, (from, own): (Zone, bool)) -> bool {
    rules.iter().any(|id| {
        let rule = t.rule(id);
        own && stops_playing(rule, from)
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
    let entry = Entry {
        controller,
        ..Entry::default()
    };
    !kind.is_empty()
        && (enter_from_zone(s, t, kind, slot, from, controller)
            || cant_enter(s, t, kind, slot, entry, None).unwrap_or(false))
}

/// Whether the object in `slot`, about to enter as `entry` says and as a copy of `copied`, can't enter
/// the battlefield as that ([`Governed::Enter`]): "Lands can't enter the battlefield."
#[cold]
#[inline(never)]
pub(crate) fn prohibits_copy<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Copiable<L>,
) -> Result<bool, Full> {
    let kind = t.rules_of(RuleKind::CantEnterFromZone);
    cant_enter(s, t, kind, slot, entry, Some(copied))
}

/// Whether a rule change in force stops the object in `slot` from entering at all, from whatever zone
/// or as a token ([`Governed::Enter`]). The object is read as it would exist on the battlefield (see
/// CR 614.12), so a land card that would enter face down, as a creature, may.
#[cold]
#[inline(never)]
fn cant_enter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: Rules,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<bool, Full> {
    let Some(player) = entry.controller.or_else(|| s.object(slot).owner()) else {
        return Ok(false);
    };
    for id in s.rules_for(player).common(kind).iter() {
        let Governed::Enter(objects) = t.rule(id).what else {
            continue;
        };
        let accepts = |state: &State<L>| objects.matches(state, t, slot, player, &Words::NONE);
        if layers::entered(s, t, slot, entry, copied, accepts)? {
            return Ok(true);
        }
    }
    Ok(false)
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
    let entry = Entry {
        controller,
        face,
        ..Entry::default()
    };
    if cant_enter(s, t, kind, slot, entry, None).unwrap_or(false) {
        return true;
    }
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
