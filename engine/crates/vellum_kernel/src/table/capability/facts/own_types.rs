//! The kinds of source that prowl asks about in a game: those with a creature type of a spell that
//! has it.
//!
//! Implements: none. Finds the state a game's cards read.

use vellum_card::{
    CardDef, ChosenKind, Condition, CostKeyword, Face, Filter, Governed, Modification, Objects,
    Subtype, Subtypes, Types, Words,
};

use crate::filter::matches_cast_face;
use crate::ids::Seat;
use crate::subtypes::CREATURE_TYPES;

/// Every creature type, which a changeling has.
const EVERY: Subtypes = Subtypes::every(CREATURE_TYPES);

/// Whether the cost of `keyword` may be paid only after a source that shares a creature type with
/// the spell dealt combat damage ([`Condition::DealtCombatDamageWithTypeOfThis`]).
fn asks_own_types(keyword: CostKeyword) -> bool {
    keyword.condition() == Some(&Condition::DealtCombatDamageWithTypeOfThis)
}

/// The spells that a rule change of `def` gives such a keyword ([`Governed::KeyedCost`]), as
/// "Dinosaur spells you cast have prowl {2}{R}." does.
fn given_to(def: &CardDef) -> Vec<Filter> {
    let mut found = Vec::new();
    for ability in (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants)) {
        let Ok(()) = ability.try_for_each_rule(|rule| {
            if let Governed::KeyedCost {
                spells, keyword, ..
            } = rule.what
                && asks_own_types(keyword)
            {
                found.push(spells);
            }
            Ok::<(), core::convert::Infallible>(())
        });
    }
    found
}

/// The creature types that the static abilities of `defs` may give a spell
/// ([`Objects::Everywhere`]), and whether one of them gives a type that a player chooses.
fn given_to_spells(defs: &[&CardDef]) -> (Subtypes, bool) {
    let (mut given, mut chosen) = (Subtypes::NONE, false);
    let specs = (defs.iter().flat_map(|def| def.faces))
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(vellum_card::Ability::layer)
        .filter(|spec| matches!(spec.affected, Objects::Everywhere(_)));
    for modification in specs.flat_map(|spec| spec.modifications) {
        if let Modification::AddSubtypeWord(word) | Modification::SetSubtypeWord(word) =
            *modification
        {
            given = given.with(word.read(&Words::NONE));
        } else if matches!(modification, Modification::AddEveryCreatureType) {
            given = given.union(EVERY);
        } else if let Modification::Chosen {
            kind: ChosenKind::CreatureType,
            ..
        } = modification
        {
            chosen = true;
        }
    }
    (given, chosen)
}

/// The filter of each kind of source that a spell in a game of `defs` may ask about for a cost whose
/// condition is [`Condition::DealtCombatDamageWithTypeOfThis`], each once. The condition names no
/// filter, so walking it finds none.
///
/// These are the creature types printed on each face that prints such a cost, and on each face that a
/// rule change could give one. A static ability may give those spells more types, and a type that a
/// player chooses may be any that a card of the game prints. A type that the player chooses and no
/// card prints is not among them. A spell that is every creature type asks for a source with
/// any ([`Subtype::any_creature_type`]) in place of a filter for each.
pub(super) fn asked_by(defs: &[&CardDef]) -> Vec<&'static Filter> {
    let prints = |face: &Face| {
        (face.casting.iter())
            .filter_map(|option| option.cost_keyword())
            .any(asks_own_types)
    };
    let faces = || defs.iter().flat_map(|def| def.faces);
    let spells: Vec<Filter> = defs.iter().flat_map(|def| given_to(def)).collect();
    if spells.is_empty() && !faces().any(prints) {
        return Vec::new();
    }
    let printed = |face: &Face| face.subtypes.read(&Words::NONE);
    let (given, chosen) = given_to_spells(defs);
    let most = if chosen { EVERY } else { given };
    // A static ability gives creature types only to a spell that can have them (see CR 205.3d).
    let may_be_given = |face: &Face| {
        let has = if face.types.intersects(CREATURE_TYPES) {
            most
        } else {
            Subtypes::NONE
        };
        let face = face.subtypes(printed(face).union(has));
        (spells.iter()).any(|spells| matches_cast_face(spells, &face, Seat::P0, &Words::NONE, 0))
    };
    let mut asked = Vec::new();
    let mut add = |subtypes: Subtypes| {
        let every = subtypes.contains_all(EVERY);
        let rest = if every {
            subtypes.minus(EVERY)
        } else {
            subtypes
        };
        let each = (rest.iter())
            .filter(|subtype| subtype.card_type().intersects(Types::CREATURE))
            .map(Subtype::filter);
        for filter in each.chain(every.then(Subtype::any_creature_type)) {
            if !asked.contains(&filter) {
                asked.push(filter);
            }
        }
    };
    // What static abilities give, every creature type above all, comes before what each card prints:
    // a game has room for only so many kinds ([`crate::trackers::MOST_KINDS`]).
    add(given);
    for face in faces().filter(|face| prints(face) || may_be_given(face)) {
        add(printed(face));
    }
    if chosen {
        faces().for_each(|face| add(printed(face)));
    }
    asked
}
