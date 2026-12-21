//! Witnesses for a look at the top of a library that chooses among the cards by a filter, as
//! Collected Company's "Put up to two creature cards with mana value 3 or less from among them
//! onto the battlefield": the top six cards hold none, one or three small creatures, so the
//! filter, the count and where the chosen cards go each change what the player can take.

use std::cell::Cell;

use vellum_card::{
    Amount, CardDef, CastingOption, Comparison, Condition, Effect, Filter, LibraryOrder,
    LibraryRest, Node, Objects, Taken, TriggerEvent,
};
use vellum_engine::Zone;

use super::Witness;
use crate::names;

/// The top six cards of player 0's library, with `creatures` among lands.
const fn top(words: &'static str, library: &'static [&'static str]) -> Witness {
    Witness {
        words,
        mine: &[],
        theirs: &[],
        hand: &[],
        theirs_graveyard: &[],
        mine_graveyard: &[],
        mine_library: library,
        prelude: &[],
    }
}

/// None, one and three creatures of mana value 1 and 2 among the top six cards.
const ELIGIBLE: [Witness; 3] = [
    top(
        "with no creature among the top six cards",
        &[names::FOREST; 6],
    ),
    top(
        "with one creature among the top six cards",
        &[
            names::FOREST,
            names::SAVANNAH_LIONS,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    ),
    top(
        "with three creatures among the top six cards",
        &[
            names::SAVANNAH_LIONS,
            names::FOREST,
            names::GRIZZLY_BEARS,
            names::FOREST,
            names::EAGER_CADET,
            names::FOREST,
        ],
    ),
];

/// The witnesses of a look that chooses by a filter or puts the cards anywhere but the hand.
/// The plain "put two of them into your hand" and "you may reveal a [filter] card from among
/// them and put it into your hand" have none here, so their earlier generated scenarios stay
/// as they were; filtered hand-bound digs are appended in [`late_library_witnesses`].
pub(super) fn library_witnesses(effect: &Effect) -> &'static [Witness] {
    match effect {
        Effect::Dig {
            take: Taken::Choose(choose),
            ..
        } if !choose.is_into_hand() && !choose.is_may_reveal_into_hand() => &ELIGIBLE,
        _ => &[],
    }
}

/// Late library witnesses for filtered digs into hand (including "you may reveal a [filter]
/// card from among them and put it into your hand"), appended after earlier scenarios so
/// existing scenario numbers stay unchanged.
pub(super) fn late_library_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let needed = Cell::new(false);
    for effect in def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::data_effects)
    {
        effect.any(&|instruction| {
            if let Effect::Dig {
                take: Taken::Choose(choose),
                ..
            } = instruction
                && (choose.is_into_hand() || choose.is_may_reveal_into_hand())
                && !matches!(choose.filter, Filter::Any)
            {
                needed.set(true);
            }
            false
        });
    }
    if needed.get() {
        ELIGIBLE.iter().collect()
    } else {
        Vec::new()
    }
}

/// Minimum library length so fixed-count library effects (`Dig`, `Mill`, `Scry`, `Surveil`,
/// `Fateseal`, and `Draw` when no empty-library rule is present) do not saturate against
/// their `N + 1` amount neighbour, and offspring enters-digs stay above randomly bottomed cards.
pub(in crate::derive) fn needed_library_len(def: &CardDef, base: usize) -> usize {
    let needed = Cell::new(base);
    let checks_empty_library = {
        let mut empty = false;
        def.walk(&mut |node| {
            if let Node::Condition(Condition::Compare(
                Amount::Count(Objects::All {
                    zone: Zone::Library,
                    ..
                }),
                Comparison::Equal,
                Amount::Fixed(0),
            )) = node
            {
                empty = true;
            }
        });
        empty
            || def
                .faces
                .iter()
                .flat_map(|face| face.abilities.iter())
                .any(|ability| ability.replacement().is_some())
    };
    let bump = |n: u8| {
        if n < u8::MAX {
            needed.set(needed.get().max((usize::from(n) + 1).min(20)));
        }
    };
    for face in def.faces {
        let has_offspring = face
            .casting
            .iter()
            .any(|option| matches!(option, CastingOption::Offspring(_)));
        for ability in face.abilities.iter().chain(face.grants) {
            let enters = has_offspring
                && ability
                    .trigger()
                    .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::Enters));
            for effect in ability.data_effects() {
                effect.any(&|instruction| {
                    match *instruction {
                        Effect::Dig {
                            look: Amount::Fixed(look),
                            rest,
                            ..
                        } => {
                            if enters && matches!(rest, LibraryRest::Bottom(LibraryOrder::Random)) {
                                needed.set(needed.get().max(2 * usize::from(look)));
                            }
                            bump(look);
                        }
                        Effect::Mill {
                            count: Amount::Fixed(n),
                            ..
                        }
                        | Effect::Scry {
                            count: Amount::Fixed(n),
                            ..
                        }
                        | Effect::Surveil {
                            count: Amount::Fixed(n),
                            ..
                        }
                        | Effect::Fateseal {
                            count: Amount::Fixed(n),
                            ..
                        } => bump(n),
                        Effect::Draw {
                            count: Amount::Fixed(n),
                            ..
                        } if !checks_empty_library => bump(n),
                        _ => {}
                    }
                    false
                });
            }
        }
    }
    needed.get()
}
