//! The greatest mana value (`Tally::GreatestCastManaValue`) and the colors
//! (`Amount::PermanentAndSpellColorsThisTurn`) of the spells a player cast this turn, kept only in
//! a game with a card that asks and only until the turn ends.

use vellum_card::prelude::*;
use vellum_kernel::table::Capability;

use super::LAND;
use super::cast::{Game, cast};
use super::hexproof_stun::advance;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Profile};

static INSTANTS: Filter = Filter::Types(Types::INSTANT);
const GREATEST: Tally = Tally::GreatestCastManaValue(&INSTANTS);

/// "You gain life equal to the greatest mana value among instant spells you've cast this turn."
static GREATEST_GAIN: CardDef = card(
    "Test Greatest Gain",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Tally(Players::You, GREATEST, Span::ThisTurn),
        })])],
);
/// "You gain 1 life for each color among permanents you control and spells you've cast this turn."
static COLOR_GAIN: CardDef = card(
    "Test Color Gain",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::PermanentAndSpellColorsThisTurn,
        })])],
);
static TWO: CardDef = card(
    "Test Two",
    &[Face::EMPTY.cost(mana("{1}{R}")).types(Types::INSTANT)],
);
static FIVE: CardDef = card(
    "Test Five",
    &[Face::EMPTY.cost(mana("{4}{W}")).types(Types::INSTANT)],
);
static NINE: CardDef = card(
    "Test Nine",
    &[Face::EMPTY
        .cost(mana("{7}{R}{W}"))
        .colors(Colors::RED.union(Colors::WHITE))
        .types(Types::ENCHANTMENT)],
);

static READS: CardTable = CardTable::new(&[&LAND, &GREATEST_GAIN, &COLOR_GAIN, &TWO, &FIVE, &NINE]);
static IGNORES: CardTable = CardTable::new(&[&LAND, &TWO, &FIVE, &NINE]);

#[test]
fn the_greatest_value_of_matching_spells_lasts_until_the_turn_ends() {
    let deck = [
        (20, LAND.name),
        (2, GREATEST_GAIN.name),
        (2, TWO.name),
        (2, FIVE.name),
        (2, NINE.name),
    ];
    let mut g = Game::with(&READS, &deck, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let greatest = |g: &Game, player| g.s.tallied(&g.t, GREATEST, Span::ThisTurn, player);
    for (spell, total) in [(TWO.name, 2), (FIVE.name, 5), (TWO.name, 5), (NINE.name, 5)] {
        let spell = g.give(me, spell, Zone::Hand);
        g.s.note_greatest_cast(&g.t, me, spell)
            .expect("the value fits");
        assert_eq!(greatest(&g, me), total);
    }
    assert_eq!(greatest(&g, them), 0);
    // The gain is an instant of mana value 0, so its own casting changes nothing.
    let life = i64::from(g.s.player(me).life());
    let gain = g.give(me, GREATEST_GAIN.name, Zone::Hand);
    g.pick(cast(gain));
    g.pass_both();
    assert_eq!(i64::from(g.s.player(me).life()), life + 5);
    advance(&mut g, them, TurnStep::Upkeep);
    assert_eq!(greatest(&g, me), 0);
}

#[test]
fn a_color_of_a_permanent_and_a_spell_counts_once() {
    let deck = [(20, LAND.name), (4, COLOR_GAIN.name), (4, NINE.name)];
    let mut g = Game::with(&READS, &deck, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let gained = |g: &mut Game| {
        let life = i64::from(g.s.player(me).life());
        let gain = g.give(me, COLOR_GAIN.name, Zone::Hand);
        g.pick(cast(gain));
        g.pass_both();
        i64::from(g.s.player(me).life()) - life
    };
    // The opponent's permanent is red and white, and so are the spells they cast.
    g.give(them, NINE.name, Zone::Battlefield);
    g.s.note_colors_cast(&g.t, them, Colors::BLACK);
    assert_eq!(gained(&mut g), 0);
    g.s.note_colors_cast(&g.t, me, Colors::RED.union(Colors::BLUE));
    assert_eq!(gained(&mut g), 2);
    g.give(me, NINE.name, Zone::Battlefield);
    assert_eq!(gained(&mut g), 3, "red is one color");
    advance(&mut g, them, TurnStep::Upkeep);
    assert_eq!(g.s.colors_cast(me), Colors::NONE);
}

#[test]
fn a_game_that_never_asks_keeps_neither() {
    let deck = [(20, LAND.name), (4, FIVE.name)];
    let mut g = Game::with(&IGNORES, &deck, Profile::EXACT);
    let me = g.me;
    assert!(!g.t.can(Capability::SpellColorsCast));
    let five = g.give(me, FIVE.name, Zone::Hand);
    let before = g.s.clone();
    g.s.note_greatest_cast(&g.t, me, five)
        .expect("nothing to keep");
    assert_eq!(g.s, before);
    assert_eq!(g.s.tallied(&g.t, GREATEST, Span::ThisTurn, me), 0);
}
