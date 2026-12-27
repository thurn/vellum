//! Conspire that a permanent gives the red and green instant and sorcery spells its controller casts
//! ([CR 702.78a], [CR 702.78b]): which casts it adds, what they tap, and when the copy is made.
//!
//! [CR 702.78a]: https://yawgatog.com/resources/magic-rules/#R70278a
//! [CR 702.78b]: https://yawgatog.com/resources/magic-rules/#R70278b

use vellum_card::definition::Shape;
use vellum_card::prelude::*;
use vellum_card::{CardDef, ManaCost, Modal, Mode, SpecIx};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Opt, Profile, Replay, Scratch, Step, apply,
    next,
};
use vellum_kernel::Number as _;
use vellum_kernel::event::Sink;
use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId as _};
use vellum_kernel::query::Copiable;
use vellum_kernel::zone::Place;

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);
const SPLIT_SHAPE: Shape = Shape::Split { fuse: false };
const RED_OR_GREEN: Colors = Colors::RED.union(Colors::GREEN);

/// "Each red or green instant or sorcery spell you cast has conspire."
const GIVES: &[Ability] = &[Ability::rule_change(&RuleChange::spells_have_conspire(
    Filter::All(&[Filter::Colors(RED_OR_GREEN), instant_or_sorcery()]),
))];

/// A colorless permanent that gives conspire, so that it can't be tapped for it.
static GIVER: CardDef = card(
    "Test Conspire Giver",
    &[FREE.types(Types::ENCHANTMENT).abilities(GIVES)],
);

const fn creature_of(colors: Colors) -> Face {
    Face {
        colors,
        ..FREE.types(Types::CREATURE).power_toughness(1, 9)
    }
}

/// A red creature that gives conspire.
static LEADER: CardDef = card(
    "Test Conspire Leader",
    &[creature_of(Colors::RED).abilities(GIVES)],
);
static RED: CardDef = card("Test Given Red", &[creature_of(Colors::RED)]);
static GREEN: CardDef = card("Test Given Green", &[creature_of(Colors::GREEN)]);
static BLUE: CardDef = card("Test Given Blue", &[creature_of(Colors::BLUE)]);
/// A devoid card in the game has every color outside the battlefield read through the copiable
/// values, where a split card has the colors of both halves.
static DEVOID: CardDef = card(
    "Test Given Devoid",
    &[creature_of(Colors::NONE).keywords(Keywords::DEVOID)],
);

/// "All cards that aren't on the battlefield, spells, and permanents are red in addition to their
/// other colors."
static PAINTER: CardDef = card(
    "Test Given Painter",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::Any),
            condition: None,
            modifications: &[Modification::AddColors(Colors::RED)],
        })])],
);

/// "Target player loses 1 life."
const LOSE_ONE: &[Ability] = &[Ability::spell()
    .target(&TargetSpec::player())
    .effect(&lose_life(Players::Target(SpecIx::new(0)), 1))];

/// "Target player loses 1 life." for {0}, an instant of `colors`.
const fn bolt(colors: Colors) -> Face {
    Face {
        colors,
        ..FREE.types(Types::INSTANT).abilities(LOSE_ONE)
    }
}

