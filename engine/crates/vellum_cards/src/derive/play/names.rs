//! Which of a run's actions name the card under test, and how an opening's action is
//! labelled.

use vellum_engine::card::{CardDef, FaceIx, ObjectAbility};
use vellum_scenario::Action;

/// Whether `action` plays the card named `card` or activates one of its abilities, which may
/// put nothing on the stack: a land, or a mana ability.
pub(super) fn names_card(action: Action, def: &CardDef) -> bool {
    match action {
        Action::PlayLand { card, .. }
        | Action::Cast { card, .. }
        | Action::Activate { card, .. }
        | Action::TurnFaceUp { card, .. }
        | Action::PlotTop { card, .. }
        | Action::CancelDelayed { card, .. }
        | Action::EndEffect { card, .. }
        | Action::Unlock { card, .. } => is(def, card),
        _ => false,
    }
}

/// Whether `name` is `def`'s name or a face's, which a transformed permanent is known by
/// (CR 712.6d).
pub(super) fn is(def: &CardDef, name: &str) -> bool {
    name == def.name || def.faces.iter().any(|face| face.name == name)
}

/// How an opening's action naming the card `card` is labelled, or `None` for one that names
/// another card.
/// The label of an opening that takes `action` on `def` or on the library's `top` card.
pub(super) fn label(action: Action, def: &CardDef, top: Option<&str>) -> Option<String> {
    let card = |c: &str| is(def, c);
    let label = match action {
        Action::PlayLand { card: c, .. } | Action::Cast { card: c, .. } if top == Some(c) => {
            format!("play {c} from the top of the library")
        }
        Action::PlayLand { card: c, .. } if card(c) => "play".to_owned(),
        Action::Cast {
            card: c,
            face,
            costs,
            ..
        } if card(c) => {
            if face == FaceIx::FUSED {
                return Some("cast fused".to_owned());
            }
            let face = if face == FaceIx::FRONT {
                String::new()
            } else if def.face(face).is_bestowed() {
                " bestowed".to_owned()
            } else {
                " back face".to_owned()
            };
            let costs = if costs.is_empty() {
                String::new()
            } else {
                format!(" with options {:b}", costs.bits())
            };
            format!("cast{face}{costs}")
        }
        Action::Activate {
            card: c, ability, ..
        } if card(c) => match ability {
            ObjectAbility::Own(i) => format!("activate ability {}", i.index()),
            ObjectAbility::Granted(k) | ObjectAbility::CardGrant(k) => {
                format!("activate granted ability {k}")
            }
            ObjectAbility::Merged(place, i) => {
                format!("activate ability {} of merged card {place}", i.index())
            }
            ObjectAbility::Lent(row, k) => format!("activate lent ability {k} of row {row}"),
        },
        Action::TurnFaceUp { card: c, .. } if card(c) => "turn face up".to_owned(),
        Action::CancelDelayed { card: c, .. } if card(c) => {
            "pay for its delayed ability".to_owned()
        }
        Action::EndEffect { card: c, .. } if card(c) => "pay to end its effect".to_owned(),
        Action::PlotTop { card: c, .. } if card(c) => "plot from the library".to_owned(),
        Action::Unlock { card: c, door, .. } if card(c) => format!("unlock {door}"),
        // A face-down partner the position holds beside the card (`with_face_down_partner`).
        Action::TurnFaceUp { card: c, .. } => format!("turn {c} face up"),
        _ => return None,
    };
    Some(label)
}
