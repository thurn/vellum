//! Ways of casting that a card gives other cards, on test-only cards: delve, convoke and
//! improvise for a player's spells, harmonize and suspend for one card, a next spell that can't be
//! countered, the copy a cast trigger makes of a spell countered in response, and blitz for a creature
//! spell's mana cost ([CR 702.152a]), and a replicate cost for spells of exactly three colors.
//!
//! [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a

use vellum_card::effect::build::{
    add_counters, copy_spell, copy_spell_keeping_targets, counter, exile, gain_harmonize,
    lose_life, sequence, target, those,
};
use vellum_card::prelude::mana_value_at_least;
use vellum_card::{Effect, Governed, KeywordEffect, Players, Replacement, RuleChange, When, mana};
use vellum_kernel::memos::ObjectMarks;

use super::LAND;
use super::cast::{Game, cast, index_of};
use super::events::with_game;
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Colors, Face, FaceIx, Keywords, ManaCost, Objects,
    TargetKind, TargetSpec, Trigger, Types,
};
use crate::facade::continuous;
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{CounterKind, Duration, TurnStep, Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE_INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const ENCHANTMENT: Face = Face {
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "Each opponent loses 1 life."
const DRAIN: &[Ability] = &[Ability::spell().effect(&lose_life(Players::EachOpponent, 1))];

/// An instant for {0}: "Each opponent loses 1 life."
static FREE_DRAIN: CardDef = vellum_card::card(
    "Grants Free Drain",
    &[Face {
        abilities: DRAIN,
        ..FREE_INSTANT
    }],
);
/// The same for {2}.
static DEAR_DRAIN: CardDef = vellum_card::card(
    "Grants Dear Drain",
    &[Face {
        cost: mana("{2}"),
        abilities: DRAIN,
        ..FREE_INSTANT
    }],
);
/// The same for {2} with improvise.
static IMPROVISED_DRAIN: CardDef = vellum_card::card(
    "Grants Improvised Drain",
    &[Face {
        cost: mana("{2}"),
        keywords: Keywords::IMPROVISE,
        abilities: DRAIN,
        ..FREE_INSTANT
    }],
);
/// "Counter target spell." for {0}.
static COUNTER: CardDef = vellum_card::card(
    "Grants Counter",
    &[Face {
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))],
        ..FREE_INSTANT
    }],
);
/// "The next spell you cast this turn can't be countered." for {0}.
static PROTECT: CardDef = vellum_card::card(
    "Grants Protection",
    &[Face {
        abilities: &[Ability::spell().effect(&Effect::Keyword(
            &KeywordEffect::NextSpellCantBeCountered(Players::You),
        ))],
        ..FREE_INSTANT
    }],
);
/// "Target card in a graveyard gains harmonize until end of turn." for {0}.
static HARMONIZER: CardDef = vellum_card::card(
    "Grants Harmonize",
    &[Face {
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)])
            .effect(&gain_harmonize(target()))],
        ..FREE_INSTANT
    }],
);
/// "Exile target card in a graveyard with two time counters on it. If it doesn't have suspend, it
/// gains suspend." for {0}.
static SUSPENDER: CardDef = vellum_card::card(
    "Grants Suspend",
    &[Face {
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)])
            .effect(&sequence(&[
                exile(target()),
                add_counters(those(), CounterKind::Time, 2),
                Effect::Keyword(&KeywordEffect::GainSuspend(those())),
            ]))],
        ..FREE_INSTANT
    }],
);
/// A sorcery that prints "Suspend 1—{0}".
static PRINTED_SUSPEND: CardDef = vellum_card::card(
    "Grants Printed Suspend",
    &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&lose_life(Players::EachOpponent, 1)),
            Ability::suspend(1, ManaCost::NONE),
            vellum_card::SUSPEND_UPKEEP,
            vellum_card::SUSPEND_CAST,
        ],
        ..FREE_INSTANT
    }],
);
/// "Whenever you cast a spell, copy it."
static COPIER: CardDef = vellum_card::card(
    "Grants Copier",
    &[Face {
        abilities: &[
            Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
                .effect(&copy_spell_keeping_targets(Objects::TriggeredOn)),
        ],
        ..ENCHANTMENT
    }],
);

