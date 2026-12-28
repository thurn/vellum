//! A mana ability that taps X other permanents its controller picks, with a test-only artifact:
//! "{T}, Pay 2 life, Tap X untapped artifacts you control: Add X mana in any combination of colors."

use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, Face, Filter, ManaColor, ObjectAbility, Purpose,
    Term, Types, Zone,
};
use vellum_kernel::Number as _;

use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Opt, Profile};

static LOOM: CardDef = vellum_card::definition::card(
    "Test Loom",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::Life(2),
                CostPart::tap_x(Filter::Types(Types::ARTIFACT)),
            ]),
            &[Term::counted_each_of(0b1_1111, Amount::X)],
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BAUBLE: CardDef = vellum_card::definition::card(
    "Test Bauble",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LOOM, &BAUBLE]);

/// The player to act controls the loom and as many baubles, with this much life.
fn game(baubles: usize, life: u8) -> (Game, Slot, Vec<Slot>) {
    let deck = &[(30, LOOM.name), (30, BAUBLE.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let loom = g.give(g.me, LOOM.name, Zone::Battlefield);
    let baubles = (0..baubles)
        .map(|_| g.give(g.me, BAUBLE.name, Zone::Battlefield))
        .collect();
    g.s.board().set_life(g.me, life.into());
    (g, loom, baubles)
}

const fn weave(loom: Slot) -> Opt {
    Opt::Activate {
        slot: loom,
        ability: ObjectAbility::own(0),
    }
}

fn is_offered(g: &mut Game, loom: Slot) -> bool {
    let d = g.current();
    index_of(&d, weave(loom)).is_some()
}

fn life(g: &Game) -> i64 {
    g.s.player(g.me).life().to_i64()
}

#[test]
fn it_needs_the_life_and_another_permanent_to_tap() {
    let (mut g, loom, _) = game(1, 2);
    assert!(is_offered(&mut g, loom));
    let (mut g, loom, _) = game(1, 1);
    assert!(!is_offered(&mut g, loom));
    // Its own {T} taps it, so it is not one of the artifacts X counts.
    let (mut g, loom, _) = game(0, 20);
    assert!(!is_offered(&mut g, loom));
}

#[test]
fn x_is_how_many_the_player_taps() {
    let (mut g, loom, baubles) = game(3, 20);
    g.pick(weave(loom));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::TapCost, "{d:?}");
    assert_eq!(d.prompt.most, 3, "{d:?}");
    // Nothing is paid until the player has picked.
    assert_eq!(life(&g), 20);
    assert!(index_of(&d, Opt::Object(loom)).is_none(), "{d:?}");
    // Three alike are one option, and each pick leaves one fewer.
    let mut picked = 0;
    while picked < 2 {
        let d = g.current();
        let one = (d.candidates.options())
            .find(|option| matches!(option, Opt::Object(_)))
            .unwrap_or_else(|| panic!("{d:?}"));
        g.pick(one);
        picked += 1;
    }
    g.pick(Opt::Done);
    let tapped = |g: &Game| {
        (baubles.iter())
            .filter(|&&bauble| g.s.object(bauble).is_tapped())
            .count()
    };
    assert_eq!(tapped(&g), 2);
    assert!(g.s.object(loom).is_tapped());
    assert_eq!(life(&g), 18);
    for _ in 0..2 {
        let d = g.current();
        assert_eq!(d.prompt.purpose, Purpose::ManaColor, "{d:?}");
        g.choose(crate::facade::Choice(0));
    }
    let made: i64 = (ManaColor::ALL.iter())
        .map(|&color| i64::from(g.s.player(g.me).mana().amounts()[color.index()]))
        .sum();
    assert_eq!(made, 2);
    assert!(!is_offered(&mut g, loom));
}

#[test]
fn a_player_may_tap_nothing_for_no_mana() {
    let (mut g, loom, baubles) = game(1, 20);
    g.pick(weave(loom));
    g.pick(Opt::Done);
    assert!(g.s.object(loom).is_tapped());
    assert!(!g.s.object(baubles[0]).is_tapped());
    assert_eq!(life(&g), 18);
    let left: i64 = (g.s.player(g.me).mana().amounts().iter())
        .map(|&n| i64::from(n))
        .sum();
    assert_eq!(left, 0);
}