static RED_BOLT: CardDef = card("Test Given Red Bolt", &[bolt(Colors::RED)]);
static GREEN_BOLT: CardDef = card("Test Given Green Bolt", &[bolt(Colors::GREEN)]);
static GOLD_BOLT: CardDef = card("Test Given Gold Bolt", &[bolt(RED_OR_GREEN)]);
static BLUE_BOLT: CardDef = card("Test Given Blue Bolt", &[bolt(Colors::BLUE)]);
static GRAY_BOLT: CardDef = card("Test Given Gray Bolt", &[bolt(Colors::NONE)]);
/// "Conspire", printed.
static PRINTED: CardDef = card(
    "Test Given Printed",
    &[bolt(Colors::RED).casting(&[CastingOption::Conspire])],
);
/// "As an additional cost to cast this spell, sacrifice a creature."
static FLING: CardDef = card(
    "Test Given Fling",
    &[bolt(Colors::RED).additional_cost(&[CostPart::sacrifice(creature())])],
);
/// "Flashback {0}"
static LOOTING: CardDef = card(
    "Test Given Flashback",
    &[bolt(Colors::RED).casting(&[CastingOption::Flashback {
        cost: ManaCost::NONE,
        parts: &[],
    }])],
);
/// "Choose one — You gain 5 life; or you gain 2 life."
static MODAL: CardDef = card(
    "Test Given Modal",
    &[
        bolt(Colors::RED).abilities(&[Ability::modal(&Modal::choose_one(&[
            Mode::new(&gain_life(you(), 5), &[]),
            Mode::new(&gain_life(you(), 2), &[]),
        ]))]),
    ],
);
/// "Target player loses X life." for {X}.
static DRAIN: CardDef = card(
    "Test Given Drain",
    &[bolt(Colors::RED)
        .cost(mana("{X}"))
        .abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&Effect::LoseLife {
                player: Players::Target(SpecIx::new(0)),
                amount: Amount::X,
            })])],
);
/// "This spell deals 3 damage divided as you choose among one or two targets."
static DIVIDER: CardDef = card(
    "Test Given Divider",
    &[bolt(Colors::RED).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(1, 2))
        .effect(&deal_divided(3))])],
);
/// "Convoke. Target player loses 1 life." for {2}.
static CONVOKER: CardDef = card(
    "Test Given Convoker",
    &[bolt(Colors::RED)
        .cost(mana("{2}"))
        .keywords(Keywords::CONVOKE)],
);
/// "Delve. Target player loses 1 life." for {2}.
static DELVER: CardDef = card(
    "Test Given Delver",
    &[bolt(Colors::RED)
        .cost(mana("{2}"))
        .keywords(Keywords::DELVE)],
);
/// A red creature with "{T}: Add {R}."
static ELF: CardDef = card(
    "Test Given Elf",
    &[creature_of(Colors::RED).abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);
/// A blue creature with a red instant as its Adventure.
static ERRANT: CardDef = card_with_shape(
    "Test Given Errant",
    Shape::Adventure,
    &[
        creature_of(Colors::BLUE).for_shape(Shape::Adventure, FaceIx::FRONT),
        bolt(Colors::RED)
            .named("Test Given Errand")
            .subtypes(Subtypes::of(&[Subtype::Adventure]))
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);
/// A red instant // a blue instant.
static SPLIT: CardDef = card_with_shape(
    "Test Given Half // Test Given Other",
    SPLIT_SHAPE,
    &[
        bolt(Colors::RED)
            .named("Test Given Half")
            .for_shape(SPLIT_SHAPE, FaceIx::FRONT),
        bolt(Colors::BLUE)
            .named("Test Given Other")
            .for_shape(SPLIT_SHAPE, FaceIx::BACK),
    ],
);
/// "Counter target spell."
static COUNTER: CardDef = card(
    "Test Given Counter",
    &[bolt(Colors::BLUE).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])],
);
/// "Whenever you cast an instant or sorcery spell, you gain 1 life."
static WATCHER: CardDef = card(
    "Test Given Watcher",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
                .effect(&gain_life(you(), 1)),
        ])],
);
/// "You may cast instant and sorcery spells from your hand without paying their mana costs."
static WAIVER: CardDef = card(
    "Test Given Waiver",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::cast_without_paying(
            Players::You,
            instant_or_sorcery(),
            Some(Zone::Hand),
        ))])],
);
/// "Instant and sorcery spells you control have rebound."
static REBOUNDER: CardDef = card(
    "Test Given Rebounder",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have_rebound(
            instant_or_sorcery(),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIVER,
    &LEADER,
    &RED,
    &GREEN,
    &BLUE,
    &DEVOID,
    &PAINTER,
    &RED_BOLT,
    &GREEN_BOLT,
    &GOLD_BOLT,
    &BLUE_BOLT,
    &GRAY_BOLT,
    &PRINTED,
    &FLING,
    &LOOTING,
    &MODAL,
    &DRAIN,
    &DIVIDER,
    &CONVOKER,
    &DELVER,
    &ELF,
    &ERRANT,
    &SPLIT,
    &COUNTER,
    &WATCHER,
    &WAIVER,
    &REBOUNDER,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (5, GIVER.name),
    (1, LEADER.name),
    (8, RED.name),
    (2, GREEN.name),
    (2, BLUE.name),
    (1, DEVOID.name),
    (1, PAINTER.name),
    (1, RED_BOLT.name),
    (1, GREEN_BOLT.name),
    (1, GOLD_BOLT.name),
    (1, BLUE_BOLT.name),
    (1, GRAY_BOLT.name),
    (1, PRINTED.name),
    (1, FLING.name),
    (1, LOOTING.name),
    (1, MODAL.name),
    (1, DRAIN.name),
    (1, DIVIDER.name),
    (1, CONVOKER.name),
    (1, DELVER.name),
    (3, ELF.name),
    (1, ERRANT.name),
    (1, SPLIT.name),
    (1, COUNTER.name),
    (1, WATCHER.name),
    (1, WAIVER.name),
    (1, REBOUNDER.name),
];

/// A game in which I control `mine`.
fn game(mine: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for def in mine {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    g
}

fn permanents_named(g: &Game, name: &str) -> Vec<Slot> {
    (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.definition_name(&g.t, slot) == name)
        .collect()
}

fn tapped(g: &Game, name: &str) -> usize {
    (permanents_named(g, name).into_iter())
        .filter(|&slot| g.s.object(slot).is_tapped())
        .count()
}

fn life(g: &Game, player: Seat) -> i16 {
    g.s.player(player).life()
}

fn cast_as(slot: Slot, face: FaceIx, costs: Castings) -> Opt {
    Opt::Cast { slot, face, costs }
}

/// Casting `slot` with the one conspire that a face with no options of its own is given.
fn conspired(slot: Slot) -> Opt {
    cast_as(slot, FaceIx::FRONT, Castings::only(0))
}

/// The ways to cast `slot` that the open decision offers, by face and options.
fn ways(g: &mut Game, slot: Slot) -> Vec<(FaceIx, Castings)> {
    let d = g.current();
    let mut found: Vec<_> = (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Cast {
                slot: of,
                face,
                costs,
            }) if of == slot => Some((face, costs)),
            _ => None,
        })
        .collect();
    found.sort_by_key(|(face, costs)| (face.get(), costs.bits()));
    found
}

