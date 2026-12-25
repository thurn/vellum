//! Witnesses for a look at the top of a library that chooses among the cards by a filter, as
//! Collected Company's "Put up to two creature cards with mana value 3 or less from among them
//! onto the battlefield": the top six cards hold none, one or three small creatures, so the
//! filter, the count and where the chosen cards go each change what the player can take.

use std::cell::Cell;

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, CastingOption, Comparison, Condition, Effect,
    FaceIx, Filter, LibraryOrder, LibraryRest, Node, Objects, Players, Stat, Subject, Subtype,
    Taken, TriggerEvent, TurnStep,
};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick};
use vellum_scenario_types::ME;

use super::Witness;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN, partners};
use crate::derive::recipe::{Opening, source_name};
use crate::{CARDS, names};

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
        Effect::Dig {
            take: Taken::ChooseThen(..) | Taken::ChooseThenRevealed(..),
            ..
        } => &ELIGIBLE,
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
                        Effect::Draw {
                            count: Amount::Count(_),
                            ..
                        } if !checks_empty_library => bump(10),
                        _ => {}
                    }
                    false
                });
            }
        }
    }
    needed.get()
}

const EXTRA_PLAINS: Witness = Witness {
    words: "with extra Plains",
    mine: &[Permanent::new(names::PLAINS), Permanent::new(names::PLAINS)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

const EXTRA_ISLANDS: Witness = Witness {
    words: "with extra Islands",
    mine: &[Permanent::new(names::ISLAND), Permanent::new(names::ISLAND)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

const EXTRA_SWAMPS: Witness = Witness {
    words: "with extra Swamps",
    mine: &[Permanent::new(names::SWAMP), Permanent::new(names::SWAMP)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

const EXTRA_MOUNTAINS: Witness = Witness {
    words: "with extra Mountains",
    mine: &[
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

const EXTRA_FORESTS: Witness = Witness {
    words: "with extra Forests",
    mine: &[Permanent::new(names::FOREST), Permanent::new(names::FOREST)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Extra basic lands for player 0 when `def` counts a basic land subtype on the battlefield
/// under `Players::You`, so `You` and `EachOpponent` yield different counts.
pub(super) fn late_count_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let mut out: Vec<&'static Witness> = Vec::new();
    def.walk(&mut |node| {
        let Node::Amount(Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })) = node
        else {
            return;
        };
        let (mut yours, mut subtype) = (false, None);
        filter.walk(&mut |part| match part {
            Node::Filter(Filter::Whose(Players::You)) => yours = true,
            Node::Filter(Filter::SubtypeWord(w)) => subtype = Some(w.read(&Words::NONE)),
            _ => {}
        });
        if !yours {
            return;
        }
        let witness: &'static Witness = match subtype {
            Some(Subtype::Plains) => &EXTRA_PLAINS,
            Some(Subtype::Island) => &EXTRA_ISLANDS,
            Some(Subtype::Swamp) => &EXTRA_SWAMPS,
            Some(Subtype::Mountain) => &EXTRA_MOUNTAINS,
            Some(Subtype::Forest) => &EXTRA_FORESTS,
            _ => return,
        };
        if !out.iter().any(|&w| std::ptr::eq(w, witness)) {
            out.push(witness);
        }
    });
    out
}

/// Gated openings for non-subtype filtered searches and draw triggers, appended in
/// `effect_openings`.
pub(super) fn library_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    filtered_search_openings(def, out);
    draw_trigger_openings(def, out);
}

/// Search count-boundary, near-miss filter, and deep/power-filtered dig openings appended at
/// the end of `late_openings` so earlier scenario numbers stay unchanged.
pub(in crate::derive) fn boundary_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    search_boundary_openings(def, out);
    dig_boundary_openings(def, out);
}

fn stat_search_filter(ability: &Ability) -> Option<Filter> {
    let found = Cell::new(None);
    if let Behavior::Data(effect) = ability.body() {
        effect.any(&|e| {
            if let Effect::Search { filter, .. } = e
                && !matches!(filter, Filter::Any)
            {
                let (mut has_subtype, mut has_stat) = (false, false);
                filter.walk(&mut |node| match node {
                    Node::Filter(Filter::SubtypeWord(_)) => has_subtype = true,
                    Node::Filter(Filter::Stat { .. }) => has_stat = true,
                    _ => {}
                });
                if !has_subtype && has_stat {
                    found.set(Some(*filter));
                }
            }
            false
        });
    }
    found.get()
}

fn stat_search_partner(def: &CardDef, filter: Filter) -> Option<&'static str> {
    CARDS
        .cards()
        .iter()
        .copied()
        .find(|c| {
            c.name != def.name
                && partners::matches(filter, P0, &|part| {
                    partners::printed(part, Permanent::new(c.name), c.front(), Zone::Library)
                }) == Some(true)
        })
        .map(|c| c.name)
}

/// Put two cards matching a non-subtype `Effect::Search` filter (such as "a creature card
/// with mana value 6 or greater") on top of player 0's library so searching for 1 finds one
/// and leaves a second to separate `Amount::Fixed(0)` and `Amount::Fixed(2)`.
fn filtered_search_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        match place {
            Place::Hand => {
                for ability in def.front().abilities {
                    if !matches!(ability.kind(), AbilityKind::Spell | AbilityKind::Triggered) {
                        continue;
                    }
                    let Some(card) =
                        stat_search_filter(ability).and_then(|f| stat_search_partner(def, f))
                    else {
                        continue;
                    };
                    let mut opening = Opening::new(
                        def,
                        Place::Hand,
                        "cast with matching stat-filtered cards in library",
                    );
                    let setup = &mut opening.start.setup.players[P0.index()];
                    setup.library = Vec::leak([&[card, card], setup.library].concat());
                    opening.admit(def, card);
                    opening
                        .stimuli
                        .extend([Stimulus::Try(Action::cast(P0, def.name)), Stimulus::Keep]);
                    out.push(opening);
                }
            }
            Place::Battlefield(ix) => {
                let source = source_name(def, place);
                for (i, ability) in def.face(ix).abilities.iter().enumerate() {
                    let Some(card) =
                        stat_search_filter(ability).and_then(|f| stat_search_partner(def, f))
                    else {
                        continue;
                    };
                    if ability.kind() == AbilityKind::Activated
                        && let Ok(index) = u8::try_from(i)
                    {
                        let mut opening = Opening::new(
                            def,
                            place,
                            "activate with matching stat-filtered cards in library",
                        );
                        let setup = &mut opening.start.setup.players[P0.index()];
                        setup.library = Vec::leak([&[card, card], setup.library].concat());
                        opening.admit(def, card);
                        opening.stimuli.extend([
                            Stimulus::Try(Action::activate(P0, source, index)),
                            Stimulus::Keep,
                        ]);
                        out.push(opening);
                    } else if ability.trigger().is_some_and(|t| {
                        matches!(t.subject, Subject::This)
                            && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
                    }) {
                        let mut opening = Opening::new(
                            def,
                            place,
                            "die with matching stat-filtered cards in library",
                        );
                        let setup = &mut opening.start.setup.players[P0.index()];
                        setup.library = Vec::leak([&[card, card], setup.library].concat());
                        opening.admit(def, card);
                        opening.permanent(P0, names::PLAINS);
                        opening.permanent(P0, names::PLAINS);
                        opening.cast(def, P0, names::GET_LOST);
                        opening.aim(P0, source);
                        opening.stimuli.push(Stimulus::Keep);
                        out.push(opening);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Cast Divination (draw two cards) when a permanent triggers on a player drawing cards,
/// including "whenever you draw your second card each turn".
fn draw_trigger_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::DIVINATION {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let wants_draw = def.face(ix).abilities.iter().any(|a| {
            a.trigger()
                .is_some_and(|t| !t.delayed && matches!(t.event, TriggerEvent::Draws(_)))
        });
        if !wants_draw {
            continue;
        }
        let mut opening = Opening::new(def, place, "draw two cards with Divination");
        opening.permanent(P0, names::ISLAND);
        opening.permanent(P0, names::ISLAND);
        opening.permanent(P0, names::PLAINS);
        opening.cast(def, P0, names::DIVINATION);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

fn search_spec(ability: &Ability) -> Option<(Filter, usize)> {
    let found = Cell::new(None);
    for effect in ability.data_effects() {
        effect.any(&|e| {
            if let Effect::Search { filter, count, .. } = *e {
                let requested = match count {
                    Amount::Fixed(n) if n >= 1 => usize::from(n),
                    _ => 1,
                };
                found.set(Some((filter, requested)));
                return true;
            }
            false
        });
        if found.get().is_some() {
            break;
        }
    }
    found.get()
}

fn push_search_trigger(
    def: &'static CardDef,
    place: Place,
    face_ix: FaceIx,
    index: usize,
    ability: &Ability,
    opening: &mut Opening,
) -> bool {
    match place {
        Place::Hand => {
            if ability.kind() == AbilityKind::Spell {
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::cast_face(P0, def.name, face_ix)));
                true
            } else if ability.trigger().is_some_and(|t| {
                matches!(t.subject, Subject::This | Subject::ThisOr(_))
                    && matches!(t.event, TriggerEvent::Enters)
            }) {
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::cast(P0, def.name)));
                true
            } else {
                false
            }
        }
        Place::Battlefield(_) => {
            let source = source_name(def, place);
            if ability.kind() == AbilityKind::Activated
                && let Ok(ix) = u8::try_from(index)
            {
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::activate(P0, source, ix)));
                true
            } else if ability.trigger().is_some_and(|t| {
                matches!(t.subject, Subject::This)
                    && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
            }) {
                opening.permanent(P0, names::PLAINS);
                opening.permanent(P0, names::PLAINS);
                opening.cast(def, P0, names::GET_LOST);
                opening.aim(P0, source);
                true
            } else if ability.trigger().is_some_and(|t| {
                matches!(t.subject, Subject::This) && matches!(t.event, TriggerEvent::Attacks)
            }) {
                opening.stimuli.push(Stimulus::AttackThrough(TURN));
                true
            } else if ability.trigger().is_some_and(|t| {
                matches!(t.subject, Subject::This)
                    && matches!(t.event, TriggerEvent::DealsDamage { .. })
            }) {
                opening.start.setup.players[P1.index()].permanents = &[];
                opening.stimuli.push(Stimulus::AttackThrough(TURN));
                true
            } else if ability
                .trigger()
                .is_some_and(|t| matches!(t.event, TriggerEvent::Step(TurnStep::Upkeep)))
            {
                opening
                    .stimuli
                    .push(Stimulus::PassUntil(TURN + 2, TurnStep::Upkeep));
                true
            } else {
                false
            }
        }
        _ => false,
    }
}

/// The most distinct cards a generated library holds beside the rest of its position: a game
/// numbers 255.
const MOST_MATCHES: usize = 200;

/// Build library positions with at least `requested + 1` distinct legal matches (so searching up
/// to the permitted maximum separates `requested` from `requested - 1` and `requested + 1` and
/// rejects type-swapped filter mutants) plus a near-miss library containing only cards that fail
/// the printed filter while matching mutated filter leaves.
fn search_boundary_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let faces: Vec<FaceIx> = match place {
            Place::Hand => {
                if def.faces.len() >= 2 {
                    vec![FaceIx::FRONT, FaceIx::BACK]
                } else {
                    vec![FaceIx::FRONT]
                }
            }
            Place::Battlefield(ix) => vec![ix],
            _ => continue,
        };
        for face_ix in faces {
            for (index, ability) in def.face(face_ix).abilities.iter().enumerate() {
                let Some((filter, requested)) = search_spec(ability) else {
                    continue;
                };
                if requested < 2 && filter == Filter::Any {
                    continue;
                }
                let need = requested + 1;
                let mut matches = partners::library_matches(def, filter, need);
                // "Any number of" cards, where more match than a game holds: a few show it.
                let need = if matches.len() > MOST_MATCHES {
                    matches.truncate(3);
                    3
                } else {
                    need
                };
                if !matches.is_empty() {
                    let mut hit = Opening::new(
                        def,
                        place,
                        format!("search with {need} distinct matching cards in library"),
                    );
                    if push_search_trigger(def, place, face_ix, index, ability, &mut hit) {
                        let setup = &mut hit.start.setup.players[P0.index()];
                        let mut lib = matches.clone();
                        for &c in setup.library {
                            if !lib.contains(&c) {
                                lib.push(c);
                            }
                        }
                        setup.library = Vec::leak(lib);
                        for &card in matches.iter().take(requested) {
                            hit.stimuli.push(Stimulus::Act(
                                ME.answers(DecisionKind::ChooseUpTo, Pick::Card { card }),
                            ));
                        }
                        hit.stimuli.push(Stimulus::Keep);
                        for card in matches {
                            hit.admit(def, card);
                        }
                        out.push(hit);
                    }
                }
                if filter != Filter::Any {
                    let misses = partners::search_near_misses(def, filter);
                    if !misses.is_empty() {
                        let mut miss =
                            Opening::new(def, place, "search with only near-miss cards in library");
                        if push_search_trigger(def, place, face_ix, index, ability, &mut miss) {
                            let setup = &mut miss.start.setup.players[P0.index()];
                            setup.library = Vec::leak(misses.clone());
                            for card in misses {
                                miss.admit(def, card);
                            }
                            miss.stimuli.push(Stimulus::Keep);
                            out.push(miss);
                        }
                    }
                }
            }
        }
    }
}

