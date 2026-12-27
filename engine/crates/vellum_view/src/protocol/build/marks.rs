//! What a view marks on its objects once all of them are drawn: the cards a player may play
//! from a graveyard, exile or an opponent's hand, and the library cards that are revealed.

use vellum_engine::card::Types;
use vellum_engine::sorting;
use vellum_engine::state::{Duration, RuleKind};
use vellum_engine::{GameTable, Layout, Observation, SlotId, Zone};

use super::super::{CastDuration, ExileCastKind, ExileStatus, ObjectView, ZoneName};
use super::players::side;

/// Puts `objects` in slot order and marks cards their owner has permission to play from their
/// graveyard, and cards the viewer has permission to play from exile or an opponent's hand. An exiled card's mark
/// requires the viewer to know its face.
///
/// MTG Arena shows an opponent's graveyard cards that they may play (lands under Icetill
/// Explorer, `qF4GF-vfc8Y` 32:13 and `IHPV6yRaFlk` 24:25) face up in that opponent's hand row, so
/// the opponent's own graveyard is marked too. A permission to play from a graveyard is public:
/// `castable_from_graveyard` reads only permissions, the graveyard and the battlefield. A shared
/// graveyard is marked for the viewer alone, since the table shows its cards in one hand.
///
/// Arena shows a card on an opponent's adventure the same way (Virtue of Loyalty,
/// `iRr-GeSF0lI` 52:33.6), so it is marked with the opponent who may cast it. The spell and its
/// exile were public ([CR 716.3d](https://yawgatog.com/resources/magic-rules/#R7163d): "Instead of
/// putting a spell that was cast as an Adventure into its owner's graveyard as it resolves, its
/// controller exiles it.").
///
/// An object kept from the view before ([`super::Drawn`]) comes with the marks it had there, so
/// each mark is written off as well as on, and only where it differs: writing to a kept object
/// copies its record. An exiled card is never kept, so its marks start empty.
pub(super) fn finish_objects<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    objects: &mut [ObjectView],
) {
    sorting::by_key(objects, |o| o.slot);
    if t.looks_at_library_top() {
        mark_revealed_tops(t, obs, objects);
    }
    if !t.rules_of(RuleKind::PlayFromHandOf).is_empty() {
        mark_in_hands(t, obs, objects);
    }
    let state = obs.shown();
    let [graveyard, aftermath] = playable_graveyards(t, obs);
    let mut exile = vellum_engine::Bitboard::EMPTY;
    let mut exile_later = vellum_engine::Bitboard::EMPTY;
    let mut exile_eot = vellum_engine::Bitboard::EMPTY;
    let mut exile_adventure = vellum_engine::Bitboard::EMPTY;
    let mut opponent_adventures = Vec::new();
    let mut exile_warp = vellum_engine::Bitboard::EMPTY;
    let mut exile_airbent = vellum_engine::Bitboard::EMPTY;
    let mut exile_plotted = vellum_engine::Bitboard::EMPTY;
    let mut exile_foretold = vellum_engine::Bitboard::EMPTY;
    // The cards a permanent of the viewer's exiled and lets them cast now lie at the end of the
    // hand fan too, as every castable exiled card does.
    exile |= vellum_engine::castable_from_exile(state, t, obs.viewer());
    for permission in obs.cast_permissions() {
        let (slot, terms) = (permission.card.slot, permission.terms);
        // A plotted card wears its badge for every viewer, since it is face up (CR 702.170a). A
        // foretold card wears its label for its owner alone, since an opponent does not know its
        // face (CR 702.143a: it is exiled face down).
        if obs.shown().object(slot).zone() == Zone::Exile && obs.knows(slot) {
            match terms.status {
                vellum_card::PermitStatus::Plotted => exile_plotted.insert(slot),
                status if status.is_foretold() && terms.player == obs.viewer() => {
                    exile_foretold.insert(slot);
                }
                _ => {}
            }
        }
        if obs.shown().object(slot).zone() == Zone::Exile
            && obs.knows(slot)
            && let Some(def) = obs.shown().card_def(t, slot)
            && def.face_ixs().any(|ix| {
                let face = def.face(ix);
                terms.allows_face(ix, face)
                    && face.playable()
                    && !face.types.intersects(Types::LAND)
            })
        {
            if permission.duration == Duration::EndOfTurn {
                exile_eot.insert(slot);
            }
            // Airbend exiles the card face up, so its opponents see the badge too.
            if terms.is_airbent() {
                exile_airbent.insert(slot);
            }
            if terms.player == obs.viewer() {
                if terms.available_on(obs.turn())
                    && vellum_engine::permission_met(state, t, &permission)
                {
                    exile.insert(slot);
                } else {
                    exile_later.insert(slot);
                }
                if terms.on_adventure() {
                    exile_adventure.insert(slot);
                } else if terms.status == vellum_card::PermitStatus::Warped {
                    exile_warp.insert(slot);
                }
            } else if terms.on_adventure() && !state.shares_zones() {
                exile_adventure.insert(slot);
                opponent_adventures.push((slot, side(obs, terms.player)));
            }
        }
    }
    exile_later &= !exile;
    for object in objects {
        if !matches!(object.zone, ZoneName::Graveyard | ZoneName::Exile) {
            continue;
        }
        if let Some(slot) = L::Slot::from_num(object.slot.0) {
            if object.zone == ZoneName::Graveyard {
                let castable = [graveyard, aftermath].map(|cards| cards.contains(slot));
                mark_in_graveyard(t, obs, slot, castable, object);
            }
            if object.zone == ZoneName::Exile {
                object.castable_from_exile = exile.contains(slot);
                object.castable_from_exile_later = exile_later.contains(slot);
                object.opponent_adventure = (opponent_adventures.iter())
                    .find(|&&(on, _)| on == slot)
                    .map(|&(_, player)| player);
                if exile_foretold.contains(slot) {
                    object.exile_status = Some(ExileStatus::Foretold);
                }
                if exile_eot.contains(slot) {
                    object.exile_permission = Some(CastDuration::EndOfTurn);
                }
                if exile_adventure.contains(slot) {
                    object.exile_cast_kind = Some(ExileCastKind::Adventure);
                } else if exile_warp.contains(slot) {
                    object.exile_cast_kind = Some(ExileCastKind::Warp);
                } else if exile_airbent.contains(slot) {
                    object.exile_cast_kind = Some(ExileCastKind::Airbend);
                } else if exile_plotted.contains(slot) {
                    object.exile_cast_kind = Some(ExileCastKind::Plot);
                }
            }
        }
    }
}

