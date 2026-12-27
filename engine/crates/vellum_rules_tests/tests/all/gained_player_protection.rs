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
