//! Replacements that take from the damage a source would deal, as Lashknife Barrier's "If a
//! source would deal damage to a creature you control, it deals that much damage minus 1 to that
//! creature instead." (CR 614.1a). It is no prevention, so it also lessens damage that can't be
//! prevented. Several of them each apply, and when one meets a multiplier, the controller of the
//! creature chooses which applies first (CR 616.1).

use vellum_card::effect::build::{creature, permanents, yours};
use vellum_card::prelude::{Governed, Purpose, RuleChange, When, card};
use vellum_card::{DamageMatch, Recipients, Replacement};

use super::LAND;
use super::cast::Game;
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::decision::Decision;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const YOUR_CREATURES: Filter = Filter::All(&[creature(), yours()]);

static TO_YOUR_CREATURES: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(permanents(YOUR_CREATURES))),
    ..DamageMatch::ANY
};

static LESS: Replacement = Replacement::deals_less(&TO_YOUR_CREATURES, 1);

/// "If a spell would deal damage to a permanent or player, it deals that much damage minus 1 to that
/// permanent or player instead."
static LESS_BY_SPELLS: Replacement = Replacement::deals_less(
    &DamageMatch {
        source: Filter::InZone(vellum_card::Zone::Stack),
        ..DamageMatch::ANY
    },
    1,
);

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

static BARRIER: CardDef = card("Test Barrier", &[enchantment(&[Ability::replacing(&LESS)])]);
static FURNACE: CardDef = card(
    "Test Furnace",
    &[enchantment(&[Ability::replacing(
        &Replacement::multiplies_damage(2),
    )])],
);
/// "Damage can't be prevented."
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable Damage",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::PreventDamage { combat_only: false },
        when: When::Never,
    })])],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(9),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BARRIER, &FURNACE, &UNPREVENTABLE, &BEAR]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (2, BARRIER.name),
    (1, FURNACE.name),
    (1, UNPREVENTABLE.name),
    (2, BEAR.name),
];

/// A game with a creature of each player, the opponent's one behind `barriers` Barriers, and the
/// two creatures.
fn game(barriers: usize) -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..barriers {
        g.give(g.them, BARRIER.name, Zone::Battlefield);
    }
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    (g, mine, theirs)
}

/// Deals `amount` damage from `source` to `to` outside combat and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) -> u8 {
    let source = g.s.object_ref(source);
    // The test put the permanents onto the battlefield directly.
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

/// The question of order `deal` meets, and what each answer to it deals.
fn ordered(g: &Game, source: Slot, to: Recipient, amount: u8) -> (Decision, Vec<(Opt, u8)>) {
    let attempt = |answers: &[u8]| {
        let (mut s, mut x) = (g.s, crate::facade::Scratch::new());
        let source = s.object_ref(source);
        crate::facade::continuous::layers::refresh(&mut s, &g.t, &mut x.events).unwrap();
        x.events.asking.begin(answers, true).unwrap();
        let mut game = crate::facade::game::Game::new(&mut s, &g.t, &mut x.events);
        let dealt = crate::facade::combat::damage::deal(&mut game, source, to, amount, false);
        (dealt, x.events.asking.end())
    };
    let (stopped, asked) = attempt(&[]);
    assert!(stopped.is_err(), "the order was not asked");
    let d = asked.expect("a question of order");
    let answers = (0..d.len() as u16)
        .map(|i| {
            let (dealt, more) = attempt(&[u8::try_from(i).unwrap()]);
            assert!(more.is_none(), "a second question");
            (d.candidates.option(Choice(i)).unwrap(), dealt.unwrap())
        })
        .collect();
    (d, answers)
}

#[test]
fn one_takes_1_from_damage_to_its_controllers_creatures_only() {
    let (mut g, mine, theirs) = game(1);
    let them = g.them;
    let to = Recipient::Permanent(g.s.object_ref(theirs));
    assert_eq!(deal(&mut g, mine, to, 3), 2);
    assert_eq!(deal(&mut g, mine, to, 1), 0);
    assert_eq!(deal(&mut g, mine, Recipient::Player(them), 3), 3);
    let to = Recipient::Permanent(g.s.object_ref(mine));
    assert_eq!(deal(&mut g, theirs, to, 3), 3);
}

#[test]
fn two_of_them_each_take_1() {
    let (mut g, mine, theirs) = game(2);
    let to = Recipient::Permanent(g.s.object_ref(theirs));
    assert_eq!(deal(&mut g, mine, to, 5), 3);
    assert_eq!(deal(&mut g, mine, to, 2), 0);
}

#[test]
fn damage_that_cant_be_prevented_is_lessened_too() {
    let (mut g, mine, theirs) = game(1);
    g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    let to = Recipient::Permanent(g.s.object_ref(theirs));
    assert_eq!(deal(&mut g, mine, to, 3), 2);
}

/// 3 damage is (3 - 1) * 2 = 4 or 3 * 2 - 1 = 5, as the creature's controller chooses.
#[test]
fn its_controller_orders_it_and_a_multiplier() {
    let (mut g, mine, theirs) = game(1);
    g.give(g.me, FURNACE.name, Zone::Battlefield);
    let to = Recipient::Permanent(g.s.object_ref(theirs));
    let (d, answers) = ordered(&g, mine, to, 3);
    assert_eq!(
        (d.kind, d.prompt.purpose, d.player),
        (DecisionKind::ChooseObject, Purpose::Replace, g.them)
    );
    assert_eq!(
        answers.iter().map(|&(_, dealt)| dealt).collect::<Vec<_>>(),
        [4, 5]
    );
}

#[test]
fn it_renders_as_oracle_text() {
    assert_eq!(
        vellum_card_text::render_ability(&Ability::replacing(&LESS)),
        "If a source would deal damage to a creature you control, it deals that much damage \
         minus 1 to that creature instead."
    );
    assert_eq!(
        vellum_card_text::render_ability(&Ability::replacing(&LESS_BY_SPELLS)),
        "If a spell would deal damage to a permanent or player, it deals that much damage minus 1 to \
         that permanent or player instead."
    );
}
