//! A resolving effect that gives a player protection from a color (see CR 702.16e), as Faith's
//! Shield does: "You and each permanent you control gain protection from the color of your choice
//! until end of turn." One color is chosen for all of them.

use vellum_card::effect::build::{
    change_rule, deal_damage_to, modify, permanents, sequence, target_player,
};
use vellum_card::prelude::{
    Ability, CardDef, Colors, Duration, Effect, Face, Filter, Governed, ManaCost, Modification,
    Players, Protection, RuleChange, Subtype, Subtypes, TargetSpec, TurnStep, Types, When, card,
};

use super::LAND;
use super::cast::{Game, cast};
use super::hexproof_stun::advance;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);

const fn gain(from: Protection) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::PlayerProtection(from),
        when: When::AsUsual,
    }
}

static SHIELD: CardDef = card(
    "Test Shield",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            change_rule(
                &const { gain(Protection::ChosenColor) },
                Duration::EndOfTurn,
            ),
            modify(
                permanents(Filter::Whose(&Players::You)),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
        ]))])],
);

/// "You gain protection from black and from red until end of turn."
static WARD: CardDef = card(
    "Test Ward",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&change_rule(
            &const { gain(Protection::Colors(Colors::BLACK.union(Colors::RED))) },
            Duration::EndOfTurn,
        ))])],
);

/// "This spell deals 2 damage to target player."
static STRIKE: Effect = deal_damage_to(target_player(), 2);
static STRIKES: Ability = Ability::spell()
    .target(&TargetSpec::player())
    .effect(&STRIKE);
const SPELL: Face = FREE
    .types(Types::INSTANT)
    .abilities(std::slice::from_ref(&STRIKES));
static RED_BOLT: CardDef = card("Test Red Bolt", &[SPELL.colors(Colors::RED)]);
static BLUE_BOLT: CardDef = card("Test Blue Bolt", &[SPELL.colors(Colors::BLUE)]);

const BODY: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2);
static RED_BEAR: CardDef = card("Test Red Bear", &[BODY.colors(Colors::RED)]);
static BLUE_BEAR: CardDef = card("Test Blue Bear", &[BODY.colors(Colors::BLUE)]);

static CURSE: CardDef = card(
    "Test Red Curse",
    &[FREE
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .colors(Colors::RED)
        .abilities(&[Ability::spell().target(&TargetSpec::player())])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SHIELD, &WARD, &RED_BOLT, &BLUE_BOLT, &RED_BEAR, &BLUE_BEAR, &CURSE,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (2, SHIELD.name),
    (2, WARD.name),
    (2, RED_BOLT.name),
    (2, BLUE_BOLT.name),
    (2, RED_BEAR.name),
    (2, BLUE_BEAR.name),
    (2, CURSE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The starting player casts the shield and chooses `color`, the one question it asks.
fn shield(g: &mut Game, color: Colors) {
    let slot = g.give(g.me, SHIELD.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    let number = Colors::EACH.iter().position(|&each| each == color).unwrap();
    g.pick(Opt::Number(u8::try_from(number).unwrap()));
    assert!(
        !g.is_paused(),
        "one color is chosen for the player and the permanents"
    );
}

fn deal(g: &mut Game, source: Slot, to: Seat) -> u8 {
    let source = g.s.object_ref(source);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, Recipient::Player(to), 2, false).unwrap()
}

/// Whether `spell`, cast by the other player, may target the starting player.
fn may_target(g: &mut Game, spell: &CardDef) -> bool {
    let (me, them) = (g.me, g.them);
    let slot = g.give(them, spell.name, Zone::Hand);
    g.pick(Opt::Pass);
    g.pick(cast(slot));
    let d = g.decide();
    // With one legal target, its own caster, nothing is asked.
    (0..d.len()).any(|i| d.candidates.option(Choice(i as u16)) == Some(Opt::Player(me)))
}

#[test]
fn damage_from_the_chosen_color_is_prevented_until_the_turn_ends() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let red = g.give(them, RED_BEAR.name, Zone::Battlefield);
    let blue = g.give(them, BLUE_BEAR.name, Zone::Battlefield);
    let mine = g.give(me, BLUE_BEAR.name, Zone::Battlefield);
    shield(&mut g, Colors::RED);
    assert_eq!(deal(&mut g, red, me), 0);
    assert_eq!(deal(&mut g, blue, me), 2);
    // Only the player who gained it has it.
    assert_eq!(deal(&mut g, red, them), 2);
    // The permanents have the same color's.
    let colors = |g: &Game, slot| g.s.protection(g.s.permanent_at(slot).unwrap()).colors();
    assert_eq!(colors(&g, mine), Colors::RED);
    assert_eq!(colors(&g, red), Colors::NONE);
    advance(&mut g, them, TurnStep::Upkeep);
    assert_eq!(deal(&mut g, red, me), 2);
    assert_eq!(colors(&g, mine), Colors::NONE);
}

/// Two effects of one card share the number of their rule change, and each keeps its own color.
#[test]
fn two_shields_each_keep_their_color() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let red = g.give(them, RED_BEAR.name, Zone::Battlefield);
    let blue = g.give(them, BLUE_BEAR.name, Zone::Battlefield);
    shield(&mut g, Colors::RED);
    shield(&mut g, Colors::BLUE);
    assert_eq!(deal(&mut g, red, me), 0);
    assert_eq!(deal(&mut g, blue, me), 0);
}

#[test]
fn a_spell_of_the_chosen_color_cant_target_the_player() {
    let mut g = game();
    shield(&mut g, Colors::RED);
    assert!(!may_target(&mut g, &RED_BOLT));
    let mut g = game();
    shield(&mut g, Colors::RED);
    assert!(may_target(&mut g, &BLUE_BOLT));
}

/// See CR 702.16c: an Aura of the color attached to the player is put into its owner's graveyard.
#[test]
fn an_aura_of_the_chosen_color_falls_off_the_player() {
    for (color, stays) in [(Colors::RED, false), (Colors::WHITE, true)] {
        let mut g = game();
        let me = g.me;
        let curse = g.give(me, CURSE.name, Zone::Hand);
        g.pick(cast(curse));
        g.pick(Opt::Player(me));
        g.pass_both();
        assert_eq!(g.s.object(curse).enchanted_player(), Some(me));
        shield(&mut g, color);
        let _ = g.decide();
        assert_eq!(g.s.object(curse).zone() == Zone::Battlefield, stays);
    }
}

#[test]
fn named_colors_are_kept_without_a_question() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let red = g.give(them, RED_BEAR.name, Zone::Battlefield);
    let blue = g.give(them, BLUE_BEAR.name, Zone::Battlefield);
    let ward = g.give(me, WARD.name, Zone::Hand);
    g.pick(cast(ward));
    g.pass_both();
    assert!(!g.is_paused());
    assert_eq!(deal(&mut g, red, me), 0);
    assert_eq!(deal(&mut g, blue, me), 2);
}

