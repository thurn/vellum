//! Which record of a card gives the face the table draws it with.

use vellum_protocol::protocol::{ObjectView, ZoneName};

use crate::faces::{Faces, ListedFace, in_hand_fan, is_face_down_spell};

pub(super) struct CardLayers<'a> {
    pub listed: Option<&'a ListedFace>,
    pub board: Option<u16>,
    pub full: Option<[u16; 2]>,
}

/// The hand and stack can show the full face, and so can a card in the hand fan that lies in
/// another zone, such as an airbent card, whose cost only the full face has. Look up the card only once when both
/// sizes use its ordinary face. Stack spells, changed faces and specific printings have their own
/// fallback rules while the board layer loads.
pub(super) fn card_layers<'a>(
    faces: &'a Faces,
    shown: &ObjectView,
    stack_x: Option<u64>,
    full_size: bool,
) -> CardLayers<'a> {
    let full_size =
        full_size && (matches!(shown.zone, ZoneName::Hand | ZoneName::Stack) || in_hand_fan(shown));
    if full_size
        && shown.zone != ZoneName::Stack
        && shown.printing.is_none()
        && shown.token_printing.is_none()
        && shown.cost.is_none()
        && shown.type_line.is_none()
        && shown.copy_name.is_none()
        && shown.text.is_none()
        && stack_x.is_none()
        && !is_face_down_spell(shown)
        && let Some(name) = shown.printed_name()
    {
        let list = faces.list();
        let id = (list.half_shown(shown)).or_else(|| list.find_in(shown.zone, name));
        return CardLayers {
            listed: id.and_then(|id| faces.list().get(id)),
            board: id.and_then(|id| faces.board_layer_of(id)),
            full: faces.full_layers(id),
        };
    }
    let (listed, board) =
        faces.listed_board_of_with_x(shown, shown.printed_name().unwrap_or(""), stack_x);
    let full = full_size
        .then(|| faces.full_layers_of_object_with_x(shown, stack_x))
        .flatten();
    CardLayers {
        listed,
        board,
        full,
    }
}

/// The board-size layer of the face of the card `shown` records, if it has one. A card's
/// printing, or a token's, which tells apart tokens that share a name, is found first.
pub(in crate::table) fn face_of(faces: &Faces, shown: &ObjectView) -> Option<u16> {
    faces
        .listed_board_of(shown, shown.printed_name().unwrap_or(""))
        .1
}

/// What the element of the card `shown`, drawn with the face `listed`, is called: nothing for a
/// card the viewer does not know. A spell cast face down goes by its face's name for a player who
/// may not look at the card behind it.
pub(super) fn shown_name<'a>(shown: &'a ObjectView, listed: Option<&'a ListedFace>) -> &'a str {
    let stands_for = || {
        let listed = listed.filter(|_| is_face_down_spell(shown))?;
        listed.names.first().map(String::as_str)
    };
    shown.printed_name().or_else(stands_for).unwrap_or("")
}

/// The card's record before the script, `earlier`, where its face is the one to draw: where
/// `shown`, the record the frame draws it from, names no face and `earlier` does.
///
/// A card the seat stops knowing during a script, such as one from its hand or graveyard
/// shuffled into a library, keeps the face it had while it waits for its step and while it
/// moves. Its pose turns it face down as it leaves, as Arena's does (UI Conventions, "Cards
/// put into a library together"). Drawn from the later record instead, a whole hand and
/// graveyard turned into card backs where they lay as soon as the script began.
pub(super) fn kept_face<'v>(
    shown: &ObjectView,
    earlier: Option<&'v ObjectView>,
) -> Option<&'v ObjectView> {
    earlier.filter(|earlier| {
        shown.name.is_none() && earlier.name.is_some() && !is_face_down_spell(shown)
    })
}

#[cfg(test)]
mod tests {
    use vellum_protocol::protocol::{ObjectId, ObjectView, Side, ZoneName};

    use super::kept_face;

    fn record(zone: ZoneName, owner: Side, name: Option<&str>) -> ObjectView {
        let slot = ObjectId(1);
        name.map_or_else(
            || ObjectView::hidden(slot, zone, owner, owner),
            |name| ObjectView::card(slot, name, zone, owner, owner),
        )
    }

    /// Your Island shuffled into the library keeps its face until it leaves; the opponent's
    /// hand card, which you never saw, stays a back; and a card you come to know shows its
    /// new face.
    #[test]
    fn a_card_keeps_the_face_the_seat_saw_until_its_pose_turns_it_over() {
        let island = record(ZoneName::Hand, Side::YOU, Some("Island"));
        let shuffled = record(ZoneName::Library, Side::YOU, None);
        assert_eq!(kept_face(&shuffled, Some(&island)), Some(&island));

        let theirs = record(ZoneName::Hand, Side::OPPONENT, None);
        let in_library = record(ZoneName::Library, Side::OPPONENT, None);
        assert_eq!(kept_face(&in_library, Some(&theirs)), None);

        let drawn = record(ZoneName::Hand, Side::YOU, Some("Opt"));
        let unknown = record(ZoneName::Library, Side::YOU, None);
        assert_eq!(kept_face(&drawn, Some(&unknown)), None);
        assert_eq!(kept_face(&shuffled, None), None);
    }
}