/// "[Spells] you cast have [keyword]."
const fn given(keyword: Keywords) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::GrantPayment {
            spells: Filter::Any,
            keyword,
        },
        when: When::AsUsual,
    }
}
static GIVES_DELVE: RuleChange = given(Keywords::DELVE);
static GIVES_CONVOKE: RuleChange = given(Keywords::CONVOKE);
static DELVER: CardDef = vellum_card::card(
    "Grants Delve",
    &[Face {
        abilities: &[Ability::rule_change(&GIVES_DELVE)],
        ..ENCHANTMENT
    }],
);
static CONVOKER: CardDef = vellum_card::card(
    "Grants Convoke",
    &[Face {
        abilities: &[Ability::rule_change(&GIVES_CONVOKE)],
        ..ENCHANTMENT
    }],
);
/// A 2/2 artifact creature.
static GOLEM: CardDef = vellum_card::card(
    "Grants Golem",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Each spell you cast that's exactly three colors has replicate {3}."
static REPLICATE_GIVER: CardDef = vellum_card::card(
    "Grants Replicate",
    &[Face {
        abilities: &[Ability::rule_change(
            &RuleChange::spells_have_replicate_for(Filter::ColorCount(3), mana("{3}")),
        )],
        ..ENCHANTMENT
    }],
);
/// A creature of these colors with mana value 0, as a color indicator would make one.
const fn colored(colors: Colors) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        colors,
        ..Face::EMPTY
    }
}
static THREE_COLORS: CardDef = vellum_card::card(
    "Grants Three Colors",
    &[colored(
        Colors::WHITE.union(Colors::BLUE).union(Colors::BLACK),
    )],
);
static TWO_COLORS: CardDef = vellum_card::card(
    "Grants Two Colors",
    &[colored(Colors::WHITE.union(Colors::BLUE))],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &REPLICATE_GIVER,
    &THREE_COLORS,
    &TWO_COLORS,
    &FREE_DRAIN,
    &DEAR_DRAIN,
    &IMPROVISED_DRAIN,
    &COUNTER,
    &PROTECT,
    &HARMONIZER,
    &SUSPENDER,
    &PRINTED_SUSPEND,
    &COPIER,
    &DELVER,
    &CONVOKER,
    &GOLEM,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Grants Free Drain"),
    (4, "Grants Dear Drain"),
    (4, "Grants Improvised Drain"),
    (4, "Grants Counter"),
    (2, "Grants Protection"),
    (2, "Grants Harmonize"),
    (2, "Grants Suspend"),
    (2, "Grants Printed Suspend"),
    (1, "Grants Copier"),
    (1, "Grants Delve"),
    (1, "Grants Convoke"),
    (4, "Grants Golem"),
    (1, "Grants Replicate"),
    (1, "Grants Three Colors"),
    (1, "Grants Two Colors"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// Casts the card in `slot`, which costs nothing, with its first target if it asks for one.
fn cast_now(g: &mut Game, slot: Slot) {
    g.pick(cast(slot));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

/// Casts the counterspell in `slot` at `spell`.
fn cast_at(g: &mut Game, slot: Slot, spell: Slot) {
    g.pick(cast(slot));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(spell);
    }
}

/// Passes priority once, for whoever has it, even a player who can do nothing else.
fn pass(g: &mut Game) {
    assert_eq!(g.current().kind, DecisionKind::Priority);
    g.choose(Choice(0));
}

/// Passes until the entry on top of the stack has resolved.
fn resolve_top(g: &mut Game) {
    let height = g.s.stack().len();
    while g.s.stack().len() >= height {
        pass(g);
    }
}

/// A granted replicate cost is the one written, whatever the spell costs, and each copy of a
/// permanent spell becomes a token (see CR 608.3f).
#[test]
fn a_given_replicate_is_for_three_colors_and_paid_each_time() {
    let mut g = game();
    g.give(g.me, "Grants Replicate", Zone::Battlefield);
    for _ in 0..6 {
        g.give(g.me, "Test Land", Zone::Battlefield);
    }
    let two = g.give(g.me, "Grants Two Colors", Zone::Hand);
    let three = g.give(g.me, "Grants Three Colors", Zone::Hand);
    g.pick(cast(two));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    resolve_top(&mut g);
    let before = g.s.zone(ZoneKey::Of(g.me, Zone::Battlefield)).count();
    g.pick(cast(three));
    g.pick(Opt::Number(2));
    while !g.s.stack().is_empty() {
        match g.current().kind {
            DecisionKind::Priority => pass(&mut g),
            _ => g.choose(Choice(0)),
        }
    }
    let after = g.s.zone(ZoneKey::Of(g.me, Zone::Battlefield)).count();
    assert_eq!(after - before, 3);
}

#[test]
fn a_spell_countered_in_response_to_its_cast_trigger_is_still_copied() {
    let mut g = game();
    let me = g.me;
    let them = g.s.next_player(me);
    g.give(me, COPIER.name, Zone::Battlefield);
    let drain = g.give(me, FREE_DRAIN.name, Zone::Hand);
    let counter = g.give(them, COUNTER.name, Zone::Hand);
    cast_now(&mut g, drain);
    assert_eq!(g.s.stack().len(), 2, "the drain and the trigger");
    pass(&mut g);
    cast_now(&mut g, counter);
    resolve_top(&mut g);
    assert_eq!(g.s.stack().len(), 1, "the drain was countered");
    g.pass_both();
    assert_eq!(g.s.stack().len(), 1, "the trigger resolved into a copy");
    assert!(g.s.stack()[0].spell().is_some());
    resolve_top(&mut g);
    assert_eq!(life(&g, them), 19);
}

#[test]
fn the_mark_protects_one_spell_of_its_player_alone() {
    let mut g = game();
    let me = g.me;
    let them = g.s.next_player(me);
    let protect = g.give(me, PROTECT.name, Zone::Hand);
    let mine = [0; 2].map(|_| g.give(me, FREE_DRAIN.name, Zone::Hand));
    let my_counter = g.give(me, COUNTER.name, Zone::Hand);
    let theirs = g.give(them, FREE_DRAIN.name, Zone::Hand);
    let counters = [0; 2].map(|_| g.give(them, COUNTER.name, Zone::Hand));
    cast_now(&mut g, protect);
    resolve_top(&mut g);
    // My spell takes the mark, and theirs, cast after it, has none.
    cast_now(&mut g, mine[0]);
    pass(&mut g);
    cast_at(&mut g, counters[0], mine[0]);
    resolve_top(&mut g);
    assert_eq!(g.s.stack().len(), 1, "the marked spell is still there");
    pass(&mut g);
    cast_now(&mut g, theirs);
    pass(&mut g);
    cast_at(&mut g, my_counter, theirs);
    resolve_top(&mut g);
    resolve_top(&mut g);
    assert_eq!((life(&g, me), life(&g, them)), (20, 19));
    // The mark went with the first spell.
    cast_now(&mut g, mine[1]);
    pass(&mut g);
    cast_at(&mut g, counters[1], mine[1]);
    resolve_top(&mut g);
    assert!(g.s.stack().is_empty());
    assert_eq!(life(&g, them), 19);
}

#[test]
fn a_spell_given_convoke_is_paid_for_with_creatures() {
    let mut g = game();
    let me = g.me;
    let drain = g.give(me, DEAR_DRAIN.name, Zone::Hand);
    g.give(me, GOLEM.name, Zone::Battlefield);
    g.give(me, GOLEM.name, Zone::Battlefield);
    assert!(!g.offers_cast(drain));
    g.give(me, CONVOKER.name, Zone::Battlefield);
    assert!(g.offers_cast(drain));
    cast_now(&mut g, drain);
    resolve_top(&mut g);
    let them = g.s.next_player(me);
    assert_eq!(life(&g, them), 19);
}

#[test]
fn an_opponents_spells_are_not_given_convoke() {
    let mut g = game();
    let them = g.s.next_player(g.me);
    g.give(g.me, CONVOKER.name, Zone::Battlefield);
    let drain = g.give(them, DEAR_DRAIN.name, Zone::Hand);
    g.give(them, GOLEM.name, Zone::Battlefield);
    g.give(them, GOLEM.name, Zone::Battlefield);
    pass(&mut g);
    assert!(!g.offers_cast(drain));
}

#[test]
fn a_given_delve_pays_beside_a_printed_improvise() {
    let mut g = game();
    let me = g.me;
    let drain = g.give(me, IMPROVISED_DRAIN.name, Zone::Hand);
    g.give(me, GOLEM.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Graveyard);
    assert!(!g.offers_cast(drain));
    g.give(me, DELVER.name, Zone::Battlefield);
    cast_now(&mut g, drain);
    assert!(
        g.s.graveyard(me).is_empty(),
        "the card was exiled for delve"
    );
}

#[test]
fn a_card_given_harmonize_is_cast_only_for_it() {
    let mut g = game();
    let me = g.me;
    let drain = g.give(me, DEAR_DRAIN.name, Zone::Graveyard);
    let gives = g.give(me, HARMONIZER.name, Zone::Hand);
    let golem = g.give(me, GOLEM.name, Zone::Battlefield);
    let harmonized = Opt::Cast {
        slot: drain,
        face: FaceIx::FRONT,
        costs: Castings::GRANTED_HARMONIZE,
    };
    cast_now(&mut g, gives);
    assert!(index_of(&g.current(), harmonized).is_none());
    resolve_top(&mut g);
    let d = g.current();
    assert!(index_of(&d, harmonized).is_some());
    assert!(index_of(&d, cast(drain)).is_none(), "no plain cast");
    // The Golem's power of 2 pays for all of {2}, which no land does.
    g.pick(harmonized);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert!(g.s.object(golem).is_tapped());
    resolve_top(&mut g);
    assert_eq!(g.s.object(drain).zone(), Zone::Exile);
}

#[test]
fn a_card_that_prints_suspend_gains_no_second_one() {
    for (card, gains) in [(&PRINTED_SUSPEND, false), (&FREE_DRAIN, true)] {
        let mut g = game();
        let me = g.me;
        let exiled = g.give(me, card.name, Zone::Graveyard);
        let gives = g.give(me, SUSPENDER.name, Zone::Hand);
        cast_now(&mut g, gives);
        resolve_top(&mut g);
        assert_eq!(g.s.object(exiled).zone(), Zone::Exile);
        assert_eq!(g.s.marks(exiled).contains(ObjectMarks::SUSPEND), gains);
        // Once my next upkeep is over, one trigger has taken one counter off.
        for _ in 0..200 {
            if g.s.turn().active() == me && g.s.turn().number() > 1 {
                break;
            }
            g.decide();
            g.choose(Choice(0));
        }
        while g.s.turn().step() != TurnStep::PrecombatMain {
            g.decide();
            g.choose(Choice(0));
        }
        let left = g.s.counters_of(exiled, CounterKind::Time);
        assert_eq!(vellum_kernel::Number::to_i64(left), 1);
    }
}

const fn creature(cost: ManaCost) -> Face {
    Face {
        cost,
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "Each creature spell you cast with mana value 4 or greater has blitz. The blitz cost is equal to
/// its mana cost."
static BLITZ_GIVER: CardDef = vellum_card::card(
    "Grants Blitz",
    &[Face {
        abilities: &[Ability::rule_change(&RuleChange::spells_have_blitz(
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(4)]),
        ))],
        grants: &[Ability::GIVEN_BLITZ_DRAW],
        ..ENCHANTMENT
    }],
);
/// The same of every creature spell.
static BLITZES_ALL: CardDef = vellum_card::card(
    "Grants All Blitz",
    &[Face {
        abilities: &[Ability::rule_change(&RuleChange::spells_have_blitz(
            Filter::Types(Types::CREATURE),
        ))],
        grants: &[Ability::GIVEN_BLITZ_DRAW],
        ..ENCHANTMENT
    }],
);
static FOUR: CardDef = vellum_card::card("Grants Four", &[creature(mana("{4}"))]);
static THREE: CardDef = vellum_card::card("Grants Three", &[creature(mana("{3}"))]);
static WITH_X: CardDef = vellum_card::card("Grants X", &[creature(mana("{X}{1}"))]);
static ZERO: CardDef = vellum_card::card("Grants Zero", &[creature(mana("{0}"))]);
static NO_COST: CardDef = vellum_card::card(
    "Grants No Cost",
    &[Face {
        has_mana_cost: false,
        ..creature(ManaCost::NONE)
    }],
);
/// A {4} creature with "Blitz {5}".
static PRINTED_BLITZ: CardDef = vellum_card::card(
    "Grants Printed Blitz",
    &[Face {
        abilities: &[Ability::blitz(), Ability::BLITZ_DRAW],
        casting: &[CastingOption::Blitz {
            cost: mana("{5}"),
            parts: &[],
        }],
        ..creature(mana("{4}"))
    }],
);
/// "Copy target creature spell."
static SPELL_COPIER: CardDef = vellum_card::card(
    "Grants Spell Copier",
    &[Face {
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&copy_spell(target()))],
        ..FREE_INSTANT
    }],
);

