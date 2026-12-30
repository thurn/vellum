//! Conspire that a permanent gives only the spells cast from a listed zone, "Each noncreature spell
//! you cast from exile has conspire" (`Governed::GrantConspireFrom`; see CR 702.78a): it is offered
//! by where the card is as its cast is proposed, whichever effect permits the cast, and the copy is
//! made by where the spell was cast from.

use vellum_card::prelude::*;
use vellum_card::{CardDef, ManaCost, SpecIx, ZoneSet};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);
const RED_OR_GREEN: Colors = Colors::RED.union(Colors::GREEN);

/// "Each noncreature spell you cast from exile has conspire."
static GIVER: CardDef = card(
    "Test Zone Giver",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(
            &RuleChange::spells_cast_from_have_conspire(noncreature(), ZoneSet::EXILE),
        )])],
);
/// "Instant and sorcery spells you control have rebound."
static REBOUNDER: CardDef = card(
    "Test Zone Rebounder",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have_rebound(
            instant_or_sorcery(),
        ))])],
);

const fn creature_of(colors: Colors) -> Face {
    Face {
        colors,
        ..FREE.types(Types::CREATURE).power_toughness(1, 9)
    }
}
static RED: CardDef = card("Test Zone Red", &[creature_of(Colors::RED)]);
static GREEN: CardDef = card("Test Zone Green", &[creature_of(Colors::GREEN)]);
/// "You may cast this card from exile.", a red creature.
static EXILED_CREATURE: CardDef = card(
    "Test Zone Creature",
    &[creature_of(Colors::RED).casting(&[CastingOption::FromExile])],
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
static BOLT: CardDef = card("Test Zone Bolt", &[bolt(Colors::RED)]);
/// "You may cast this card from exile.", red and green.
static EXILED_BOLT: CardDef = card(
    "Test Zone Exiled Bolt",
    &[bolt(RED_OR_GREEN).casting(&[CastingOption::FromExile])],
);

/// "Replicate—Tap an untapped creature you control. You may cast this card from exile.", red.
static TAPPER: CardDef = card(
    "Test Zone Tapper",
    &[bolt(Colors::RED)
        .casting(&[
            CastingOption::FromExile,
            CastingOption::replicate_paying(&[CostPart::tap_n(creature(), 1)]),
        ])
        .abilities(&[
            Ability::replicate(),
            Ability::spell()
                .target(&TargetSpec::player())
                .effect(&lose_life(Players::Target(SpecIx::new(0)), 1)),
        ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIVER,
    &REBOUNDER,
    &RED,
    &GREEN,
    &EXILED_CREATURE,
    &BOLT,
    &EXILED_BOLT,
    &TAPPER,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, GIVER.name),
    (1, REBOUNDER.name),
    (3, RED.name),
    (3, GREEN.name),
    (1, EXILED_CREATURE.name),
    (2, BOLT.name),
    (2, EXILED_BOLT.name),
    (1, TAPPER.name),
];

fn game(mine: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for def in mine {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    g
}

/// The options of each way to cast `slot` that the open decision offers.
fn ways(g: &mut Game, slot: Slot) -> Vec<Castings> {
    let d = g.current();
    let mut found: Vec<_> = (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Cast {
                slot: of, costs, ..
            }) if of == slot => Some(costs),
            _ => None,
        })
        .collect();
    found.sort_by_key(|costs| costs.bits());
    found
}

/// Casts `slot` for `costs` at the opponent and returns how many objects are then on the stack.
fn begin(g: &mut Game, slot: Slot, costs: Castings) -> usize {
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    });
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            return g.s.stack().len();
        }
        let them = index_of(&d, Opt::Player(g.them));
        g.choose(them.unwrap_or(Choice(0)));
    }
}

fn finish(g: &mut Game) {
    while !g.s.stack().is_empty() {
        let d = g.current();
        let pass = index_of(&d, Opt::Pass);
        g.choose(pass.unwrap_or(Choice(0)));
    }
}

fn life(g: &Game) -> i16 {
    g.s.player(g.them).life()
}

