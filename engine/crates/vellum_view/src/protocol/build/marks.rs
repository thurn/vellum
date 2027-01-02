//! What a view marks on its objects once all of them are drawn: the cards a player may play
//! from a graveyard, exile or an opponent's hand, and the library cards that are revealed.

use vellum_card::{Assigns, Governed};
use vellum_engine::card::Types;
use vellum_engine::sorting;
use vellum_engine::state::State;
use vellum_engine::state::{Duration, Permission, RuleKind};
use vellum_engine::{GameTable, Layout, Observation, SlotId, Zone};

use super::super::{CastDuration, ExileCastKind, ExileStatus, ObjectView, Side, ZoneName};
use super::players::side;

/// Marks the permanents that a resolved effect makes assign no combat damage. A game whose cards
/// have no such rule reads nothing, and a cached permanent is copied only if its mark changed.
pub(super) fn mark_no_combat_damage<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    objects: &mut [ObjectView],
) {
    if t.rules_of(RuleKind::AssignsCombatDamage).is_empty() {
        return;
    }
    for object in objects {
        if object.zone == ZoneName::Battlefield
            && let Some(slot) = L::Slot::from_num(object.slot.0)
        {
            let marked = assigns_no_combat_damage(t, obs, slot);
            if object.assigns_no_combat_damage != marked {
                object.assigns_no_combat_damage = marked;
            }
        }
    }
}

/// Whether a resolved effect says that the permanent in `slot` assigns no combat damage, in place
/// of [CR 510.1a](https://yawgatog.com/resources/magic-rules/#R5101a): "Each attacking creature
/// and each blocking creature assigns combat damage equal to its power."
fn assigns_no_combat_damage<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> bool {
    let s = obs.shown();
    s.effect_rule_ids_on(s.object_ref(slot)).any(|id| {
        matches!(
            t.rule(id).what,
            Governed::AssignsCombatDamage {
                by: Assigns::Nothing,
                ..
            }
        )
    })
}

/// Avoid copying a cached permanent when its shield has not changed.
fn mark_shield(object: &mut ObjectView, marked: bool) {
    if object.shielded != marked {
        object.shielded = marked;
    }
}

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
/// Arena shows an opponent's public card they may play this turn in their hand row
/// (Irascible Wolverine, `KjeB9GiU-3c` 52:21.5). It shows an adventure there too (Virtue of Loyalty,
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
    shielded: vellum_engine::Bitboard<L::Slot>,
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
    let mut exile = vellum_engine::castable_from_exile(state, t, obs.viewer());
    let mut exile_later = vellum_engine::Bitboard::EMPTY;
    let mut exile_eot = vellum_engine::Bitboard::EMPTY;
    let mut exile_adventure = vellum_engine::Bitboard::EMPTY;
    let mut opponent_permissions = Vec::new();
    let mut exile_warp = vellum_engine::Bitboard::EMPTY;
    let mut exile_airbent = vellum_engine::Bitboard::EMPTY;
    let mut exile_plotted = vellum_engine::Bitboard::EMPTY;
    let mut exile_foretold = vellum_engine::Bitboard::EMPTY;
    for permission in obs.cast_permissions() {
        let (slot, terms) = (permission.card.slot, permission.terms);
        // A plotted card wears its badge for every viewer, since it is face up (CR 702.170a). A
        // foretold card wears its label for its owner alone, since an opponent does not know its
        // face (CR 702.143a: it is exiled face down).
        if state.object(slot).zone() != Zone::Exile || !obs.knows(slot) {
            continue;
        }
        match terms.status {
            vellum_card::PermitStatus::Plotted => exile_plotted.insert(slot),
            status if status.is_foretold() && terms.player == obs.viewer() => {
                exile_foretold.insert(slot);
            }
            _ => {}
        }
        if let Some(def) = state.card_def(t, slot)
            && has_permitted_face(state, t, def, slot, terms)
        {
            let this_turn = permission.duration == Duration::EndOfTurn;
            if this_turn {
                exile_eot.insert(slot);
            }
            // Airbend exiles the card face up, so its opponents see the badge too.
            if terms.is_airbent() {
                exile_airbent.insert(slot);
            }
            let available = terms.available_on(obs.turn())
                && vellum_engine::permission_met(state, t, &permission);
            if terms.player == obs.viewer() {
                if available {
                    exile.insert(slot);
                } else {
                    exile_later.insert(slot);
                }
                if terms.on_adventure() {
                    exile_adventure.insert(slot);
                } else if terms.status == vellum_card::PermitStatus::Warped {
                    exile_warp.insert(slot);
                }
            } else if !state.shares_zones()
                && (terms.on_adventure() || (terms.plays_land() && this_turn && available))
            {
                if terms.on_adventure() {
                    exile_adventure.insert(slot);
                }
                opponent_permissions.push((slot, side(obs, terms.player)));
            }
        }
    }
    mark_prepare_copies(obs, &mut exile, &mut opponent_permissions);
    exile_later &= !exile;
    for object in objects {
        if let Some(slot) = L::Slot::from_num(object.slot.0) {
            if object.zone == ZoneName::Battlefield {
                mark_shield(object, shielded.contains(slot));
            }
            if object.zone == ZoneName::Graveyard {
                let castable = [graveyard, aftermath].map(|cards| cards.contains(slot));
                mark_in_graveyard(t, obs, slot, castable, object);
            }
            if object.zone == ZoneName::Exile {
                object.castable_from_exile = exile.contains(slot);
                object.castable_from_exile_later = exile_later.contains(slot);
                if !object.castable_from_exile && !object.castable_from_exile_later {
                    object.opponent_exile_player = (opponent_permissions.iter())
                        .find(|&&(on, _)| on == slot)
                        .map(|&(_, player)| player);
                }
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

/// Marks each prepare spell copy for its prepared permanent's current controller, who need not
/// own it, so the table shows it in that player's hand row. No cast permission covers it (see
/// [CR 723.3c](https://yawgatog.com/resources/magic-rules/#R7233c): "For as long as the copy
/// remains in exile, the prepared permanent’s controller may cast the copy."). The copy is
/// public, so every other seat sees it in that controller's row too.
fn mark_prepare_copies<L: Layout>(
    obs: Observation<'_, L>,
    exile: &mut vellum_engine::Bitboard<L::Slot>,
    opponent_permissions: &mut Vec<(L::Slot, Side)>,
) {
    let state = obs.shown();
    for player in state.players().in_seat_order() {
        let copies = state.prepare_spells_for(player);
        if player == obs.viewer() {
            *exile |= copies;
        } else {
            let theirs = state.unstacked(copies).sorted(|copy| copy);
            opponent_permissions.extend(theirs.into_iter().map(|copy| (copy, side(obs, player))));
        }
    }
}

/// The fan shows a play permission even after the last land play. The priority prompt
/// decides whether to outline the card. A cast-only permission never covers a land face.
fn has_permitted_face<L: Layout>(
    state: &State<L>,
    t: &GameTable,
    def: &vellum_card::CardDef,
    slot: L::Slot,
    terms: Permission<L>,
) -> bool {
    def.face_ixs().any(|ix| {
        let face = def.face(ix);
        face.playable()
            && if face.types.intersects(Types::LAND) {
                terms.plays_land()
            } else {
                vellum_engine::allows_face(state, t, &terms, slot, ix)
            }
    })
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