/// "You may have this creature enter as a copy of any creature on the battlefield." A {4} 0/0,
/// which dies unless it does.
static CLONE: CardDef = vellum_card::card(
    "Grants Clone",
    &[Face {
        abilities: &[Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Types(Types::CREATURE),
            None,
        ))],
        power: Some(0),
        toughness: Some(0),
        ..creature(mana("{4}"))
    }],
);

static BLITZ_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BLITZ_GIVER,
    &FOUR,
    &THREE,
    &WITH_X,
    &PRINTED_BLITZ,
    &SPELL_COPIER,
    &CLONE,
]);
const BLITZ_DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Grants Blitz"),
    (4, "Grants Four"),
    (1, "Grants Three"),
    (1, "Grants X"),
    (1, "Grants Printed Blitz"),
    (1, "Grants Spell Copier"),
    (1, "Grants Clone"),
];
static ALL_BLITZ_CARDS: CardTable = CardTable::new(&[&LAND, &BLITZES_ALL, &ZERO, &NO_COST]);
const ALL_BLITZ_DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Grants All Blitz"),
    (1, "Grants Zero"),
    (1, "Grants No Cost"),
];

/// A cast for the blitz that a rule change gives.
const GIVEN_BLITZ: Castings = Castings::NONE.with_keyed(0);

