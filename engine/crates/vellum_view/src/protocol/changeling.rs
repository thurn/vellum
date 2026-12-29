//! The type line of a card that is every creature type.

use vellum_engine::card::{Keywords, Subtypes, Types, Words};
use vellum_engine::{GameTable, Layout, Observation, Zone};

use super::rules_text::{printed_type_line, type_line_face};

/// Adds "(All)" to the type line of a face-up changeling in `slot`, after its printed subtype,
/// as Arena does (`1y3mXeCC8tw 21:53`).
///
/// It applies in every zone ([CR 702.73a](https://yawgatog.com/resources/magic-rules/#R70273a)):
/// "Changeling is a characteristic-defining ability. “Changeling” means “This object is every
/// creature type.” This ability works everywhere, even outside the game." On the battlefield
/// another effect can replace those types, so the line follows the permanent's current ones.
/// A card that says the ability in words, as Mistform Ultimus does, has no keyword, but its face
/// prints every creature type as a changeling's does.
pub(super) fn mark_every_creature_type<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    type_line: &mut Option<String>,
) {
    let object = obs.object(slot);
    if object.face().is_face_down() {
        return;
    }
    let Some(card) = obs.card(slot) else { return };
    let def = t.def(card);
    let face = def.face(object.face());
    if !face.keywords.intersects(Keywords::CHANGELING)
        && !(face.subtypes.read(&Words::NONE)).contains_all(Subtypes::every(Types::CREATURE))
    {
        return;
    }
    let on_battlefield = object.zone() == Zone::Battlefield && !object.is_phased_out();
    if on_battlefield && !obs.derived(slot).subtypes.every_creature_type() {
        return;
    }
    type_line
        .get_or_insert_with(|| printed_type_line(type_line_face(def, object.face())))
        .push_str(" (All)");
}

/// Shows "All nonbasic land types" on the type line of an object that is every nonbasic land type
/// (see CR 205.3i), beside any existing subtypes instead of listing every nonbasic land type.
pub(super) fn mark_every_nonbasic_land_type<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    type_line: &mut Option<String>,
) {
    let object = obs.object(slot);
    if object.face().is_face_down() {
        return;
    }
    let Some(card) = obs.card(slot) else { return };
    let def = t.def(card);
    let on_battlefield = object.zone() == Zone::Battlefield && !object.is_phased_out();
    let has_all = if on_battlefield {
        obs.derived(slot).subtypes.every_nonbasic_land_type()
    } else {
        def.face(object.face()).abilities.iter().any(|ability| {
            ability.defines_own_subtypes()
                && ability.layer().is_some_and(|layer| {
                    layer
                        .modifications
                        .contains(&vellum_engine::card::Modification::AddEveryNonbasicLandType)
                })
        })
    };
    if !has_all {
        return;
    }
    let line =
        type_line.get_or_insert_with(|| printed_type_line(type_line_face(def, object.face())));
    if line.contains(" — ") {
        line.push_str(", All nonbasic land types");
    } else {
        line.push_str(" — All nonbasic land types");
    }
}
