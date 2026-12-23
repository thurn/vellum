//! Ways of casting that a card gives other cards, on test-only cards: delve, convoke and
//! improvise for a player's spells, harmonize and suspend for one card, a next spell that can't be
//! countered, and the copy a cast trigger makes of a spell countered in response.

use vellum_card::effect::build::{
    add_counters, copy_spell_keeping_targets, counter, exile, gain_harmonize, lose_life, sequence,
    target, those,
};
use vellum_card::{Effect, Governed, KeywordEffect, Players, RuleChange, When, mana};
use vellum_kernel::memos::ObjectMarks;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Castings, Face, FaceIx, Keywords, ManaCost, Objects, TargetKind, TargetSpec,
    Trigger, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{CounterKind, TurnStep, Zone};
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

static CARDS: CardTable = CardTable::new(&[
    &LAND,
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