fn cast_for(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// A game in which its first player controls the permanent that gives blitz and `lands` lands.
fn blitz_game(lands: usize) -> Game {
    let mut g = Game::with(&BLITZ_CARDS, BLITZ_DECK, Profile::EXACT);
    g.give(g.me, BLITZ_GIVER.name, Zone::Battlefield);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    // A legal land play gives each player a decision in their own main phase.
    g.give(g.me, LAND.name, Zone::Hand);
    g.give(g.them, LAND.name, Zone::Hand);
    g
}

fn blitz_offered(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), cast_for(slot, GIVEN_BLITZ)).is_some()
}

/// Passes until every entry of the stack has resolved.
fn resolve_all(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

fn is_hasty(g: &Game, slot: Slot) -> bool {
    g.s.keywords(&g.t, slot).contains(Keywords::HASTE)
}

/// Plays on until the active player changes.
fn to_next_turn(g: &mut Game) {
    let active = g.s.turn().active();
    while g.s.turn().active() == active {
        g.decide();
        if g.s.turn().active() == active {
            g.choose(Choice(0));
        }
    }
}

#[test]
fn a_given_blitz_is_for_spells_with_the_mana_value_beside_their_mana_cost() {
    let mut g = blitz_game(6);
    let four = g.give(g.me, FOUR.name, Zone::Hand);
    let three = g.give(g.me, THREE.name, Zone::Hand);
    assert!(blitz_offered(&mut g, four));
    assert!(index_of(&g.current(), cast(four)).is_some());
    assert!(!blitz_offered(&mut g, three));
    assert!(index_of(&g.current(), cast(three)).is_some());
}

/// CR 702.152a: haste, the card drawn as it dies, and the sacrifice at the next end step.
#[test]
fn a_creature_cast_for_a_given_blitz_is_sacrificed_and_draws_one_card() {
    for card in [&FOUR, &PRINTED_BLITZ] {
        let mut g = blitz_game(4);
        let slot = g.give(g.me, card.name, Zone::Hand);
        g.pick(cast_for(slot, GIVEN_BLITZ));
        resolve_all(&mut g);
        assert!(is_hasty(&g, slot), "{}", card.name);
        assert_eq!(g.s.delayed().len(), 1, "{}", card.name);
        let before = g.s.hand_size(g.me);
        to_next_turn(&mut g);
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
        assert_eq!(g.s.hand_size(g.me), before + 1, "{}", card.name);
    }
}

#[test]
fn a_creature_cast_for_its_mana_cost_beside_a_given_blitz_stays() {
    let mut g = blitz_game(4);
    let slot = g.give(g.me, FOUR.name, Zone::Hand);
    g.pick(cast(slot));
    resolve_all(&mut g);
    assert!(!is_hasty(&g, slot));
    to_next_turn(&mut g);
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
}

/// CR 202.3e: the spell on the stack has the mana value that its X gives it, so {X}{1} has blitz
/// with an X of 3 or more.
#[test]
fn the_x_of_a_given_blitz_reaches_the_least_mana_value() {
    let mut g = blitz_game(3);
    let slot = g.give(g.me, WITH_X.name, Zone::Hand);
    assert!(!blitz_offered(&mut g, slot));
    assert!(index_of(&g.current(), cast(slot)).is_some());

    let mut g = blitz_game(5);
    let slot = g.give(g.me, WITH_X.name, Zone::Hand);
    g.pick(cast_for(slot, GIVEN_BLITZ));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::X);
    let xs: Vec<_> = (0..u16::try_from(d.len()).unwrap())
        .filter_map(|c| match d.candidates.option(Choice(c)) {
            Some(Opt::Number(x)) => Some(x),
            _ => None,
        })
        .collect();
    assert_eq!(xs, [3, 4]);
}