/// Whether the open decision offers casting the front face of `slot` for one conspire.
fn offers_conspire(g: &mut Game, slot: Slot) -> bool {
    ways(g, slot).contains(&(FaceIx::FRONT, Castings::only(0)))
}

/// Takes the cast `opt`, aims at the opponent and takes the first of every other choice, until a
/// player has priority. Returns the number of objects on the stack.
fn begin(g: &mut Game, opt: Opt) -> usize {
    g.pick(opt);
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            return g.s.stack().len();
        }
        let them = index_of(&d, Opt::Player(g.them));
        g.choose(them.unwrap_or(Choice(0)));
    }
}

/// Resolves the whole stack, taking the first of every choice, which leaves a copy its targets.
fn finish(g: &mut Game) {
    while !g.s.stack().is_empty() {
        let d = g.current();
        let pass = index_of(&d, Opt::Pass);
        g.choose(pass.unwrap_or(Choice(0)));
    }
}

#[test]
fn a_red_or_green_spell_is_given_conspire_and_copied_for_two_creatures_that_share_a_color() {
    for (bolt, creatures) in [
        (&RED_BOLT, [&RED, &RED]),
        (&GREEN_BOLT, [&GREEN, &GREEN]),
        (&GOLD_BOLT, [&RED, &GREEN]),
    ] {
        let mut g = game(&[&GIVER, creatures[0], creatures[1], &BLUE]);
        let spell = g.give(g.me, bolt.name, Zone::Hand);
        assert_eq!(begin(&mut g, conspired(spell)), 2, "the spell and its copy");
        assert_eq!(tapped(&g, RED.name) + tapped(&g, GREEN.name), 2);
        assert_eq!(tapped(&g, BLUE.name), 0);
        finish(&mut g);
        assert_eq!(life(&g, g.them), 18);
    }
}