/// "Until your next turn, you and planeswalkers you control gain protection from target opponent."
static OATH: CardDef = card(
    "Test Oath",
    &[FREE.types(Types::SORCERY).abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            change_rule(
                &const { gain(Protection::TARGET_PLAYER) },
                Duration::UntilYourNextTurn,
            ),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddProtection(Protection::TARGET_PLAYER)],
                Duration::UntilYourNextTurn,
            ),
        ]))])],
);
static WALKER: CardDef = card("Test Walker", &[FREE.types(Types::PLANESWALKER).loyalty(4)]);
static PEST: CardDef = card(
    "Test Pest",
    &[FREE
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[Ability::spell().target(&TargetSpec::permanent(Filter::Any))])],
);

static OATH_CARDS: CardTable =
    CardTable::new(&[&LAND, &OATH, &WALKER, &PEST, &RED_BOLT, &RED_BEAR, &CURSE]);
const OATH_DECK: &Decklist = &[
    (20, LAND.name),
    (2, OATH.name),
    (2, WALKER.name),
    (2, PEST.name),
    (2, RED_BOLT.name),
    (2, RED_BEAR.name),
    (2, CURSE.name),
];

fn oath(g: &mut Game) {
    let slot = g.give(g.me, OATH.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    assert!(!g.is_paused());
}

/// See CR 702.16k: protection from a player is from each object the player controls, whatever its
/// colors, and each they own that nobody controls. It asks who controls the source now.
#[test]
fn protection_from_the_targeted_opponent_follows_who_controls_the_source() {
    let mut g = Game::with(&OATH_CARDS, OATH_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, RED_BEAR.name, Zone::Battlefield);
    let mine = g.give(me, RED_BEAR.name, Zone::Battlefield);
    let buried = g.give(them, RED_BEAR.name, Zone::Graveyard);
    oath(&mut g);
    oath(&mut g);
    assert_eq!(deal(&mut g, theirs, me), 0);
    assert_eq!(deal(&mut g, buried, me), 0);
    assert_eq!(deal(&mut g, mine, me), 2);
    // Only the player who gained it has it.
    assert_eq!(deal(&mut g, theirs, them), 2);
    g.s.board().set_controller(theirs, me);
    g.s.board().set_controller(mine, them);
    assert_eq!(deal(&mut g, theirs, me), 2);
    assert_eq!(deal(&mut g, mine, me), 0);
    assert!(!may_target(&mut g, &RED_BOLT));
}

#[test]
fn protection_from_an_opponent_lasts_through_their_turn() {
    let mut g = Game::with(&OATH_CARDS, OATH_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bear = g.give(them, RED_BEAR.name, Zone::Battlefield);
    oath(&mut g);
    advance(&mut g, them, TurnStep::PrecombatMain);
    assert_eq!(g.s.turn().number(), 2);
    assert_eq!(deal(&mut g, bear, me), 0);
    advance(&mut g, me, TurnStep::PrecombatMain);
    assert_eq!(g.s.turn().number(), 3);
    assert_eq!(deal(&mut g, bear, me), 2);
}

/// The planeswalkers are those controlled as the effect begins (see CR 611.2c), and Auras that the
/// opponent controls fall off them and off the player (see CR 702.16c).
#[test]
fn planeswalkers_gained_later_are_not_protected_and_the_opponents_auras_fall_off() {
    let mut g = Game::with(&OATH_CARDS, OATH_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let walker = g.give(me, WALKER.name, Zone::Battlefield);
    let curse = g.give(me, CURSE.name, Zone::Hand);
    g.pick(cast(curse));
    g.pick(Opt::Player(me));
    g.pass_both();
    let theirs = g.give(them, PEST.name, Zone::Battlefield);
    let own = g.give(me, PEST.name, Zone::Battlefield);
    g.s.board().attach(theirs, walker);
    g.s.board().attach(own, walker);
    g.s.board().set_controller(curse, them);
    oath(&mut g);
    let later = g.give(me, WALKER.name, Zone::Battlefield);
    let _ = g.decide();
    let zone = |g: &Game, slot| g.s.object(slot).zone();
    assert_eq!(zone(&g, theirs), Zone::Graveyard);
    assert_eq!(zone(&g, curse), Zone::Graveyard);
    assert_eq!(zone(&g, own), Zone::Battlefield);
    let rows = |g: &Game, slot| g.s.protection_rows(&g.t, slot).count();
    assert_eq!((rows(&g, walker), rows(&g, later)), (1, 0));
    g.s.check_invariants(&g.t).unwrap();
}