/// CR 118.6: a face with no mana cost gives its blitz a cost that can't be paid, and {0} can be.
#[test]
fn a_given_blitz_costs_nothing_for_zero_and_is_unpayable_without_a_mana_cost() {
    let mut g = Game::with(&ALL_BLITZ_CARDS, ALL_BLITZ_DECK, Profile::EXACT);
    g.give(g.me, BLITZES_ALL.name, Zone::Battlefield);
    let zero = g.give(g.me, ZERO.name, Zone::Hand);
    let none = g.give(g.me, NO_COST.name, Zone::Hand);
    assert!(blitz_offered(&mut g, zero));
    assert!(!blitz_offered(&mut g, none));
}

/// CR 707.2: what a rule change gave the spell is no copiable value of it, and CR 702.152b: a blitz
/// that the copy prints was not the one paid for.
#[test]
fn a_copy_of_a_spell_cast_for_a_given_blitz_has_no_blitz() {
    for card in [&FOUR, &PRINTED_BLITZ] {
        let mut g = blitz_game(4);
        let slot = g.give(g.me, card.name, Zone::Hand);
        let copier = g.give(g.me, SPELL_COPIER.name, Zone::Hand);
        g.pick(cast_for(slot, GIVEN_BLITZ));
        cast_at(&mut g, copier, slot);
        resolve_all(&mut g);
        let token = (g.s.battlefield().iter().copied())
            .find(|&other| g.s.object(other).is_token())
            .expect("the copy resolved into a token");
        assert!(is_hasty(&g, slot) && !is_hasty(&g, token), "{}", card.name);
        assert_eq!(g.s.delayed().len(), 1, "{}", card.name);
        to_next_turn(&mut g);
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
        assert_eq!(g.s.object(token).zone(), Zone::Battlefield);
    }
}