#[test]
fn a_spell_cast_without_paying_for_it_is_not_copied() {
    let mut g = game(&[&GIVER, &RED, &RED]);
    let spell = g.give(g.me, RED_BOLT.name, Zone::Hand);
    assert_eq!(begin(&mut g, cast(spell)), 1);
    finish(&mut g);
    assert_eq!(life(&g, g.them), 19);
    assert_eq!(tapped(&g, RED.name), 0);
}

#[test]
fn a_spell_of_no_named_color_or_with_too_few_creatures_has_none() {
    for (bolt, creatures) in [
        (&BLUE_BOLT, [&BLUE, &BLUE]),
        (&GRAY_BOLT, [&DEVOID, &RED]),
        (&RED_BOLT, [&RED, &GREEN]),
        (&RED_BOLT, [&BLUE, &BLUE]),
    ] {
        let mut g = game(&[&GIVER, creatures[0], creatures[1]]);
        let spell = g.give(g.me, bolt.name, Zone::Hand);
        assert_eq!(ways(&mut g, spell), [(FaceIx::FRONT, Castings::NONE)]);
    }
}

#[test]
fn an_opponents_spell_has_none() {
    let mut g = game(&[&GIVER]);
    for _ in 0..2 {
        g.give(g.them, RED.name, Zone::Battlefield);
    }
    let spell = g.give(g.them, RED_BOLT.name, Zone::Hand);
    g.main(g.them);
    assert_eq!(ways(&mut g, spell), [(FaceIx::FRONT, Castings::NONE)]);
}

/// See CR 302.6: only a creature's own ability with {T} waits for its controller's next turn.
#[test]
fn a_creature_that_came_this_turn_and_the_giver_itself_may_be_tapped() {
    let mut g = game(&[&LEADER, &RED]);
    for name in [LEADER.name, RED.name] {
        let slot = permanents_named(&g, name)[0];
        g.s.board().set_sick(slot, true);
    }
    let spell = g.give(g.me, RED_BOLT.name, Zone::Hand);
    assert_eq!(begin(&mut g, conspired(spell)), 2);
    assert_eq!((tapped(&g, LEADER.name), tapped(&g, RED.name)), (1, 1));
}

#[test]
fn the_same_creature_is_not_tapped_for_conspire_and_for_convoke() {
    for (creatures, conspires) in [(3, false), (4, true)] {
        let mut g = game(&[&GIVER]);
        for _ in 0..creatures {
            g.give(g.me, RED.name, Zone::Battlefield);
        }
        let spell = g.give(g.me, CONVOKER.name, Zone::Hand);
        assert!(g.offers_cast(spell));
        assert_eq!(offers_conspire(&mut g, spell), conspires);
        if conspires {
            assert_eq!(begin(&mut g, conspired(spell)), 2);
            assert_eq!(tapped(&g, RED.name), 4);
        }
    }
}

/// In the large layout, alike tokens are one token stack. Two of the four pay for conspire and the
/// others convoke the spell.
#[test]
fn stacked_tokens_pay_for_conspire_and_convoke_the_spell() {
    let mut g = game(&[&GIVER]);
    let spell = g.give(g.me, CONVOKER.name, Zone::Hand);
    let mut large = g.s.widen();
    let card = g.t.index_of::<LargeCardIx>(&RED).unwrap();
    let stack = LargeSlot::pool()
        .find(|&slot| large.object(slot).zone() == Zone::Nowhere)
        .expect("a free slot");
    large
        .make_token_stack(&g.t, stack, g.me, Copiable::of_card(card), 4)
        .unwrap();
    large
        .move_object(&mut Sink::off(), stack, Zone::Battlefield, Place::Top)
        .unwrap();
    let mut x = Scratch::<Large>::new();
    crate::facade::continuous::layers::refresh(&mut large, &g.t, &mut x.events).unwrap();
    let (mut cast, mut most_tapped) = (false, 0);
    loop {
        let d = match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        };
        if cast && d.kind == DecisionKind::Priority {
            break;
        }
        let wanted = |opt: Opt<Large>| {
            d.kind != DecisionKind::Priority
                || matches!(opt, Opt::Cast { slot, costs, .. }
                    if slot.index() == spell.index() && costs == Castings::only(0))
        };
        cast |= d.kind == DecisionKind::Priority;
        let c = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c).is_none_or(wanted))
            .unwrap_or_else(|| panic!("no such option in {d:?}"));
        apply(&mut large, &g.t, &mut x, &mut Replay, c);
        let tapped: u64 = (large.battlefield().iter())
            .filter(|&&slot| large.object(slot).is_tapped())
            .map(|&slot| large.multiplicity(slot))
            .sum();
        most_tapped = most_tapped.max(tapped);
    }
    // Nobody could respond, so both have resolved.
    let lost: i64 = (large.players().in_seat_order())
        .map(|player| 20 - large.player(player).life().to_i64())
        .sum();
    assert_eq!(lost, 2, "the spell and its copy");
    assert_eq!(most_tapped, 4);
}