pub(super) const DIG_FILLER_POOL: [&str; 12] = [
    names::PLAINS,
    names::ISLAND,
    names::SWAMP,
    names::MOUNTAIN,
    names::FOREST,
    names::SAVANNAH_LIONS,
    names::GRIZZLY_BEARS,
    names::EAGER_CADET,
    names::GRAY_OGRE,
    names::WIND_DRAKE,
    names::ORNITHOPTER,
    names::HILL_GIANT,
];

fn distinct_dig_library(
    def: &CardDef,
    lead: Option<&'static str>,
    look: usize,
) -> Vec<&'static str> {
    let mut lib: Vec<&'static str> = lead.into_iter().collect();
    for &c in &DIG_FILLER_POOL {
        if lib.len() > look {
            break;
        }
        if c != def.name && !lib.contains(&c) {
            lib.push(c);
        }
    }
    lib
}

fn dig_spec(ability: &Ability) -> Option<(usize, Option<Filter>, bool)> {
    let found = Cell::new(None);
    for effect in ability.data_effects() {
        effect.any(&|e| {
            if let Effect::Dig {
                look: Amount::Fixed(look),
                take,
                rest,
                ..
            } = *e
            {
                let filter = match take {
                    Taken::Choose(c)
                    | Taken::ChooseLooked(c)
                    | Taken::ChooseThen(_, c)
                    | Taken::ChooseThenRevealed(_, c) => Some(c.filter),
                    _ => None,
                };
                let bottom_random = matches!(rest, LibraryRest::Bottom(LibraryOrder::Random));
                found.set(Some((usize::from(look), filter, bottom_random)));
                return true;
            }
            false
        });
    }
    found.get()
}

