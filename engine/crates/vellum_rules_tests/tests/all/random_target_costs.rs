//! A spell with targets chosen at random, some of which raise its cost: the draw doesn't depend on
//! what its caster can pay, and a draw they can't pay for undoes the cast (see [CR 734.1]): "If the
//! action was casting a spell, the spell returns to the zone it came from."
//!
//! Test cards, as no printed spell draws its own targets at random. Goblin Test Pilot's scenarios
//! show the same of an activated ability.
//!
//! [CR 734.1]: https://yawgatog.com/resources/magic-rules/#R7341

use vellum_card::effect::build::{destroy, target};
use vellum_card::{
    Ability, CardDef, Face, Filter, Players, Recipients, RuleChange, SpellCost, TargetKind,
    TargetSpec, Types, card, mana,
};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::chance::Chance;
use crate::facade::ids::LargeSlot;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Opt, Profile, Replay, Scratch, Step, apply,
    next,
};

/// "Destroy two target creatures chosen at random."
static STORM: CardDef = card(
    "Test Random Storm",
    &[Face {
        cost: mana("{1}{W}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::exactly(2, TargetKind::Permanent, CREATURE).at_random())
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// "Spells your opponents cast that target an artifact cost {2} more to cast."
static WARDEN: CardDef = card(
    "Test Random Warden",
    &[Face {
        cost: mana("{9}"),
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Targets {
                what: &Recipients::Permanents(vellum_card::Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::ARTIFACT),
                }),
                only: false,
            },
            SpellCost::More(2),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static GOLEM: CardDef = card(
    "Test Random Golem",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &STORM, &WARDEN, &GOLEM]);
const DECK: &Decklist = &[
    (44, "Test Land"),
    (4, "Test Bear"),
    (4, "Test Random Storm"),
    (4, "Test Random Warden"),
    (4, "Test Random Golem"),
];

/// Casts the spell with `lands` lands while an opponent has two bears and a golem that costs {2}
/// more to target, and the draws come up `rolls`. Returns whether the spell was cast. One that was
/// not leaves everything as it was, and is offered again.
fn is_cast(lands: usize, rolls: [u8; 2]) -> bool {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    for _ in 0..lands {
        g.give(me, "Test Land", Zone::Battlefield);
    }
    let mut golem = None;
    for name in [
        "Test Bear",
        "Test Bear",
        "Test Random Golem",
        "Test Random Warden",
    ] {
        let slot = g.give(them, name, Zone::Battlefield);
        if name == GOLEM.name {
            golem = Some(slot);
        }
    }
    let golem: LargeSlot = golem.expect("the golem").into();
    let spell: LargeSlot = g.give(me, "Test Random Storm", Zone::Hand).into();
    // Only the larger layout has room for the state a cast may go back to.
    let mut s = g.s.widen();
    let mut x = Scratch::<Large>::new();
    (x.events).set_chance(Some(Chance::default().with_rolls(&rolls)));
    let offer = |s: &mut crate::facade::state::State<Large>, x: &mut Scratch<Large>| {
        let Step::Decide(d) = next(s, &g.t, x, &mut Replay) else {
            panic!("the game goes on");
        };
        assert_eq!((d.kind, d.player), (DecisionKind::Priority, me));
        (0..d.len()).map(Choice::at).find(
            |&c| matches!(d.candidates.option(c), Some(Opt::Cast { slot, .. }) if slot == spell),
        )
    };
    let cast = offer(&mut s, &mut x).expect("two bears can be paid for");
    let tapped = |s: &crate::facade::state::State<Large>| {
        (s.battlefield().iter())
            .filter(|&&slot| s.object(slot).is_tapped())
            .count()
    };
    apply(&mut s, &g.t, &mut x, &mut Replay, cast);
    assert!(
        !s.may_undo_cast(),
        "nothing is kept once the cast is settled"
    );
    if s.object(spell).zone() == Zone::Stack {
        assert_eq!(s.stack().len(), 1);
        let taxed = (s.stack()[0].targets.iter()).any(|target| {
            target
                .as_object()
                .is_some_and(|object| object.slot == golem)
        });
        assert_eq!(tapped(&s), if taxed { 4 } else { 2 });
        return true;
    }
    assert_eq!(s.object(spell).zone(), Zone::Hand);
    assert!(s.stack().is_empty());
    assert_eq!(tapped(&s), 0);
    let again = offer(&mut s, &mut x);
    assert!(again.is_some(), "the same cast is offered again");
    false
}

/// Every pair of draws from the three creatures: two bears in either order, and four with the golem.
const DRAWS: [[u8; 2]; 6] = [[1, 1], [1, 2], [2, 1], [2, 2], [3, 1], [3, 2]];

#[test]
fn a_random_target_that_cannot_be_paid_for_undoes_the_cast() {
    let cast = DRAWS.map(|rolls| is_cast(2, rolls));
    assert_eq!(cast.iter().filter(|&&cast| cast).count(), 2, "{cast:?}");
}

#[test]
fn every_random_target_is_paid_for_with_mana_enough() {
    assert_eq!(DRAWS.map(|rolls| is_cast(4, rolls)), [true; 6]);
}