/// A creature that makes mana pays for conspire or for the spell, whatever the number of cards that
/// its caster delves.
#[test]
fn the_same_creature_is_not_tapped_for_conspire_and_for_the_rest_of_a_delved_spell() {
    for (elves, conspires) in [(2, false), (3, true)] {
        let mut g = game(&[&GIVER]);
        for _ in 0..elves {
            g.give(g.me, ELF.name, Zone::Battlefield);
        }
        g.give(g.me, LAND.name, Zone::Graveyard);
        let spell = g.give(g.me, DELVER.name, Zone::Hand);
        assert_eq!(offers_conspire(&mut g, spell), conspires);
        if conspires {
            assert_eq!(begin(&mut g, conspired(spell)), 2);
            assert_eq!(tapped(&g, ELF.name), 3);
        }
    }
}

/// The ruling: "If a spell gains a second instance of conspire from Wort's ability, you may choose
/// to pay for one, both, or none of those abilities."
#[test]
fn a_spell_that_prints_conspire_has_a_second_one() {
    let (one, both) = (Castings::only(0), Castings::only(0).with(1));
    for (creatures, offered) in [
        (2, vec![Castings::NONE, one]),
        (4, vec![Castings::NONE, one, both]),
    ] {
        let mut g = game(&[&GIVER]);
        for _ in 0..creatures {
            g.give(g.me, RED.name, Zone::Battlefield);
        }
        let spell = g.give(g.me, PRINTED.name, Zone::Hand);
        let found: Vec<_> = (ways(&mut g, spell).into_iter().map(|way| way.1)).collect();
        assert_eq!(found, offered);
    }
    for (costs, copies) in [(Castings::NONE, 0), (one, 1), (both, 2)] {
        let mut g = game(&[&GIVER, &RED, &RED, &RED, &RED]);
        let spell = g.give(g.me, PRINTED.name, Zone::Hand);
        let stack = begin(&mut g, cast_as(spell, FaceIx::FRONT, costs));
        assert_eq!(stack, 1 + copies);
        assert_eq!(tapped(&g, RED.name), 2 * copies);
        finish(&mut g);
        assert_eq!(i64::from(life(&g, g.them)), 19 - copies as i64);
    }
}

/// See CR 702.78b. A cast has room for the options its face lists and four in all.
#[test]
fn each_giver_gives_an_instance_of_its_own_as_far_as_a_cast_has_room() {
    let mut g = game(&[&GIVER, &GIVER, &RED, &RED, &RED, &RED]);
    let spell = g.give(g.me, RED_BOLT.name, Zone::Hand);
    let both = Castings::only(0).with(1);
    let front = |costs| (FaceIx::FRONT, costs);
    assert_eq!(
        ways(&mut g, spell),
        [Castings::NONE, Castings::only(0), both].map(front)
    );
    assert_eq!(begin(&mut g, cast_as(spell, FaceIx::FRONT, both)), 3);
    finish(&mut g);
    assert_eq!(life(&g, g.them), 17);

    let mut g = game(&[&GIVER; 5]);
    for _ in 0..8 {
        g.give(g.me, RED.name, Zone::Battlefield);
    }
    let spell = g.give(g.me, RED_BOLT.name, Zone::Hand);
    assert_eq!(ways(&mut g, spell).len(), 5, "none to four instances");
}

