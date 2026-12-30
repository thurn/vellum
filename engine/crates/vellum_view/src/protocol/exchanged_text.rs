//! The words in the text box of a permanent that exchanged it with another's.

use vellum_card_text::{render_ability_of_read, render_face_read};
use vellum_engine::card::{FaceAbility, FaceIx, Keywords, Words};
use vellum_engine::state::StackEntry;
use vellum_engine::subtypes::GameSubtypes;
use vellum_engine::{GameTable, Layout, Observation};

use super::rules_text::{printed_text, unprinted_read};

/// The rules text that the permanent in `slot` took in an exchange of text boxes, which it shows in
/// place of its own: empty for the text of a card with none. Where the text names the card it was
/// printed on it means the object it is on now (see
/// [CR 201.5](https://yawgatog.com/resources/magic-rules/#R2015)), so it says this one's name. None
/// for an object with its own text.
pub(super) fn shown<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<String> {
    let text = obs.exchanged_text(slot)?;
    let words = obs.words_of(slot);
    let name = obs.shown().permanent_name(t, slot);
    let named = |from: &str, said: String| renamed(&said, from, name);
    let faces = text.merged_faces(t).filter_map(|(card, face)| {
        let def = t.def(card);
        let said = (words
            .is_none()
            .then(|| printed_text(def.face_name(face)))
            .flatten())
        .unwrap_or_else(|| render_face_read(def, face, &words));
        (!said.is_empty()).then(|| named(def.face_name(face), said))
    });
    let given = text.given_abilities(t).filter_map(|(card, face, grant)| {
        let said = unprinted_read(t, card, face, FaceAbility::Grant(grant), &words)?;
        Some(named(t.def(card).face_name(face), said))
    });
    Some(faces.chain(given).collect::<Vec<_>>().join("\n"))
}

/// The words of one ability of the text that the permanent in `slot` took in an exchange, `of` a
/// card, its face and the ability's place there: the shown card prints no such line. None for an
/// ability of an object with its own text, and for one that another effect granted.
pub(super) fn ability<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    of: (L::Card, FaceIx, FaceAbility),
    words: &Words,
) -> Option<String> {
    let (card, face, place) = of;
    let text = obs.exchanged_text(slot)?;
    text.merged_faces(t).find(|&whole| whole == (card, face))?;
    if !matches!(place, FaceAbility::Own(_)) {
        return None;
    }
    let def = t.def(card);
    let said = render_ability_of_read(def, face, def.face(face).ability(place), words);
    let name = obs.shown().permanent_name(t, slot);
    Some(renamed(&said, def.face_name(face), name))
}

/// [`ability`] for the ability `at`, by its face and its place there, that `entry` on the stack is,
/// while its source is still the same object.
pub(super) fn on_the_stack<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    entry: &StackEntry<L>,
    (face, place): (FaceIx, FaceAbility),
    words: &Words,
) -> Option<String> {
    let source = (entry.source()).filter(|&source| obs.shown().is_current(source))?;
    ability(t, obs, source.slot, (entry.card(), face, place), words)
}

/// The text changes that what is printed on the object in `slot` is read through: with exchanged
/// text, those of its type line alone, since the rest of its face shows the text it took.
pub(super) fn words_of_the_face<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> Words {
    if obs.exchanged_text(slot).is_some() {
        obs.type_line_words(slot)
    } else {
        obs.words_of(slot)
    }
}

/// `printed`, the subtypes the permanent in `slot` has before type-changing effects, without every
/// creature type if its changeling went with its text box.
pub(super) fn left_on_the_type_line<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    printed: GameSubtypes,
) -> GameSubtypes {
    if obs.exchanged_text(slot).is_some() {
        printed.without_printed_changeling(t.subtypes())
    } else {
        printed
    }
}

/// The keywords in the text box of the permanent in `slot`: those of its face, or of the text it
/// took in an exchange. None for one that is face down with a text of its own.
pub(super) fn own_keywords<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Keywords {
    if let Some(text) = obs.exchanged_text(slot) {
        return text.keywords(t);
    }
    let face: FaceIx = obs.object(slot).face();
    (!face.is_face_down())
        .then(|| obs.card(slot))
        .flatten()
        .map_or(Keywords::NONE, |card| t.def(card).face(face).keywords)
}

/// `text` with the name `from` of the card it was printed on, and the short form of a legendary
/// card's name before its comma, replaced by `to`.
fn renamed(text: &str, from: &str, to: &str) -> String {
    if from.is_empty() || from == to {
        return text.to_owned();
    }
    let whole = text.replace(from, to);
    match from.split_once(", ") {
        Some((short, _)) => whole.replace(short, to),
        None => whole,
    }
}
