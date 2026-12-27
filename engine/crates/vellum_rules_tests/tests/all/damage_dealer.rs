//! "Whenever an Archer you control deals damage to a creature, that Archer deals that much damage
//! to that creature's controller" ([`vellum_card::Objects::TriggeredDealer`]): the source of the
//! damage is named beside the creature dealt it, and each is read as it last existed once it has
//! left (see CR 608.2h).

use vellum_card::definition::card;
use vellum_card::effect::build::{
    controller_of, creature, damage_from, destroy, target, that_card, that_source, yours,
};
use vellum_card::{
    Ability, Amount, CardDef, Dealing, DealtTo, Face, Filter, Keywords, ManaCost, Recipients,
    Subject, Subtype, Subtypes, TargetSpec, Trigger, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use super::countdowns::settle;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const ARCHER: Face = FREE
    .types(Types::CREATURE)
    .subtypes(Subtypes::of(&[Subtype::Archer]));

/// A 2/9 Archer with the ability.
static CAPTAIN: CardDef = card(
    "Test Captain",
    &[ARCHER
        .power_toughness(2, 9)
        .abilities(&[Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[Filter::Subtype(Subtype::Archer), yours()])),
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&damage_from(
            that_source(),
            &Recipients::Players(controller_of(that_card())),
            Amount::Carried,
        ))])],
);
/// A 3/9 Archer with lifelink.
static LINKED: CardDef = card(
    "Test Linked",
    &[ARCHER.power_toughness(3, 9).keywords(Keywords::LIFELINK)],
);
/// A 2/9 with no types.
static BEAST: CardDef = card(
    "Test Beast",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
/// "Destroy target creature."
static KILL: CardDef = card(
    "Test Kill",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &CAPTAIN, &LINKED, &BEAST, &KILL]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, CAPTAIN.name),
    (3, LINKED.name),
    (4, BEAST.name),
    (3, KILL.name),
];
static PLAIN_CARDS: CardTable = CardTable::new(&[&LAND, &LINKED, &BEAST]);
const PLAIN_DECK: &Decklist = &[(30, LAND.name), (4, LINKED.name), (4, BEAST.name)];

/// A game with the captain and the lifelinked Archer of the starting player's, and a creature of
/// the other's.
fn game() -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let captain = g.give(g.me, CAPTAIN.name, Zone::Battlefield);
    let linked = g.give(g.me, LINKED.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAST.name, Zone::Battlefield);
    (g, [captain, linked, theirs])
}

/// Deals `amount` damage that isn't combat damage from `source` to `to`.
fn deal(g: &mut Game, source: Slot, to: Slot, amount: u8) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let to = Recipient::Permanent(g.s.object_ref(to));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap();
}

/// The life totals of the starting player and of the other.
fn life(g: &Game) -> (i64, i64) {
    (
        g.s.player(g.me).life().into(),
        g.s.player(g.them).life().into(),
    )
}