/// The ruling: "If you sacrifice Wort to pay that cost, that spell won't have conspire at the moment
/// it becomes cast, so conspire won't trigger, even if you tapped two creatures."
#[test]
fn a_giver_sacrificed_for_the_spell_makes_no_copy() {
    for (sacrificed, stack) in [(&LEADER, 1), (&BLUE, 2)] {
        let mut g = game(&[&LEADER, &RED, &RED, &BLUE]);
        let fodder = permanents_named(&g, sacrificed.name)[0];
        let spell = g.give(g.me, FLING.name, Zone::Hand);
        g.pick(conspired(spell));
        let reds = permanents_named(&g, RED.name);
        while g.current().kind != DecisionKind::Priority {
            let d = g.current();
            let wanted = std::iter::once(fodder).chain(reds.iter().copied());
            let object = (wanted.into_iter())
                .filter(|&slot| !g.s.object(slot).is_tapped())
                .find_map(|slot| super::cast::object_index(&d, slot));
            let them = index_of(&d, Opt::Player(g.them));
            g.choose(them.or(object).unwrap_or(Choice(0)));
        }
        assert_eq!(g.s.object(fodder).zone(), Zone::Graveyard);
        assert_eq!(tapped(&g, RED.name), 2);
        assert_eq!(g.s.stack().len(), stack, "sacrificed {}", sacrificed.name);
    }
}

#[test]
fn a_spell_cast_for_flashback_for_nothing_or_from_exile_may_conspire() {
    // For its flashback cost: the given option comes after the one the face lists.
    let mut g = game(&[&GIVER, &RED, &RED]);
    let spell = g.give(g.me, LOOTING.name, Zone::Graveyard);
    let costs = Castings::only(0).with(1);
    assert_eq!(
        ways(&mut g, spell),
        [Castings::only(0), costs].map(|costs| (FaceIx::FRONT, costs))
    );
    assert_eq!(begin(&mut g, cast_as(spell, FaceIx::FRONT, costs)), 2);
    finish(&mut g);
    assert_eq!(life(&g, g.them), 18);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);

    // Without paying its mana cost.
    let mut g = game(&[&GIVER, &WAIVER, &RED, &RED]);
    let spell = g.give(g.me, RED_BOLT.name, Zone::Hand);
    let costs = Castings::FREE.with(0);
    assert_eq!(begin(&mut g, cast_as(spell, FaceIx::FRONT, costs)), 2);
    finish(&mut g);
    assert_eq!(life(&g, g.them), 18);

    // As an effect lets its owner cast it from exile.
    let mut g = game(&[&GIVER, &REBOUNDER, &RED, &RED]);
    let spell = g.give(g.me, RED_BOLT.name, Zone::Hand);
    begin(&mut g, cast(spell));
    finish(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
    for _ in 0..1000 {
        if g.decide().kind == DecisionKind::CastOffer {
            break;
        }
        g.choose(Choice(0));
    }
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    assert_eq!(begin(&mut g, conspired(spell)), 2);
    assert_eq!(tapped(&g, RED.name), 2);
}

#[test]
fn an_instant_conspires_on_the_other_players_turn() {
    let mut g = game(&[&GIVER, &RED, &RED]);
    let spell = g.give(g.me, RED_BOLT.name, Zone::Hand);
    g.main(g.them);
    g.s.board().set_priority(g.me);
    assert_eq!(begin(&mut g, conspired(spell)), 2);
    finish(&mut g);
    assert_eq!(life(&g, g.them), 18);
}

/// "All spells and cards that aren't on the battlefield are red": the spell is what an effect makes
/// it, not what its card prints.
#[test]
fn a_spell_that_an_effect_makes_red_is_given_conspire() {
    let mut g = game(&[&GIVER, &PAINTER, &RED, &RED]);
    let spell = g.give(g.me, GRAY_BOLT.name, Zone::Hand);
    assert_eq!(begin(&mut g, conspired(spell)), 2);
    assert_eq!(tapped(&g, RED.name), 2);
    finish(&mut g);
    assert_eq!(life(&g, g.them), 18);
}

