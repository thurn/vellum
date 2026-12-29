//! What a view shows of cards outside the zones it always draws: those a player may bring in, and
//! the copies and emblems a decision offers.

use super::super::{ObjectView, ZoneName};
use super::drawn::Drawing;
use super::{Moment, chosen_outside, slots_by_id};
use vellum_engine::card::Purpose;
use vellum_engine::table::Capability;
use vellum_engine::{Choice, Layout, Opt, Seat, Zone, ZoneKey};

/// The objects of the view that no list of a zone holds: a copy the viewer is asked to cast
/// ([`offered_copy`]), the emblems they are asked to choose among ([`offered_emblems`]) and the
/// cards they may play from outside the game ([`playable_from_outside`]), with the revealed cards
/// outside the game that they are asked to choose among ([`chosen_outside`]).
pub(super) fn outside_the_game<L: Layout>(
    drawing: &Drawing<'_, L>,
    moment: Moment<'_, L>,
) -> Vec<ObjectView> {
    let mut objects = offered_copy(drawing, moment);
    objects.extend(offered_emblems(drawing, moment));
    objects.extend(playable_from_outside(drawing));
    let held: Vec<_> = objects.iter().map(|object| object.slot).collect();
    objects.extend(chosen_outside::chosen_outside(drawing, moment, &held));
    objects
}

/// The cards the viewer may play from outside the game now, which the table shows beside their hand.
/// No opponent is shown those that another player may play.
pub(super) fn playable_from_outside<L: Layout>(drawing: &Drawing<'_, L>) -> Vec<ObjectView> {
    let Drawing { t, obs, .. } = *drawing;
    if !t.can(Capability::OffersSideboard) {
        return Vec::new();
    }
    let offered = slots_by_id(obs.shown().offered_sideboard(obs.viewer()));
    offered.map(|slot| drawing.object(slot)).collect()
}

/// The objects of `p` in the zones with no order, which say themselves where they are.
pub(super) fn unordered_zones<L: Layout>(
    drawing: &Drawing<'_, L>,
    p: Seat,
    objects: &mut Vec<ObjectView>,
) {
    let obs = drawing.obs;
    for slots in [Zone::Hand, Zone::Exile].map(|zone| obs.zone(ZoneKey::Of(p, zone))) {
        let slots = slots_by_id(slots);
        objects.extend(slots.map(|slot| drawing.object(slot)));
    }
    // The one ante zone is shared, and each card in it keeps its own owner (CR 400.1).
    let anted = slots_by_id(obs.ante_zone()).filter(|&slot| obs.object(slot).owner() == Some(p));
    objects.extend(anted.map(|slot| drawing.object(slot)));
}

/// The copy an open offer asks the viewer to cast, if it was made outside the game (see CR
/// 707.13): it is in no zone, so no list of a zone holds it, and the prompt holds it up.
pub(super) fn offered_copy<L: Layout>(
    drawing: &Drawing<'_, L>,
    moment: Moment<'_, L>,
) -> Vec<ObjectView> {
    let Moment::Deciding(_, d, _) = moment else {
        return Vec::new();
    };
    if d.prompt.purpose != Purpose::CastOffer {
        return Vec::new();
    }
    let outside = slots_by_id(d.about).filter(|&slot| {
        let object = drawing.obs.object(slot);
        object.zone() == Zone::Nowhere && object.is_token()
    });
    outside.map(|slot| drawing.object(slot)).collect()
}

/// The emblems that the open question offers the viewer, as the choice of which effect changes
/// damage first does (see CR 616.1). An emblem is otherwise no object the view shows, only a name
/// among its player's emblems, and the prompt needs its card to hold it up in the tray. It is drawn in
/// no zone, as an offered copy is, since a player's command zone lists cards that lie on the table
/// and the script moves.
pub(super) fn offered_emblems<L: Layout>(
    drawing: &Drawing<'_, L>,
    moment: Moment<'_, L>,
) -> Vec<ObjectView> {
    let Moment::Deciding(_, d, _) = moment else {
        return Vec::new();
    };
    let emblems = drawing.obs.shown().emblem_slots();
    if emblems.is_empty() {
        return Vec::new();
    }
    let options = (0..d.len()).filter_map(|i| d.candidates.option(Choice::at(i)));
    let offered = options.filter_map(|option| match option {
        Opt::Object(slot) if emblems.contains(slot) => Some(slot),
        _ => None,
    });
    offered
        .map(|slot| {
            let mut emblem = drawing.object(slot);
            emblem.zone = ZoneName::Nowhere;
            emblem
        })
        .collect()
}
