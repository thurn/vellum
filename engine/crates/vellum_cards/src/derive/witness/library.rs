//! Witnesses for a look at the top of a library that chooses among the cards by a filter, as
//! Collected Company's "Put up to two creature cards with mana value 3 or less from among them
//! onto the battlefield": the top six cards hold none, one or three small creatures, so the
//! filter, the count and where the chosen cards go each change what the player can take.

use std::cell::Cell;

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, CastingOption, Comparison, Condition, Effect,
    Filter, LibraryOrder, LibraryRest, Node, Objects, Players, Subject, Subtype, Taken,
    TriggerEvent,
};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, Permanent};

use super::Witness;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, partners};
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