#[test]
fn the_copy_has_the_modes_the_x_and_the_division_of_the_spell() {
    let mut g = game(&[&GIVER, &RED, &RED]);
    let spell = g.give(g.me, MODAL.name, Zone::Hand);
    g.pick(conspired(spell));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(if d.kind == DecisionKind::Mode {
            Choice(1)
        } else {
            Choice(0)
        });
    }
    finish(&mut g);
    assert_eq!(life(&g, g.me), 24);

    let mut g = game(&[&GIVER, &RED, &RED]);
    let me = g.me;
    let _ = g.s.add_mana(me, None, ManaColor::Red, 3).unwrap();
    let spell = g.give(g.me, DRAIN.name, Zone::Hand);
    g.pick(conspired(spell));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        let three = index_of(&d, Opt::Number(3));
        let them = index_of(&d, Opt::Player(g.them));
        g.choose(three.or(them).unwrap_or(Choice(0)));
    }
    finish(&mut g);
    assert_eq!(life(&g, g.them), 14);

    let mut g = game(&[&GIVER, &RED, &RED]);
    let theirs = g.give(g.them, BLUE.name, Zone::Battlefield);
    let spell = g.give(g.me, DIVIDER.name, Zone::Hand);
    g.pick(conspired(spell));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        let two = index_of(&d, Opt::Number(2));
        let them = index_of(&d, Opt::Player(g.them));
        let creature = super::cast::object_index(&d, theirs);
        g.choose(two.or(them).or(creature).unwrap_or(Choice(0)));
    }
    finish(&mut g);
    // The copy's targets may differ from the spell's, and its shares are the same.
    let lost: i64 = [g.me, g.them]
        .map(|p| 20 - i64::from(life(&g, p)))
        .iter()
        .sum();
    let damaged = (g.s.battlefield().iter()).map(|&slot| i64::from(g.s.object(slot).damage()));
    assert_eq!(lost + damaged.sum::<i64>(), 6);
}

#[test]
fn the_copy_is_not_cast_and_is_made_though_the_spell_was_countered() {
    let mut g = game(&[&GIVER, &WATCHER, &RED, &RED]);
    let spell = g.give(g.me, RED_BOLT.name, Zone::Hand);
    let counter = g.give(g.them, COUNTER.name, Zone::Hand);
    assert_eq!(begin(&mut g, conspired(spell)), 3);
    let pass = index_of(&g.current(), Opt::Pass).expect("a pass");
    g.choose(pass);
    g.pick(cast(counter));
    while g.current().kind != DecisionKind::Priority {
        g.pick_object(spell);
    }
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    finish(&mut g);
    assert_eq!(life(&g, g.them), 19, "the copy alone resolved");
    assert_eq!(life(&g, g.me), 21, "one spell was cast");
}

/// The color to share is that of the spell, which the card in a hand may not have: an Adventure's
/// (see CR 716.3b), or that of one half of a split card (see CR 709.3b).
#[test]
fn the_creatures_share_a_color_with_the_face_that_is_cast() {
    for (def, face) in [(&ERRANT, FaceIx::BACK), (&SPLIT, FaceIx::FRONT)] {
        for (creature, conspires) in [(&RED, true), (&BLUE, false)] {
            let mut g = game(&[&GIVER, creature, creature]);
            let spell = g.give(g.me, def.name, Zone::Hand);
            let offered = ways(&mut g, spell);
            assert!(offered.contains(&(face, Castings::NONE)));
            let given: Vec<_> = (offered.into_iter())
                .filter(|&(_, costs)| !costs.is_empty())
                .collect();
            let expected: &[_] = if conspires {
                &[(face, Castings::only(0))]
            } else {
                &[]
            };
            assert_eq!(given, expected, "{} beside {}", def.name, creature.name);
            if conspires {
                assert_eq!(begin(&mut g, cast_as(spell, face, Castings::only(0))), 2);
                finish(&mut g);
                assert_eq!(life(&g, g.them), 18);
            }
        }
    }
}