/// CR 702.152b: a creature cast for a given blitz that enters as a copy of another keeps the blitz it
/// was given, and one that the copied creature prints was not paid for, so it draws one card.
#[test]
fn a_clone_cast_for_a_given_blitz_keeps_that_blitz_alone() {
    for copied in [&THREE, &PRINTED_BLITZ] {
        let mut g = blitz_game(4);
        let original = g.give(g.me, copied.name, Zone::Battlefield);
        let slot = g.give(g.me, CLONE.name, Zone::Hand);
        g.pick(cast_for(slot, GIVEN_BLITZ));
        g.pass_both();
        while g.current().kind != DecisionKind::Priority {
            if index_of(&g.current(), Opt::Yes).is_some() {
                g.pick(Opt::Yes);
            } else {
                g.pick(Opt::Object(original));
            }
        }
        assert!(is_hasty(&g, slot), "{}", copied.name);
        let before = g.s.hand_size(g.me);
        to_next_turn(&mut g);
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
        assert_eq!(g.s.hand_size(g.me), before + 1, "{}", copied.name);
    }
}

/// The opponent gains control of the permanent in `slot`.
fn steal(g: &mut Game, slot: Slot) {
    let thief = g.give(g.them, LAND.name, Zone::Battlefield);
    let stolen = g.s.object_ref(slot);
    // The new permanent changes what the layers find.
    g.current();
    with_game(&g.t, &mut g.s, &mut g.x, thief, |game, resolution| {
        let stolen = game.state().permanent(stolen).unwrap();
        continuous::gain_control(game, resolution, stolen, Duration::Indefinite).unwrap();
    });
}