#[test]
fn the_same_card_conspires_from_exile_and_not_from_a_hand() {
    let mut g = game(&[&GIVER, &RED, &GREEN]);
    let held = g.give(g.me, EXILED_BOLT.name, Zone::Hand);
    let exiled = g.give(g.me, EXILED_BOLT.name, Zone::Exile);
    let given = Castings::only(1);
    assert_eq!(ways(&mut g, held), [Castings::NONE]);
    assert_eq!(ways(&mut g, exiled), [Castings::NONE, given]);
    // A red creature and a green one each share a color with the red and green spell.
    assert_eq!(begin(&mut g, exiled, given), 2);
    finish(&mut g);
    assert_eq!(life(&g), 18);
}

#[test]
fn a_creature_spell_and_a_spell_no_creatures_can_pay_for_have_none() {
    let mut g = game(&[&GIVER, &RED, &GREEN]);
    let creature = g.give(g.me, EXILED_CREATURE.name, Zone::Exile);
    assert_eq!(ways(&mut g, creature), [Castings::NONE]);
    let mut g = game(&[&GIVER, &RED]);
    let spell = g.give(g.me, EXILED_BOLT.name, Zone::Exile);
    assert_eq!(ways(&mut g, spell), [Castings::NONE]);
}

#[test]
fn each_giver_gives_an_instance_of_its_own() {
    let mut g = game(&[&GIVER, &GIVER, &RED, &RED, &GREEN, &GREEN]);
    let spell = g.give(g.me, EXILED_BOLT.name, Zone::Exile);
    let both = Castings::only(1).with(2);
    assert_eq!(
        ways(&mut g, spell),
        [Castings::NONE, Castings::only(1), both]
    );
    assert_eq!(begin(&mut g, spell, both), 3);
    finish(&mut g);
    assert_eq!(life(&g), 17);
}

/// Another effect that lets a player cast the card from exile, here rebound's, does as well as the
/// one the giver's controller has.
#[test]
fn a_spell_that_another_effect_casts_from_exile_conspires() {
    let mut g = game(&[&GIVER, &REBOUNDER, &RED, &RED]);
    let spell = g.give(g.me, BOLT.name, Zone::Hand);
    assert_eq!(ways(&mut g, spell), [Castings::NONE]);
    begin(&mut g, spell, Castings::NONE);
    finish(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
    for _ in 0..1000 {
        if g.decide().kind == DecisionKind::CastOffer {
            break;
        }
        g.choose(Choice(0));
    }
    assert_eq!(begin(&mut g, spell, Castings::only(0)), 2);
    finish(&mut g);
    assert_eq!(life(&g), 17);
}

/// No creature is tapped for conspire and for replicate (see CR 118.3). Two red creatures of three
/// have to pay for conspire, so only the third and the green one can pay for replicate.
#[test]
fn conspire_and_a_tapping_replicate_cost_take_different_creatures() {
    let conspired = Castings::only(2);
    let cast = |g: &mut Game, slot| {
        g.pick(Opt::Cast {
            slot,
            face: FaceIx::FRONT,
            costs: conspired,
        });
    };
    let mut g = game(&[&GIVER, &RED, &RED]);
    let spell = g.give(g.me, TAPPER.name, Zone::Exile);
    assert!(ways(&mut g, spell).contains(&conspired));
    cast(&mut g, spell);
    // Nothing is left to pay for replicate with, so it is not asked about.
    assert_eq!(g.current().kind, DecisionKind::Target);

    let mut g = game(&[&GIVER, &RED, &RED, &RED, &GREEN]);
    let spell = g.give(g.me, TAPPER.name, Zone::Exile);
    cast(&mut g, spell);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Mode);
    assert!(index_of(&d, Opt::Number(2)).is_some());
    assert!(index_of(&d, Opt::Number(3)).is_none());
    g.pick(Opt::Number(2));
    // The replicate trigger and the conspire trigger are above the spell.
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            break;
        }
        let them = index_of(&d, Opt::Player(g.them));
        g.choose(them.unwrap_or(Choice(0)));
    }
    let tapped = (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count();
    assert_eq!(tapped, 4);
    finish(&mut g);
    assert_eq!(life(&g), 16);
}