/// Casts the destroy spell on `slot` with the trigger on the stack, and resolves the spell.
fn kill(g: &mut Game, slot: Slot) {
    // Several triggers are put on the stack in the order they are offered.
    while g.current().kind == DecisionKind::TriggerOrder {
        g.choose(Choice(0));
    }
    let spell = g.give(g.me, KILL.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick_object(slot);
    g.pass_both();
    assert_ne!(g.s.object(slot).zone(), Zone::Battlefield);
}

#[test]
fn that_archer_deals_as_much_to_the_creatures_controller() {
    let (mut g, [captain, linked, theirs]) = game();
    deal(&mut g, captain, theirs, 2);
    settle(&mut g);
    assert_eq!(life(&g), (20, 18));
    // The Archer is the source, so its lifelink counts and not the captain's lack of it.
    deal(&mut g, linked, theirs, 3);
    let before = life(&g);
    settle(&mut g);
    assert_eq!(life(&g), (before.0 + 3, before.1 - 3));
}

#[test]
fn other_creatures_and_the_archers_of_others_trigger_nothing() {
    let (mut g, [captain, _, theirs]) = game();
    let mine = g.give(g.me, BEAST.name, Zone::Battlefield);
    let enemy = g.give(g.them, LINKED.name, Zone::Battlefield);
    deal(&mut g, mine, theirs, 2);
    deal(&mut g, enemy, captain, 2);
    assert!(g.s.triggers().is_empty());
}

/// "That creature's controller" is you if the creature is yours.
#[test]
fn damage_to_your_own_creature_is_dealt_to_you() {
    let (mut g, [captain, linked, _]) = game();
    deal(&mut g, captain, linked, 2);
    settle(&mut g);
    assert_eq!(life(&g), (18, 20));
}

/// The Archer is read as it last existed, lifelink included.
#[test]
fn an_archer_that_has_left_still_deals_the_damage() {
    let (mut g, [_, linked, theirs]) = game();
    deal(&mut g, linked, theirs, 3);
    let before = life(&g);
    kill(&mut g, linked);
    settle(&mut g);
    assert_eq!(life(&g), (before.0 + 3, before.1 - 3));
}

/// Its controller is the last one it had.
#[test]
fn a_creature_that_has_died_still_has_a_controller() {
    let (mut g, [captain, _, theirs]) = game();
    deal(&mut g, captain, theirs, 2);
    kill(&mut g, theirs);
    settle(&mut g);
    assert_eq!(life(&g), (20, 18));
}

#[test]
fn both_may_have_left() {
    let (mut g, [_, linked, theirs]) = game();
    deal(&mut g, linked, theirs, 3);
    let before = life(&g);
    kill(&mut g, linked);
    kill(&mut g, theirs);
    settle(&mut g);
    assert_eq!(life(&g), (before.0 + 3, before.1 - 3));
}

/// The player who controls the creature as the ability resolves is dealt the damage.
#[test]
fn the_creatures_controller_now_is_dealt_it() {
    let (mut g, [captain, _, theirs]) = game();
    deal(&mut g, captain, theirs, 2);
    let _ = g.current();
    g.s.board().set_controller(theirs, g.me);
    settle(&mut g);
    assert_eq!(life(&g), (18, 20));
}

/// Two creatures dealt damage by one Archer, and one dealt damage by two, are two events each.
#[test]
fn each_source_and_creature_is_a_trigger_of_its_own() {
    let (mut g, [captain, linked, theirs]) = game();
    let other = g.give(g.them, BEAST.name, Zone::Battlefield);
    deal(&mut g, captain, theirs, 1);
    deal(&mut g, captain, other, 2);
    assert_eq!(g.s.triggers().len(), 2);
    settle(&mut g);
    assert_eq!(life(&g), (20, 17));
    deal(&mut g, captain, theirs, 1);
    deal(&mut g, linked, theirs, 3);
    let before = life(&g);
    kill(&mut g, linked);
    settle(&mut g);
    // Only the 3 damage is dealt by the source with lifelink.
    assert_eq!(life(&g), (before.0 + 3, before.1 - 4));
}

#[test]
fn two_captains_each_have_the_archer_deal_it() {
    let (mut g, [_, linked, theirs]) = game();
    g.give(g.me, CAPTAIN.name, Zone::Battlefield);
    deal(&mut g, linked, theirs, 3);
    let before = life(&g);
    kill(&mut g, linked);
    settle(&mut g);
    assert_eq!(life(&g), (before.0 + 6, before.1 - 6));
}

/// A game without the ability keeps no source beside a trigger.
#[test]
fn a_game_without_the_ability_carries_no_source() {
    let mut g = Game::with(&PLAIN_CARDS, PLAIN_DECK, Profile::EXACT);
    assert!(!g.t.can(Capability::CarriesEntrants));
    let mine = g.give(g.me, LINKED.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAST.name, Zone::Battlefield);
    deal(&mut g, mine, theirs, 3);
    assert!(g.s.triggers().is_empty());
    assert_eq!(life(&g), (23, 20));
}