/// CR 611.3d: the abilities last although the permanent that gave them left before the spell
/// resolved, and with them the sacrifice, as CR 400.7g keeps an ability that lets a card be cast.
#[test]
fn a_spell_keeps_the_blitz_it_was_cast_for_when_its_giver_leaves() {
    let mut g = blitz_game(4);
    let giver = g.s.battlefield()[0];
    let slot = g.give(g.me, FOUR.name, Zone::Hand);
    g.pick(cast_for(slot, GIVEN_BLITZ));
    let events = &mut g.x.events;
    event::move_one(
        &mut g.s,
        &g.t,
        events,
        giver,
        Zone::Graveyard,
        Reason::Effect,
    )
    .unwrap();
    resolve_all(&mut g);
    assert!(is_hasty(&g, slot));
    let before = g.s.hand_size(g.me);
    to_next_turn(&mut g);
    assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    assert_eq!(g.s.hand_size(g.me), before + 1);
}

/// "Creature spells you cast": those of the player who controls the permanent now.
#[test]
fn a_stolen_blitz_giver_gives_its_first_controller_nothing() {
    let mut g = blitz_game(4);
    let giver = g.s.battlefield()[0];
    let slot = g.give(g.me, FOUR.name, Zone::Hand);
    assert!(blitz_offered(&mut g, slot));
    steal(&mut g, giver);
    assert!(!blitz_offered(&mut g, slot));
}

/// CR 701.21a: "A player can't sacrifice something that isn't a permanent, or something that's a
/// permanent they don't control." The delayed ability is its caster's.
#[test]
fn a_stolen_creature_with_a_given_blitz_is_not_sacrificed() {
    let mut g = blitz_game(4);
    let slot = g.give(g.me, FOUR.name, Zone::Hand);
    g.pick(cast_for(slot, GIVEN_BLITZ));
    resolve_all(&mut g);
    steal(&mut g, slot);
    to_next_turn(&mut g);
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    assert!(is_hasty(&g, slot));
}
