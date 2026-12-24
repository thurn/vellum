//! The other forms of beholding ([CR 701.4a]): as an additional cost that lets a spell be cast as
//! though it had flash ([CR 601.3c]), and as an instruction, "you may behold a Dragon. If you do".
//!
//! [CR 601.3c]: https://yawgatog.com/resources/magic-rules/#R6013c
//! [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a

use vellum_card::prelude::*;
use vellum_card::{CostPart, SubtypeWords};

use super::LAND;
use super::cast::Game;
use crate::facade::card::Purpose;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Slot};

const DRAGON: Filter = Filter::Subtype(Subtype::Dragon);

/// "When this creature enters, you may behold a Dragon. If you do, you gain 3 life."
static MAY_BEHOLD: Ability = when_enters(&sequence(&[
    may(
        you(),
        &Effect::Keyword(&KeywordEffect::Behold { filter: &DRAGON }),
    ),
    if_then(if_you_do(), &gain_life(you(), 3)),
]));

const fn creature_card(dragon: bool, cost: u8, abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(if dragon {
            Subtypes::of(&[Subtype::Dragon])
        } else {
            Subtypes::of(&[Subtype::Human])
        }),
        cost: ManaCost::generic(cost),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

/// A Dragon, too dear to cast.
static WYRM: CardDef = card("Test Wyrm", &[creature_card(true, 9, &[])]);

/// A free Human that may behold as it enters.
static SCOUT: CardDef = card("Test Scout", &[creature_card(false, 0, &[MAY_BEHOLD])]);

/// A free Dragon that may behold as it enters.
static ELDER: CardDef = card("Test Elder", &[creature_card(true, 0, &[MAY_BEHOLD])]);

/// {1} sorcery: "You may cast this spell as though it had flash if you behold a Dragon as an
/// additional cost to cast it. You gain 1 life."
static FLARE: CardDef = card(
    "Test Flare",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::AdditionalForFlash {
            cost: ManaCost::NONE,
            parts: &[CostPart::behold(&DRAGON)],
        }],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {0} instant that does nothing much: "You gain 1 life."
static PAUSE: CardDef = card(
    "Test Pause",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const fn rule_enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

/// "You may cast spells as though they had flash."
static ORRERY: CardDef = card(
    "Test Orrery",
    &[rule_enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Any),
        when: When::AsInstant,
    })])],
);

/// "Players can cast spells only any time they could cast a sorcery."
static ORDER: CardDef = card(
    "Test Order",
    &[rule_enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastSpells(Filter::Any),
        when: When::OnlyAsSorcery,
    })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &WYRM, &SCOUT, &ELDER, &FLARE, &PAUSE, &ORRERY, &ORDER,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Wyrm"),
    (1, "Test Scout"),
    (2, "Test Elder"),
    (2, "Test Flare"),
    (1, "Test Pause"),
    (1, "Test Orrery"),
    (1, "Test Order"),
];

const PLAIN: Castings = Castings::NONE;
const BEHOLD: Castings = Castings::only(0);

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g
}

fn cast_with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Whether the open decision offers to cast `slot` plainly, and whether it does with the cost for
/// flash.
fn offers(g: &mut Game, slot: Slot) -> (bool, bool) {
    let d = g.current();
    let offered = |opt| (0..d.len()).any(|i| d.candidates.option(Choice(i as u16)) == Some(opt));
    (
        offered(cast_with(slot, PLAIN)),
        offered(cast_with(slot, BEHOLD)),
    )
}

/// Gives me priority in the other player's beginning of combat.
fn their_turn(g: &mut Game) {
    g.at(g.them, TurnStep::BeginningOfCombat);
    g.s.board().set_priority(g.me);
}

fn life(g: &Game) -> i32 {
    i32::from(g.s.player(g.me).life())
}

/// While a sorcery could be cast the spell is cast without the cost, so nothing is asked.
#[test]
fn a_cost_for_flash_is_not_offered_at_sorcery_speed() {
    let mut g = game();
    let flare = g.give(g.me, FLARE.name, Zone::Hand);
    assert_eq!(offers(&mut g, flare), (true, false));
    let wyrm = g.give(g.me, WYRM.name, Zone::Hand);
    g.s.board().set_known(g.them, wyrm, false);
    assert_eq!(offers(&mut g, flare), (true, false));
    g.pick(cast_with(flare, PLAIN));
    assert!(!g.s.knows(g.them, wyrm));
}

/// At any other time the spell can be cast only by beholding, and the card beheld is revealed.
#[test]
fn a_cost_for_flash_must_be_paid_at_instant_speed() {
    let mut g = game();
    let me = g.me;
    let flare = g.give(me, FLARE.name, Zone::Hand);
    g.give(g.them, WYRM.name, Zone::Battlefield);
    their_turn(&mut g);
    assert_eq!(offers(&mut g, flare), (false, false));
    let wyrm = g.give(me, WYRM.name, Zone::Hand);
    g.s.board().set_known(g.them, wyrm, false);
    assert_eq!(offers(&mut g, flare), (false, true));
    let before = life(&g);
    g.pick(cast_with(flare, BEHOLD));
    assert!(g.s.knows(g.them, wyrm));
    assert_eq!(g.s.object(wyrm).zone(), Zone::Hand);
    g.pass_both();
    assert_eq!(life(&g), before + 1);
}

