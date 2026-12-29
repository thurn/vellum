//! The type line of a card that is every creature type.

use vellum_engine::card::{BasicLandTypes, Keywords, Subtypes, Types, Words};
use vellum_engine::{GameTable, Layout, Observation, Zone};

use super::rules_text::{printed_type_line, type_line_face};

/// Marks "All nonbasic land types" or "All land types" and "(All)" on `type_line` when applicable.
pub(super) fn mark_all_types<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    type_line: &mut Option<String>,
) {
    mark_every_nonbasic_land_type(t, obs, slot, type_line);
    mark_every_creature_type(t, obs, slot, type_line);
}

/// The subtypes to show on a permanent's effective type line, omitting arbitrary deck-numbered
/// creature or nonbasic land subtypes when the permanent has all of them.
pub(super) fn shown_subtypes<'a, L: Layout>(
    t: &'a GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> impl Iterator<Item = vellum_engine::card::Subtype> + 'a {
    let subtypes = obs.derived(slot).subtypes;
    let base = if subtypes.every_creature_type() {
        subtypes.without_types(t.subtypes(), Types::CREATURE.union(Types::KINDRED))
    } else {
        subtypes
    };
    let every_nonbasic = subtypes.every_nonbasic_land_type();
    let every_land_type = every_land_type(t, obs, slot);
    base.iter(t.subtypes()).filter(move |&s| {
        !(every_nonbasic
            && s.card_type().intersects(Types::LAND)
            && (every_land_type || BasicLandTypes::of_subtype(s).is_none()))
    })
}

/// Whether the permanent in `slot` has the five basic land types and every nonbasic one (see
/// CR 205.3i).
fn every_land_type<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let subtypes = obs.derived(slot).subtypes;
    subtypes.every_nonbasic_land_type()
        && (BasicLandTypes::ALL.subtypes()).all(|s| subtypes.contains(t.subtypes(), s))
}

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
/// (see CR 205.3i), beside any existing subtypes instead of listing every nonbasic land type, or
/// "All land types" for a permanent that has the five basic ones too.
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
    line.push_str(if line.contains(" — ") {
        ", "
    } else {
        " — "
    });
    line.push_str(if on_battlefield && every_land_type(t, obs, slot) {
        "All land types"
    } else {
        "All nonbasic land types"
    });
}
