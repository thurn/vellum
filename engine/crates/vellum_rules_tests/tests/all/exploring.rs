//! Abilities about creatures that explore (CR 701.44), with test-only cards: what a token that
//! has ceased to exist explores as. No oracle plays these cards.

use vellum_card::Subject;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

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

static CARDS: CardTable = CardTable::new(&[&LAND, &MUSTER, &WATCHER]);
const DECK: &Decklist = &[(56, "Test Land"), (2, "Test Muster"), (2, "Test Watcher")];

/// A game in which you have a Test Watcher, and lands alone are left in your library.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, WATCHER.name, Zone::Battlefield);
    for name in [WATCHER.name, MUSTER.name] {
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
    let token = muster(&mut g);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        token,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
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