/// Library positions for `Effect::Dig` with a power-filtered choice (such as Mayael the Anima) or
/// a look count larger than the 6-card default library (so every looked-at card has a unique name
/// and the `look`-th card can be chosen to separate `look` from `look - 1`).
fn dig_boundary_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let faces: Vec<FaceIx> = match place {
            Place::Hand => vec![FaceIx::FRONT],
            Place::Battlefield(ix) => vec![ix],
            _ => continue,
        };
        for face_ix in faces {
            for (index, ability) in def.face(face_ix).abilities.iter().enumerate() {
                let Some((look, filter, bottom_random)) = dig_spec(ability) else {
                    continue;
                };
                let power_filter = filter.filter(|f| {
                    let mut has_power = false;
                    f.walk(&mut |node| {
                        if matches!(
                            node,
                            Node::Filter(Filter::Stat {
                                stat: Stat::Power,
                                ..
                            })
                        ) {
                            has_power = true;
                        }
                    });
                    has_power
                });
                let (label, lib, pass_next_turn) = if let Some(f) = power_filter {
                    let Some(&card) = partners::library_matches(def, f, 1).first() else {
                        continue;
                    };
                    (
                        "dig with an exclusive power-filtered match on top".to_owned(),
                        distinct_dig_library(def, Some(card), look),
                        false,
                    )
                } else if look >= 4 && bottom_random {
                    let lib = distinct_dig_library(def, None, look);
                    if lib.len() <= look {
                        continue;
                    }
                    (
                        format!("dig through {look} distinct cards and draw next turn"),
                        lib,
                        true,
                    )
                } else {
                    continue;
                };
                let mut opening = Opening::new(def, place, label);
                if push_search_trigger(def, place, face_ix, index, ability, &mut opening) {
                    opening.start.setup.players[P0.index()].library = Vec::leak(lib.clone());
                    for c in lib {
                        opening.admit(def, c);
                    }
                    if pass_next_turn {
                        opening
                            .stimuli
                            .push(Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain));
                    }
                    opening.stimuli.push(Stimulus::Keep);
                    out.push(opening);
                }
            }
        }
    }
}
