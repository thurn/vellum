//! The kinds of source that prowl asks about in a game: those with a creature type of a spell that
//! has it.
//!
//! Implements: none. Finds the state a game's cards read.

use vellum_card::{
    CardDef, ChosenKind, Condition, CostKeyword, Effect, Face, Filter, Governed, Modification,
    Objects, Subtype, Subtypes, TextWords, Types, Words,
};

use crate::filter::matches_cast_face;
use crate::ids::Seat;
use crate::subtypes::{CREATURE_TYPES, SubtypeNumbers};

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

/// Records the creature types that `modification` may give a spell, and whether it asks a player
/// to choose one.
fn note_modification(modification: &Modification, given: &mut Subtypes, chosen: &mut bool) {
    if let Modification::AddSubtypeWord(word) | Modification::SetSubtypeWord(word) = *modification {
        *given = given.with(word.read(&Words::NONE));
    } else if matches!(modification, Modification::AddEveryCreatureType) {
        *given = given.union(EVERY);
    } else if let Modification::Chosen {
        kind: ChosenKind::CreatureType,
        ..
    } = modification
    {
        *chosen = true;
    }
}

/// The creature types that the static abilities of `defs` may give a spell
/// ([`Objects::Everywhere`]), that a permission to cast from a graveyard adds to it, or that a
/// text-changing effect may turn a creature type word into, and whether one of them may be a type
/// that a player chooses.
fn given_to_spells(defs: &[&CardDef]) -> (Subtypes, bool) {
    let (mut given, mut chosen) = (Subtypes::NONE, false);
    for ability in (defs.iter().flat_map(|def| def.faces))
        .flat_map(|face| face.abilities.iter().chain(face.grants))
    {
        if let Some(spec) = ability.layer()
            && matches!(spec.affected, Objects::Everywhere(_))
        {
            for modification in spec.modifications {
                note_modification(modification, &mut given, &mut chosen);
            }
        }
        let Ok(()) = ability.try_for_each_rule(|rule| {
            if let Some(casts) = rule.what.graveyard_casts() {
                for modification in casts.changed {
                    note_modification(modification, &mut given, &mut chosen);
                }
            }
            Ok::<(), core::convert::Infallible>(())
        });
        if !chosen {
            chosen = ability.data_effects().any(|effect| {
                effect.any(&|inner| {
                    matches!(
                        inner,
                        Effect::ChangeText {
                            words: TextWords::CreatureTypesButWall | TextWords::CreatureTypesTo(_),
                            ..
                        }
                    )
                })
            });
        }
    }
    (given, chosen)
}

/// What the spells of a game may ask of the sources that dealt combat damage, for a cost whose
/// condition is [`Condition::DealtCombatDamageWithTypeOfThis`].
#[derive(Default)]
pub(super) struct Asked {
    /// The filter of each kind of source, each once.
    pub(super) filters: Vec<&'static Filter>,
    /// Whether a spell may share with a source a creature type that no card of the game names
    /// ([`crate::subtypes::GameSubtypes::unnamed_creature_type`]), which no filter finds.
    pub(super) unnamed: bool,
}

/// What the spells in a game of `defs`, whose subtypes `numbers` numbers, may ask of the sources of
/// combat damage. The condition names no filter, so walking it finds none.
///
/// These are the creature types printed on each face that prints such a cost, and on each face that a
/// rule change could give one. A static ability may give those spells more types, and a type that a
/// player chooses may be any that a card of the game names, or one that none does. A spell that is
/// every creature type asks for a source with any ([`Subtype::any_creature_type`]) in place of a
/// filter for each, and shares a type that no card names with a source given one.
pub(super) fn asked_by(defs: &[&CardDef], numbers: &SubtypeNumbers) -> Asked {
    let prints = |face: &Face| {
        (face.casting.iter())
            .filter_map(|option| option.cost_keyword())
            .any(asks_own_types)
    };
    let faces = || defs.iter().flat_map(|def| def.faces);
    let spells: Vec<Filter> = defs.iter().flat_map(|def| given_to(def)).collect();
    if spells.is_empty() && !faces().any(prints) {
        return Asked::default();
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
        // Those that only a rules text names, as a card that creates a token does.
        (numbers.creature_types()).for_each(|(_, subtype)| add(Subtypes::of(&[subtype])));
    }
    Asked {
        unnamed: chosen || asked.contains(&Subtype::any_creature_type()),
        filters: asked,
    }
}
