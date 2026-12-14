//! Replacements that add to or multiply the damage a matching source would deal, as Torbran,
//! Thane of Red Fell ("If a red source you control would deal damage to an opponent or a
//! permanent an opponent controls, it deals that much damage plus 2 instead.") and Furnace of
//! Rath ("it deals double that damage") say (CR 614.1a). Each recipient of combat damage is its
//! own event and gets its own 2; damage to its controller's own permanents, damage from a
//! nonred source and damage of 0 get nothing; and when an addition meets a multiplier or a
//! prevention shield, the affected player chooses which applies first (CR 616.1).

use vellum_card::phrases::damage_plus;
use vellum_card::{
    DamageMatch, PreventSide, Prevention, Recipients, Replacement, effect::build::you,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, CardDef, Colors, Effect, Face, Objects, Players, Purpose, Types,
};
use crate::facade::decision::Decision;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Step, TurnStep, next,
};

/// Torbran's match: "a red source you control would deal damage to an opponent or a
/// permanent an opponent controls".
static RED_TO_OPPONENTS: DamageMatch = DamageMatch {
    source: Filter::All(&[Filter::Colors(Colors::RED), Filter::Whose(&Players::You)]),
    to: Some(Recipients::Both(
        Players::EachOpponent,
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::EachOpponent),
        },
    )),
    combat: None,
};

/// A creature card of the test pool.
const fn creature(power: i8, toughness: i8, colors: Colors) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        colors,
        ..Face::EMPTY
    }
}

static TORBRAN: CardDef = vellum_card::definition::card(
    "Test Torbran",
    &[creature(2, 4, Colors::RED)
        .abilities(&[Ability::replacing(&damage_plus(&RED_TO_OPPONENTS, 2))])],
);
static FURNACE: CardDef = vellum_card::definition::card(
    "Test Furnace",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::multiplies_damage(2))])],
);
/// "Prevent the next 2 damage that would be dealt to you this turn."
static MEND: CardDef = vellum_card::definition::card(
    "Test Mend",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&Effect::PreventDamage {
            to: Recipients::Players(you()),
            prevention: Prevention::Next(2),
            from: None,
            side: PreventSide::To,
            combat_only: false,
        })],
        ..Face::EMPTY
    }],
);
static RED: CardDef = vellum_card::definition::card("Test Red", &[creature(3, 5, Colors::RED)]);
static BLUE: CardDef = vellum_card::definition::card("Test Blue", &[creature(3, 5, Colors::BLUE)]);
static WALL: CardDef = vellum_card::definition::card("Test Wall", &[creature(0, 2, Colors::GREEN)]);

static TOWER: CardDef =
    vellum_card::definition::card("Test Tower", &[creature(0, 4, Colors::GREEN)]);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &TORBRAN, &FURNACE, &MEND, &RED, &BLUE, &WALL, &TOWER]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (1, TORBRAN.name),
    (1, FURNACE.name),
    (1, MEND.name),
    (2, RED.name),
    (1, BLUE.name),
    (3, WALL.name),
    (1, TOWER.name),
];

/// A game in which the starting player controls Torbran.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, TORBRAN.name, Zone::Battlefield);
    g
}

/// Deals `amount` damage from `source` to `to` outside combat, as an effect does, and returns
/// how much was dealt. Any question of order takes its first answer.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) -> u8 {
    let source = g.s.object_ref(source);
    // The test put the permanents onto the battlefield directly.
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

/// The question of order `deal` meets, and what each answer to it deals: the run is stopped
/// at the question, then replayed with each answer recorded.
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
fn a_red_source_deals_two_more_to_an_opponent_and_their_permanents() {
    let mut g = game();
    let them = g.them;
    let red = g.give(g.me, RED.name, Zone::Battlefield);
    let wall = g.give(g.them, WALL.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, red, Recipient::Player(them), 3), 5);
    let to = Recipient::Permanent(g.s.object_ref(wall));
    assert_eq!(deal(&mut g, red, to, 1), 3);
}

#[test]
fn a_nonred_source_gets_nothing() {
    let mut g = game();
    let them = g.them;
    let blue = g.give(g.me, BLUE.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, blue, Recipient::Player(them), 3), 3);
}

#[test]
fn damage_to_its_controller_or_their_own_creature_gets_nothing() {
    let mut g = game();
    let me = g.me;
    let red = g.give(g.me, RED.name, Zone::Battlefield);
    let wall = g.give(g.me, WALL.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, red, Recipient::Player(me), 3), 3);
    let to = Recipient::Permanent(g.s.object_ref(wall));
    assert_eq!(deal(&mut g, red, to, 3), 3);
}

#[test]
fn an_opponents_red_source_gets_nothing() {
    let mut g = game();
    let me = g.me;
    let red = g.give(g.them, RED.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, red, Recipient::Player(me), 3), 3);
}

/// "A source that would deal 0 damage deals none, so nothing is added."
#[test]
fn a_source_that_would_deal_no_damage_deals_none() {
    let mut g = game();
    let them = g.them;
    let red = g.give(g.me, RED.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, red, Recipient::Player(them), 0), 0);
}

/// A red creature that has left the battlefield before it deals its damage (as one sacrificed
/// to pay for its own ability) is still a red source its owner controlled.
#[test]
fn a_red_source_that_left_the_battlefield_still_gets_two_more() {
    let mut g = game();
    let them = g.them;
    let red = g.give(g.me, RED.name, Zone::Battlefield);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        red,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert_eq!(deal(&mut g, red, Recipient::Player(them), 2), 4);
}