/// The caster's own main phase is no time for a sorcery while a spell is on the stack.
#[test]
fn a_cost_for_flash_is_needed_in_response_to_a_spell() {
    let mut g = game();
    let me = g.me;
    let flare = g.give(me, FLARE.name, Zone::Hand);
    g.give(me, WYRM.name, Zone::Battlefield);
    let pause = g.give(me, PAUSE.name, Zone::Hand);
    g.pick(cast_with(pause, PLAIN));
    assert_eq!(offers(&mut g, flare), (false, true));
}

/// A spell that something else gives flash needs no cost for it, with or without a Dragon.
#[test]
fn a_cost_for_flash_is_not_offered_to_a_spell_with_flash() {
    for dragon in [false, true] {
        let mut g = game();
        let me = g.me;
        g.give(me, ORRERY.name, Zone::Battlefield);
        let flare = g.give(me, FLARE.name, Zone::Hand);
        if dragon {
            g.give(me, WYRM.name, Zone::Hand);
        }
        their_turn(&mut g);
        assert_eq!(offers(&mut g, flare), (true, false));
    }
}

/// A rule that limits spells to sorcery timing holds against flash that a cost bought too (see
/// CR 101.2).
#[test]
fn a_cost_for_flash_does_not_lift_a_limit_to_sorcery_speed() {
    let mut g = game();
    let me = g.me;
    g.give(me, ORDER.name, Zone::Battlefield);
    let flare = g.give(me, FLARE.name, Zone::Hand);
    g.give(me, WYRM.name, Zone::Hand);
    assert_eq!(offers(&mut g, flare), (true, false));
    their_turn(&mut g);
    assert_eq!(offers(&mut g, flare), (false, false));
}

/// Casts the free creature `name` and resolves it. Its trigger is on the stack.
fn enters(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast_with(slot, PLAIN));
    g.pass_both();
    assert_eq!(g.s.stack().len(), 1);
    slot
}

/// With no Dragon there is no question (see CR 608.2d).
#[test]
fn an_instruction_to_behold_asks_nothing_without_the_quality() {
    let mut g = game();
    g.give(g.them, WYRM.name, Zone::Battlefield);
    enters(&mut g, SCOUT.name);
    let before = life(&g);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(life(&g), before);
}

/// The player picks one object from their hand and permanents together. A card is revealed, and "if
/// you do" holds.
#[test]
fn an_instruction_to_behold_picks_from_the_hand_and_the_battlefield() {
    for from_hand in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let in_play = g.give(me, WYRM.name, Zone::Battlefield);
        let in_hand = g.give(me, WYRM.name, Zone::Hand);
        g.s.board().set_known(them, in_hand, false);
        enters(&mut g, SCOUT.name);
        let before = life(&g);
        g.pass_both();
        assert_eq!(g.current().kind, DecisionKind::YesNo);
        g.pick(Opt::Yes);
        assert_eq!(g.current().prompt.purpose, Purpose::Behold);
        g.pick_object(if from_hand { in_hand } else { in_play });
        assert_eq!(g.s.knows(them, in_hand), from_hand);
        assert_eq!(g.s.object(in_hand).zone(), Zone::Hand);
        assert_eq!(g.s.object(in_play).zone(), Zone::Battlefield);
        assert_eq!(life(&g), before + 3);
    }
}

/// A player who declines beholds nothing and shows nothing.
#[test]
fn a_player_may_decline_to_behold() {
    let mut g = game();
    let wyrm = g.give(g.me, WYRM.name, Zone::Hand);
    g.s.board().set_known(g.them, wyrm, false);
    enters(&mut g, SCOUT.name);
    let before = life(&g);
    g.pass_both();
    g.pick(Opt::No);
    assert!(!g.s.knows(g.them, wyrm));
    assert_eq!(life(&g), before);
}

/// A Dragon may behold itself, on the battlefield or from the hand it was returned to.
#[test]
fn an_ability_may_behold_its_own_source() {
    for returned in [false, true] {
        let mut g = game();
        let elder = enters(&mut g, ELDER.name);
        if returned {
            let mut sink = crate::facade::replacement::event::Sink::off();
            g.s.move_object(
                &mut sink,
                elder,
                Zone::Hand,
                crate::facade::zone::Place::Top,
            )
            .unwrap();
        }
        let before = life(&g);
        g.pass_both();
        g.pick(Opt::Yes);
        assert_eq!(life(&g), before + 3);
    }
}
