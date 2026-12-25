//! Abilities about creatures that explore (CR 701.44), with test-only cards: what a token that
//! has ceased to exist explores as. No oracle plays these cards.

use vellum_card::Subject;
use vellum_card::effect::build::{destroy, explore, modify, target};
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{AbilityIx, ObjectAbility};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A 1/1 token with "When this creature enters, it explores."
static SCOUT: CardDef = card(
    "Test Scout",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[when_enters(&explore(Objects::This))],
        ..Face::EMPTY
    }],
);

/// A free sorcery: "Create a Test Scout token."
static MUSTER: CardDef = card(
    "Test Muster",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&create_tokens(Players::You, &SCOUT, 1))])],
)
.creating(&[&SCOUT]);

const YOURS: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

/// An enchantment with "Whenever a creature you control explores, you gain 10 life.", "Whenever a
/// creature you control explores a land card, you gain 100 life." and "Whenever a creature an
/// opponent controls explores, you gain 200 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::explores(Subject::A(YOURS)))
                .effect(&gain_life(Players::You, 10)),
            Ability::triggered(&Trigger::explores_land(Subject::A(YOURS)))
                .effect(&gain_life(Players::You, 100)),
            Ability::triggered(&Trigger::explores(Subject::A(Filter::Whose(
                &Players::EachOpponent,
            ))))
            .effect(&gain_life(Players::You, 200)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A free instant: "Destroy target creature."
static SMITE: CardDef = card(
    "Test Smite",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
            .effect(&destroy(target()))])],
);

/// A free instant: "Gain control of target creature until end of turn."
static THEFT: CardDef = card(
    "Test Theft",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::EndOfTurn,
            ))])],
);

/// A 1/1 creature with "Sacrifice this creature: It explores."
static MARTYR: CardDef = card(
    "Test Martyr",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .effect(&explore(Objects::This))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &MUSTER, &WATCHER, &SMITE, &MARTYR, &THEFT]);
const DECK: &Decklist = &[
    (50, "Test Land"),
    (2, "Test Muster"),
    (2, "Test Watcher"),
    (2, "Test Smite"),
    (2, "Test Martyr"),
    (2, "Test Theft"),
];

/// A game in which you have a Test Watcher, and lands alone are left in your library.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, WATCHER.name, Zone::Battlefield);
    for name in [WATCHER.name, MUSTER.name, SMITE.name, MARTYR.name] {
        g.give(me, name, Zone::Exile);
    }
    g
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

/// Casts the sorcery and resolves it, which leaves the token's ability on the stack, and gives the
/// token.
fn muster(g: &mut Game) -> Slot {
    let me = g.me;
    let spell = g.give(me, MUSTER.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    let tokens: Vec<Slot> = (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.object(slot).is_token())
        .collect();
    let [token] = tokens[..] else {
        panic!("one token on the battlefield");
    };
    token
}

fn resolve_all(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
        // Two abilities that trigger together: the first offered goes on the stack first.
        while g.current().kind == DecisionKind::TriggerOrder {
            g.choose(Choice(0));
        }
    }
}

/// The token is gone as its ability resolves ([CR 701.44c]): "If a permanent is no longer on the battlefield as an effect instructs it to
/// explore, its last known information is used to determine which object explored and who
/// controlled it."
///
/// [CR 701.44c]: https://yawgatog.com/resources/magic-rules/#R70144c
#[test]
fn a_token_that_has_left_explores_as_a_creature_you_controlled() {
    let mut g = game();
    let before = life(&g);
    muster(&mut g);
    let me = g.me;
    let smite = g.give(me, SMITE.name, Zone::Hand);
    g.pick(cast(smite));
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 110);
}

/// An opponent takes the token with its ability on the stack, and it dies: they last controlled
/// it, so they explore, and it is a creature an opponent of yours controlled.
#[test]
fn a_creature_taken_before_it_died_explores_for_who_took_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    // Only lands are left for them to reveal, as for you.
    for name in [WATCHER.name, MUSTER.name, SMITE.name, MARTYR.name] {
        for _ in 0..2 {
            g.give(them, name, Zone::Exile);
        }
    }
    let before = life(&g);
    muster(&mut g);
    // You pass, and they take the token; then you kill it.
    g.choose(Choice(0));
    let theft = g.give(them, THEFT.name, Zone::Hand);
    g.pick(cast(theft));
    g.pass_both();
    let smite = g.give(me, SMITE.name, Zone::Hand);
    g.pick(cast(smite));
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 200);
}

/// A creature sacrificed to pay for its own explore had left before the ability was on the stack
/// to ask for its last-known information.
#[test]
fn a_creature_sacrificed_for_its_own_explore_explores() {
    let mut g = game();
    let before = life(&g);
    let me = g.me;
    let martyr = g.give(me, MARTYR.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: martyr,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 110);
}

/// The same explore by a token still there triggers the same abilities, each once.
#[test]
fn a_token_that_explores_triggers_each_ability_once() {
    let mut g = game();
    let before = life(&g);
    muster(&mut g);
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 110);
}
