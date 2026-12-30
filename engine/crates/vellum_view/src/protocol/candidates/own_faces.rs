//! What a permanent, or a card in a hand, offers of itself: its activated abilities, and the faces it
//! can be cast as.

use vellum_engine::card::{AbilityKind, FaceIx, ObjectAbility, Types};
use vellum_engine::{GameTable, Layout, Observation, Opt, Zone};
use vellum_messages::Msg;

use super::super::{CastingCost, WayKeyword, ability_order, name};

use super::{candidate, card_arg};

/// An activated ability of an object's own face that is not a mana ability, as an activation
/// of it would be offered.
pub struct OwnActivated {
    /// Its index among the face's abilities, as [`super::Candidate::Activate`] names it.
    pub ability: u8,
    /// [`super::CandidateView::nth`].
    pub nth: u8,
    /// The Class level the ability grants, when it is a level bar.
    pub level: Option<u8>,
    /// The keyword the chooser captions the ability with, where it has one.
    pub keyword: Option<WayKeyword>,
    /// What an activation of it is called.
    pub label: Msg,
}

/// Each activated ability of the face the object in `slot` has up that is not a mana
/// ability and works in the object's current zone, in the order the face lists them, whether
/// or not it may be activated now, among the abilities the viewer is allowed to use
/// ([CR 602.5](https://yawgatog.com/resources/magic-rules/#R6025): "A player can't begin to
/// activate an ability that's prohibited from being activated").
pub fn own_activated<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Vec<OwnActivated> {
    let Some(card) = obs.card(slot) else {
        return Vec::new();
    };
    let object = obs.object(slot);
    let zone = object.zone();
    let abilities = t.def(card).face(object.face()).abilities;
    let controls = zone != Zone::Battlefield || obs.controller(slot) == obs.viewer();
    (abilities.iter().enumerate())
        .filter(|(_, a)| a.kind() == AbilityKind::Activated && a.zones().contains(zone))
        .filter(|(_, a)| !a.is_for_owner() || object.owner() == Some(obs.viewer()))
        .filter(|(_, a)| {
            if controls {
                !a.is_for_opponents()
            } else {
                a.is_for_others()
            }
        })
        .map(|(i, printed)| {
            let ability = u8::try_from(i).expect("a face has fewer than 256 abilities");
            let activate = Opt::Activate {
                slot,
                ability: ObjectAbility::own(ability),
            };
            OwnActivated {
                ability,
                nth: ability_order(abilities, ability).1,
                level: match printed.designation() {
                    vellum_card::Designation::LevelUp(level) => Some(level),
                    _ => None,
                },
                keyword: WayKeyword::of(printed),
                label: candidate(t, obs, activate).label,
            }
        })
        .collect()
}

/// The front face of a card in hand as a way to cast or play it, whether or not priority
/// offers it now.
pub struct HandFace {
    /// Its face index, as [`super::Candidate::Cast`] names it.
    pub face: u8,
    /// What casting or playing it is called.
    pub label: Msg,
}

/// The card in `slot`'s front face as a way to cast or play it from hand, when the object is
/// in hand and the viewer knows what card it is.
pub fn hand_face<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<HandFace> {
    if obs.object(slot).zone() != Zone::Hand {
        return None;
    }
    let card = obs.card(slot)?;
    let def = t.def(card);
    let face = FaceIx::FRONT;
    let name = def.face_name(face);
    let label = if def.face(face).types.intersects(Types::LAND) {
        Msg::prompt_candidate_play_card(name)
    } else {
        Msg::prompt_candidate_cast(name)
    };
    Some(HandFace {
        face: face.get(),
        label,
    })
}

/// The face-down cast of the card in the viewer's hand in `slot`, if it has morph, megamorph or
/// disguise, and what it costs.
pub fn hand_face_down<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<(HandFace, CastingCost)> {
    if obs.object(slot).zone() != Zone::Hand {
        return None;
    }
    let (_, face) = super::super::costs::face_down_option(t, obs, slot)?;
    let name = card_arg(name(t, obs, slot));
    let label = Msg::prompt_candidate_cast_with(name, Msg::prompt_candidate_face_down());
    Some((
        HandFace {
            face: face.get(),
            label,
        },
        super::super::costs::face_down_cost(t, obs, slot),
    ))
}