/// Torbran's ruling on divided and assigned damage: "divide the original amount before adding
/// 2". The red 3/5 attacker, blocked by a 0/2 and a 0/4, assigns no lethal damage: 1 to the
/// 0/2 and 2 to the 0/4. Each is dealt 2 more, 3 and 4, and both die, where without the
/// addition neither would, and with one addition for the whole attack only one would.
#[test]
fn each_blocker_of_a_red_attacker_is_dealt_two_more() {
    let mut g = game();
    let red = g.give(g.me, RED.name, Zone::Battlefield);
    let first = g.give(g.them, WALL.name, Zone::Battlefield);
    let second = g.give(g.them, TOWER.name, Zone::Battlefield);
    // A land to play keeps the postcombat main phase a decision of the attacker's.
    g.give(g.me, LAND.name, Zone::Hand);
    g.at(g.me, TurnStep::BeginningOfCombat);
    let mut blockers = [first, second].into_iter();
    let mut attacked = false;
    loop {
        let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
            panic!("the game ended");
        };
        if g.s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        match d.kind {
            DecisionKind::Attacker if !attacked => {
                attacked = true;
                let c = (0..d.len() as u16)
                    .map(Choice)
                    .find(|&c| matches!(d.candidates.option(c), Some(Opt::Attack { slot, .. }) if slot == red))
                    .expect("the red attacker");
                g.choose(c);
            }
            DecisionKind::Blocker => match blockers.next() {
                Some(blocker) => g.pick(Opt::Block(blocker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => g.pick_object(red),
            DecisionKind::DamageDivision | DecisionKind::Attacker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
    assert_eq!(
        [first, second].map(|slot| g.s.object(slot).zone()),
        [Zone::Graveyard; 2]
    );
}

/// Torbran's ruling: "the player being dealt damage or the controller of the permanent being
/// dealt damage chooses an order in which to apply those effects." Lightning Bolt's 3 to the
/// opponent under Torbran and Furnace of Rath is (3 + 2) * 2 = 10 or 3 * 2 + 2 = 8.
#[test]
fn the_opponent_orders_an_addition_and_a_multiplier() {
    let mut g = game();
    let furnace = g.give(g.me, FURNACE.name, Zone::Battlefield);
    let red = g.give(g.me, RED.name, Zone::Battlefield);
    let torbran =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| g.s.definition_name(&g.t, slot) == TORBRAN.name);
    let (d, answers) = ordered(&g, red, Recipient::Player(g.them), 3);
    assert_eq!(
        (d.kind, d.prompt.purpose, d.player),
        (DecisionKind::ChooseObject, Purpose::Replace, g.them)
    );
    assert_eq!(
        answers,
        [
            (Opt::Object(furnace), 8),
            (Opt::Object(torbran.unwrap()), 10)
        ]
    );
}

/// Torbran and a shield that prevents the next 2 damage to the opponent: the opponent
/// chooses which applies first to a red source's 1 damage. "If all of the damage is
/// prevented, Torbran's effect no longer applies."
#[test]
fn the_opponent_orders_an_addition_and_a_prevention_shield() {
    let mut g = game();
    let red = g.give(g.me, RED.name, Zone::Battlefield);
    let mend = g.give(g.them, MEND.name, Zone::Hand);
    g.main(g.them);
    g.pick(cast(mend));
    g.pass_both();
    assert_eq!(g.s.object(mend).zone(), Zone::Graveyard);
    g.main(g.me);
    let (d, answers) = ordered(&g, red, Recipient::Player(g.them), 1);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Replace, g.them));
    // The shield first prevents the 1, and nothing is left to add to; adding first makes 3, of
    // which the shield prevents 2.
    assert_eq!(
        answers.iter().map(|&(_, dealt)| dealt).collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(answers[0].0, Opt::Object(mend));
}

#[test]
fn a_table_refuses_a_division_as_the_recipients() {
    static DIVIDED: DamageMatch = DamageMatch {
        to: Some(Recipients::Divided {
            spec: vellum_card::SpecIx::new(0),
            total: 2,
        }),
        ..DamageMatch::ANY
    };
    static BAD: CardDef = vellum_card::definition::card(
        "Test Divided Addition",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::replacing(&damage_plus(&DIVIDED, 1))])],
    );
    static BAD_CARDS: CardTable = CardTable::new(&[&LAND, &BAD]);
    let deck: &Decklist = &[(20, LAND.name), (1, BAD.name)];
    assert!(
        crate::facade::GameTable::new(
            vellum_kernel::format::Format::CONSTRUCTED,
            &BAD_CARDS,
            [deck, deck]
        )
        .is_err()
    );
}

/// The replacements render as their cards' Oracle text says them.
#[test]
fn damage_replacements_render_as_oracle_text() {
    static YOURS_TO_OPPONENTS: DamageMatch = DamageMatch {
        source: Filter::Whose(&Players::You),
        to: Some(Recipients::Players(Players::EachOpponent)),
        combat: Some(false),
    };
    static TORBRANS: Replacement = damage_plus(&RED_TO_OPPONENTS, 2);
    static TORTURE_PITS: Replacement = damage_plus(&YOURS_TO_OPPONENTS, 2);
    static FURNACES: Replacement = Replacement::multiplies_damage(2);
    let render =
        |r: &'static Replacement| vellum_card::render::render_ability(&Ability::replacing(r));
    assert_eq!(
        render(&TORBRANS),
        "If a red source you control would deal damage to an opponent or a permanent an \
         opponent controls, it deals that much damage plus 2 instead."
    );
    assert_eq!(
        render(&TORTURE_PITS),
        "If a source you control would deal noncombat damage to an opponent, it deals that \
         much damage plus 2 instead."
    );
    assert_eq!(
        render(&FURNACES),
        "If a source would deal damage to a permanent or player, it deals double that damage \
         to that permanent or player instead."
    );
}