/// Marks the cards of opponents' hands that the viewer may play from there.
fn mark_in_hands<L: Layout>(t: &GameTable, obs: Observation<'_, L>, objects: &mut [ObjectView]) {
    let theirs = vellum_engine::playable_from_their_hand(obs.shown(), t, obs.viewer());
    for object in objects {
        let playable = object.name.is_some()
            && L::Slot::from_num(object.slot.0).is_some_and(|slot| theirs.contains(slot));
        if object.playable_from_their_hand != playable {
            object.playable_from_their_hand = playable;
        }
    }
}

/// Marks the graveyard card in `slot` as one that may be cast from there or not, as one whose
/// half with aftermath is all that may be, and as one with escape or not: Underworld Breach gives the cards escape while none of them changes.
fn mark_in_graveyard<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    [castable, aftermath]: [bool; 2],
    object: &mut ObjectView,
) {
    if object.only_aftermath != aftermath {
        object.only_aftermath = aftermath;
    }
    if object.castable_from_graveyard != castable {
        object.castable_from_graveyard = castable;
    }
    let escape = super::super::escape::of(t, obs, slot);
    if object.escape != escape {
        object.escape = escape;
    }
}

/// The cards each player may play from their own graveyard, or the viewer alone from a shared
/// one, and those of them whose half with aftermath is all that may be cast.
fn playable_graveyards<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
) -> [vellum_engine::Bitboard<L::Slot>; 2] {
    let state = obs.shown();
    let of = |player| {
        let playable = vellum_engine::castable_from_graveyard(state, t, player);
        let aftermath = playable
            .filter(|slot| vellum_engine::only_aftermath_from_graveyard(state, t, player, slot));
        [playable, aftermath]
    };
    let mut graveyards = of(obs.viewer());
    if !state.shares_zones() {
        for opponent in state.opponents_of(obs.viewer()).in_seat_order() {
            for (all, theirs) in graveyards.iter_mut().zip(of(opponent)) {
                *all |= theirs;
            }
        }
    }
    graveyards
}

/// Mark only the current top, including a shared library. During a cast or a land play
/// the new top can still be hidden (see [CR 401.5](https://yawgatog.com/resources/magic-rules/#R4015):
/// "the new top card won't be revealed and can't be looked at until the spell becomes cast").
fn mark_revealed_tops<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    objects: &mut [ObjectView],
) {
    let state = obs.shown();
    let rules = t.rules_of(RuleKind::Player);
    let mut tops = vellum_engine::Bitboard::EMPTY;
    for player in state.players().in_seat_order() {
        let reveals = state.rules_for(player).common(rules).iter().any(|id| {
            matches!(t.rule(id).what, vellum_card::Governed::Player(changes)
                if changes.contains(vellum_card::PlayerRules::TOP_CARD_REVEALED))
        });
        if reveals
            && let Some(&top) = obs.library(player).last()
            && state.players().in_seat_order().all(|p| state.knows(p, top))
        {
            tops.insert(top);
        }
    }
    for object in objects {
        let revealed = object.name.is_some()
            && L::Slot::from_num(object.slot.0).is_some_and(|slot| tops.contains(slot));
        if object.revealed_top != revealed {
            object.revealed_top = revealed;
        }
    }
}
