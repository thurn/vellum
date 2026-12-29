//! The type line of a card that is every creature type.

use vellum_engine::card::{BasicLandTypes, Face, Keywords, Subtype, Subtypes, Types, Words};
use vellum_engine::{GameSubtypes, GameTable, Layout, Observation, Zone};

use super::rules_text::{printed_type_line, type_line_face};

/// The card types whose subtypes are the creature types (see CR 205.3m).
const CREATURE_TYPES: Types = Types::CREATURE.union(Types::KINDRED);

/// Marks "(All)" or "All creature types", and "All nonbasic land types" or "All land types", on
/// `type_line` when applicable. The creature types come first, so that "(All)" follows the
/// creature type it belongs to.
pub(super) fn mark_all_types<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    type_line: &mut Option<String>,
) {
    mark_every_creature_type(t, obs, slot, type_line);
    mark_every_nonbasic_land_type(t, obs, slot, type_line);
}

/// The subtypes to show on a permanent's effective type line, omitting arbitrary deck-numbered
/// creature or nonbasic land subtypes when the permanent has all of them. The creature types it
/// has by name stay.
pub(super) fn shown_subtypes<'a, L: Layout>(
    t: &'a GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> impl Iterator<Item = Subtype> + 'a {
    let subtypes = obs.derived(slot).subtypes;
    let every_creature_type = subtypes.every_creature_type();
    let named = if every_creature_type {
        named_creature_types(t, obs, slot)
    } else {
        Vec::new()
    };
    let every_nonbasic = subtypes.every_nonbasic_land_type();
    let every_land_type = every_land_type(t, obs, slot);
    (subtypes.iter(t.subtypes()))
        .filter(move |&s| {
            !(every_creature_type && s.card_type().intersects(CREATURE_TYPES)
                || every_nonbasic
                    && s.card_type().intersects(Types::LAND)
                    && (every_land_type || BasicLandTypes::of_subtype(s).is_none()))
        })
        .chain(named)
}

/// The creature types that the permanent in `slot`, which is every creature type, has by name: a
/// Grizzly Bears that Maskwood Nexus makes every creature type is still named a Bear, and a
/// changeling is named by the type that its card prints, a Shapeshifter.
fn named_creature_types<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Vec<Subtype> {
    let subtypes = obs.derived(slot).subtypes;
    let object = obs.object(slot);
    if let Some(def) = obs.card(slot).map(|card| t.def(card))
        && prints_every_creature_type(def.face(object.face()))
    {
        // The game's numbers leave out the one that such a face prints.
        let printed = printed_type_line(type_line_face(def, object.face()));
        return (Subtype::ALL.iter().copied())
            .filter(|s| s.card_type().intersects(CREATURE_TYPES))
            .filter(|s| printed.split_whitespace().any(|word| word == s.name()))
            .collect();
    }
    (subtypes.iter(t.subtypes()))
        .filter(|s| s.card_type().intersects(CREATURE_TYPES))
        .filter(|&s| (GameSubtypes::NONE.with(t.subtypes(), s)).intersects(subtypes))
        .collect()
}

/// Whether `face` is every creature type by its own keyword or words.
fn prints_every_creature_type(face: &Face) -> bool {
    face.keywords.intersects(Keywords::CHANGELING)
        || (face.subtypes.read(&Words::NONE)).contains_all(Subtypes::every(Types::CREATURE))
}

/// Whether the permanent in `slot` has the five basic land types and every nonbasic one (see
/// CR 205.3i).
fn every_land_type<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let subtypes = obs.derived(slot).subtypes;
    subtypes.every_nonbasic_land_type()
        && (BasicLandTypes::ALL.subtypes()).all(|s| subtypes.contains(t.subtypes(), s))
}

/// Adds "(All)" to the type line of a face-up object in `slot` that is every creature type, after
/// the creature type it has by name, as Arena does for a changeling (`1y3mXeCC8tw 21:53`). One
/// with no creature type by name, such as an animated land, gets "All creature types" instead.
///
/// It applies in every zone ([CR 702.73a](https://yawgatog.com/resources/magic-rules/#R70273a)):
/// "Changeling is a characteristic-defining ability. “Changeling” means “This object is every
/// creature type.” This ability works everywhere, even outside the game." On the battlefield
/// another effect can replace those types, so the line follows the permanent's current ones.
/// A card that says the ability in words, as Mistform Ultimus does, has no keyword, but its face
/// prints every creature type as a changeling's does. A permanent that another object makes every
/// creature type, as Maskwood Nexus does, has neither and is marked in the same way.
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
    let on_battlefield = object.zone() == Zone::Battlefield && !object.is_phased_out();
    let has_all = if on_battlefield {
        obs.derived(slot).subtypes.every_creature_type()
    } else {
        prints_every_creature_type(face)
    };
    if !has_all {
        return;
    }
    let line =
        type_line.get_or_insert_with(|| printed_type_line(type_line_face(def, object.face())));
    if on_battlefield && named_creature_types(t, obs, slot).is_empty() {
        line.push_str(if line.contains(" — ") {
            ", "
        } else {
            " — "
        });
        line.push_str("All creature types");
    } else {
        line.push_str(" (All)");
    }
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
