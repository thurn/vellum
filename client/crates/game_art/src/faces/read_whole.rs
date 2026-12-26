//! The faces the client asks for at full size (`FaceList::read_whole`).

use kit_ui::input::FaceId;
use vellum_protocol::protocol::{PlayerView, StackItem, ZoneName};

use super::{CARD_BACK, FaceList, in_hand_fan};

/// The most faces the stack and the hands ask for at full size (`FaceList::read_whole`). The
/// full-size array holds 16 layers, and the rest stay free for the cards being read otherwise:
/// the card under the pointer, the inspector and a prompt's cards.
pub const READ_WHOLE: usize = 10;

/// The faces `FaceList::read_whole` lists, in a fixed array so that listing them allocates
/// nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadWhole {
    pub(super) faces: [FaceId; READ_WHOLE + 1],
    pub(super) len: usize,
}

impl ReadWhole {
    /// The faces, the card back first.
    #[must_use]
    pub fn faces(&self) -> &[FaceId] {
        &self.faces[..self.len]
    }
}

impl FaceList {
    /// The faces of the cards `view` shows at full frame rather than battlefield frame: the
    /// spells and abilities on the stack, top first, then the face-up cards in the hands, after
    /// the card back when there are any. Each face is listed once, and at most [`READ_WHOLE`]
    /// besides the card back are. The client asks for them at full size (`Faces::want_full`),
    /// so that these cards show their cost, type line and rules text. Allocates nothing: the
    /// client lists them whenever it rebuilds its screen.
    #[must_use]
    pub fn read_whole(&self, view: &PlayerView) -> ReadWhole {
        let mut faces = ReadWhole {
            faces: [CARD_BACK; READ_WHOLE + 1],
            len: 1,
        };
        let mut add = |face: Option<FaceId>| {
            if let Some(face) = face
                && faces.len <= READ_WHOLE
                && !faces.faces().contains(&face)
            {
                faces.faces[faces.len] = face;
                faces.len += 1;
            }
        };
        for item in view.stack_with_resolving().rev() {
            match item {
                StackItem::Spell { slot, .. } => {
                    let object = view.objects.iter().find(|object| object.slot == *slot);
                    add(object.and_then(|object| self.find_object_in_view(object, view)));
                }
                StackItem::Ability {
                    name,
                    triggered,
                    nth,
                    text,
                    chapters,
                    speed,
                    ..
                } => {
                    let printing = view.ability_printing(item);
                    let said = (text.as_deref(), *speed);
                    add(self.ability_face(name, printing, *triggered, *nth, said));
                    if chapters.is_some() {
                        add(self.scroll(name, printing));
                    }
                }
            }
        }
        for object in (view.objects.iter()).filter(|o| o.zone == ZoneName::Hand || in_hand_fan(o)) {
            add(self.find_object(object));
        }
        // A card drawn from the full-size array takes its back from there too, so the card
        // back leads the list when there are any others.
        if faces.len == 1 {
            faces.len = 0;
        }
        faces
    }
}
