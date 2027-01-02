//! "You've cast another blue spell this turn" ([`Condition::CastAnother`]), with test-only cards:
//! which casts count, and when the object that asks is one of them. "Another blue spell" does not
//! require that object to have been cast itself.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const ANOTHER_BLUE: Condition = Condition::CastAnother(&Filter::Colors(Colors::BLUE));
const fn free(colors: Colors) -> Face {
    Face {
        has_mana_cost: true,
        colors,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
}
const BLUE: Face = free(Colors::BLUE);

/// "When this creature enters, you gain 1 life if you've cast another blue spell this turn."
static THIEF: CardDef = card(
    "Test Thief",
    &[BLUE
        .types(Types::CREATURE)
        .power_toughness(2, 1)
        .abilities(&[when_enters(&if_then(ANOTHER_BLUE, &gain_life(you(), 1)))])],
);
/// "This creature enters with two -1/-1 counters on it unless you've cast another blue spell this
/// turn."
static GIANT: CardDef = card(
    "Test Giant",
    &[BLUE
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(&[Ability::replacing(
            &const { Replacement::enters_with_counters(CounterKind::MinusOne, &Amount::Fixed(2)) },
        )
        .only_if(&Condition::Not(&ANOTHER_BLUE))])],
);
/// "You gain 1 life if you've cast another blue spell this turn."
static REAP: CardDef = card(
    "Test Reap",
    &[BLUE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&if_then(ANOTHER_BLUE, &gain_life(you(), 1)))])],
);
/// "Cast this spell only if you've cast another blue spell this turn."
static BATTALION: CardDef = card(
    "Test Battalion",
    &[BLUE
        .types(Types::CREATURE)
        .power_toughness(4, 3)
        .cast_only_if(&ANOTHER_BLUE)],
);
const NOTHING: &[Ability] = &[Ability::spell().effect(&lose_life(you(), 0))];
static BLUE_SPELL: CardDef = card(
    "Test Blue Spell",
    &[BLUE.types(Types::INSTANT).abilities(NOTHING)],
);
static RED_SPELL: CardDef = card(
    "Test Red Spell",
    &[free(Colors::RED).types(Types::INSTANT).abilities(NOTHING)],
);
static GOLD_SPELL: CardDef = card(
    "Test Gold Spell",
    &[free(Colors::RED.union(Colors::BLUE))
        .types(Types::INSTANT)
        .abilities(NOTHING)],
);
static COUNTER: CardDef = card(
    "Test Counter",
    &[free(Colors::RED)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target()))])],
);
/// "Destroy target creature." It is red, so it is no blue spell.
static KILL: CardDef = card(
    "Test Kill",
    &[free(Colors::RED)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))])],
);
/// "Copy target instant spell."
static ECHO: CardDef = card(
    "Test Echo",
    &[free(Colors::RED)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&copy_spell(target()))])],
);
/// A red card that enters as a copy of a creature.
static CLONE: CardDef = card(
    "Test Clone",
    &[free(Colors::RED)
        .types(Types::CREATURE)
        .power_toughness(0, 9)
        .abilities(&[Ability::replacing(
            &const { Replacement::enter_as_copy(&Filter::Types(Types::CREATURE), None) },
        )])],
);
/// "All cards that aren't on the battlefield, spells, and permanents are blue in addition to
/// their other colors."
static PAINTER: CardDef = card(
    "Test Painter",
    &[free(Colors::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::Any),
            condition: None,
            modifications: &[Modification::AddColors(Colors::BLUE)],
        })])],
);
/// "Creature spells are colorless."
static BLEACH: CardDef = card(
    "Test Bleach",
    &[free(Colors::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::InZone(Zone::Stack),
                Filter::Types(Types::CREATURE),
            ])),
            condition: None,
            modifications: &[Modification::SetColors(Colors::NONE)],
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &THIEF,
    &GIANT,
    &REAP,
    &BATTALION,
    &BLUE_SPELL,
    &RED_SPELL,
    &GOLD_SPELL,
    &COUNTER,
    &KILL,
    &ECHO,
    &CLONE,
    &PAINTER,
    &BLEACH,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (3, THIEF.name),
    (3, GIANT.name),
    (3, REAP.name),
    (2, BATTALION.name),
    (3, BLUE_SPELL.name),
    (2, RED_SPELL.name),
    (2, GOLD_SPELL.name),
    (1, COUNTER.name),
    (1, KILL.name),
    (1, ECHO.name),
    (1, CLONE.name),
    (1, PAINTER.name),
    (1, BLEACH.name),
];

/// I hold a land, so that I am asked for priority in my main phase and the turn does not go on.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Hand);
    g
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

/// Casts `card` from my hand and resolves everything.
fn casts(g: &mut Game, card: &CardDef) -> Slot {
    let slot = g.give(g.me, card.name, Zone::Hand);
    g.main(g.me);
    g.pick(cast(slot));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    slot
}

/// The life I gain as I cast `card`.
fn gains(g: &mut Game, card: &CardDef) -> i64 {
    let before = life(g);
    casts(g, card);
    life(g) - before
}

/// The power of `card` as I cast it and it has entered.
fn power(g: &mut Game, card: &CardDef) -> i64 {
    let slot = casts(g, card);
    i64::from(g.s.power(&g.t, slot))
}

#[test]
fn the_spell_that_asks_is_not_another() {
    let mut g = game();
    assert_eq!(gains(&mut g, &THIEF), 0);
    assert_eq!(gains(&mut g, &THIEF), 1, "the first is another");
    assert_eq!(gains(&mut game(), &REAP), 0);
    let mut g = game();
    assert_eq!(power(&mut g, &GIANT), 2);
    assert_eq!(power(&mut g, &GIANT), 4);
}

#[test]
fn only_a_spell_of_the_color_counts() {
    for (card, counts) in [
        (&BLUE_SPELL, true),
        (&RED_SPELL, false),
        (&GOLD_SPELL, true),
    ] {
        let mut g = game();
        let battalion = g.give(g.me, BATTALION.name, Zone::Hand);
        assert!(!g.offers_cast(battalion));
        casts(&mut g, card);
        assert_eq!(g.offers_cast(battalion), counts, "{}", card.name);
        assert_eq!(gains(&mut g, &REAP), i64::from(counts), "{}", card.name);
        // The spell above is blue, so another giant is needed to tell.
        let mut g = game();
        casts(&mut g, card);
        assert_eq!(power(&mut g, &GIANT), if counts { 4 } else { 2 });
    }
}

#[test]
fn an_opponents_spell_and_last_turns_do_not_count() {
    let mut g = game();
    let theirs = g.give(g.them, BLUE_SPELL.name, Zone::Hand);
    g.s.board().set_priority(g.them);
    g.pick(cast(theirs));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    g.main(g.me);
    assert_eq!(gains(&mut g, &REAP), 0);
    let turn = g.s.turn().number();
    while g.s.turn().number() < turn + 2 {
        g.decide();
        g.choose(Choice(0));
    }
    g.main(g.me);
    assert_eq!(gains(&mut g, &REAP), 0, "that was another turn");
}

#[test]
fn a_countered_spell_counts() {
    let mut g = game();
    let [blue, counter] = [&BLUE_SPELL, &COUNTER].map(|card| g.give(g.me, card.name, Zone::Hand));
    g.pick(cast(blue));
    g.pick(cast(counter));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(gains(&mut g, &REAP), 1);
}

/// It is asked as the spell or the enters ability resolves, not before.
#[test]
fn a_spell_cast_in_response_counts() {
    let mut g = game();
    let [reap, blue] = [&REAP, &BLUE_SPELL].map(|card| g.give(g.me, card.name, Zone::Hand));
    let before = life(&g);
    g.pick(cast(reap));
    g.pick(cast(blue));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(life(&g) - before, 1);

    let mut g = game();
    let [thief, blue] = [&THIEF, &BLUE_SPELL].map(|card| g.give(g.me, card.name, Zone::Hand));
    let before = life(&g);
    g.pick(cast(thief));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.stack().len(), 1, "the enters ability");
    g.pick(cast(blue));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(life(&g) - before, 1);
}

/// The creature left before its ability resolved, and was still cast (see CR 608.2h).
#[test]
fn a_creature_that_has_left_is_still_not_another() {
    for blue_too in [false, true] {
        let mut g = game();
        let [thief, kill] = [&THIEF, &KILL].map(|card| g.give(g.me, card.name, Zone::Hand));
        if blue_too {
            casts(&mut g, &BLUE_SPELL);
        }
        let before = life(&g);
        g.pick(cast(thief));
        g.pass_both();
        g.decide();
        g.pick(cast(kill));
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert_eq!(g.s.object(thief).zone(), Zone::Graveyard);
        assert_eq!(life(&g) - before, i64::from(blue_too));
    }
}

/// "There's no requirement that [it] actually be cast": one put onto the battlefield needs one blue
/// spell, as a copy of a spell does.
#[test]
fn an_object_that_was_not_cast_needs_one_spell() {
    for (blue, expected) in [(false, 2), (true, 4)] {
        let mut g = game();
        if blue {
            casts(&mut g, &BLUE_SPELL);
        }
        let giant = g.give(g.me, GIANT.name, Zone::Graveyard);
        event::move_batch(
            &mut g.s,
            &g.t,
            &mut g.x.events,
            Bitboard::single(giant),
            Zone::Battlefield,
            Reason::Effect,
            Entry {
                controller: Some(g.me),
                ..Entry::default()
            },
        )
        .unwrap();
        g.current();
        assert_eq!(i64::from(g.s.power(&g.t, giant)), expected);
    }
    let mut g = game();
    let [reap, echo] = [&REAP, &ECHO].map(|card| g.give(g.me, card.name, Zone::Hand));
    let before = life(&g);
    g.pick(cast(reap));
    g.pick(cast(echo));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    // For the copy, the spell it copies is another one. For that spell there is none.
    assert_eq!(life(&g) - before, 1);
}

/// A red card was cast, whatever it entered as, so the one blue spell is another.
#[test]
fn a_copy_is_judged_by_the_card_that_was_cast() {
    for (blue, gained) in [(false, 0), (true, 1)] {
        let mut g = game();
        g.give(g.me, THIEF.name, Zone::Battlefield);
        if blue {
            casts(&mut g, &BLUE_SPELL);
        }
        let clone = g.give(g.me, CLONE.name, Zone::Hand);
        let before = life(&g);
        g.pick(cast(clone));
        while !(g.s.stack().is_empty() && g.s.object(clone).on_battlefield()) {
            let d = g.decide();
            if d.kind == DecisionKind::Priority {
                g.pick(Opt::Pass);
            } else {
                // It enters as a copy of the one creature there is.
                g.choose(Choice::at(d.len() - 1));
            }
        }
        assert_eq!(g.s.permanent_name(&g.t, clone), THIEF.name);
        assert_eq!(life(&g) - before, gained);
    }
}

/// A color added to a red Clone on the stack makes it count among the blue spells you cast, so
/// copying Giant or Thief does not see it as another blue spell, even after it leaves.
#[test]
fn a_color_added_as_cast_counts_the_clone_as_its_own_cast() {
    for (other_blue, expected_power) in [(false, 2), (true, 4)] {
        let mut g = game();
        g.give(g.me, PAINTER.name, Zone::Battlefield);
        g.give(g.me, GIANT.name, Zone::Battlefield);
        if other_blue {
            casts(&mut g, &BLUE_SPELL);
        }
        let clone = g.give(g.me, CLONE.name, Zone::Hand);
        g.pick(cast(clone));
        while !(g.s.stack().is_empty() && g.s.object(clone).on_battlefield()) {
            let d = g.decide();
            if d.kind == DecisionKind::Priority {
                g.pick(Opt::Pass);
            } else {
                g.choose(Choice::at(d.len() - 1));
            }
        }
        assert_eq!(g.s.permanent_name(&g.t, clone), GIANT.name);
        assert_eq!(i64::from(g.s.power(&g.t, clone)), expected_power);
    }

    // The same for an enters trigger whose source leaves before the trigger resolves.
    for (other_blue, gained) in [(false, 0), (true, 1)] {
        let mut g = game();
        g.give(g.me, PAINTER.name, Zone::Battlefield);
        g.give(g.me, THIEF.name, Zone::Battlefield);
        let kill = g.give(g.them, KILL.name, Zone::Hand);
        if other_blue {
            casts(&mut g, &BLUE_SPELL);
        }
        let clone = g.give(g.me, CLONE.name, Zone::Hand);
        let before = life(&g);
        g.pick(cast(clone));
        while !g.s.object(clone).on_battlefield() {
            let d = g.decide();
            if d.kind == DecisionKind::Priority {
                g.pick(Opt::Pass);
            } else {
                g.choose(Choice::at(d.len() - 1));
            }
        }
        // The opponent gets priority while the enters trigger is on the stack and destroys Clone.
        g.pick(cast(kill));
        g.pick_object(clone);
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert_eq!(g.s.object(clone).zone(), Zone::Graveyard);
        assert_eq!(life(&g) - before, gained);
    }
}

/// A color removed from a blue spell on the stack keeps it from counting among the blue spells you
/// cast, so an earlier blue spell counts as another.
#[test]
fn a_color_removed_as_cast_keeps_the_spell_from_counting_as_its_own() {
    for (other_blue, expected_power) in [(false, 2), (true, 4)] {
        let mut g = game();
        g.give(g.me, BLEACH.name, Zone::Battlefield);
        if other_blue {
            casts(&mut g, &BLUE_SPELL);
        }
        assert_eq!(power(&mut g, &GIANT), expected_power);
    }
    for (other_blue, gained) in [(false, 0), (true, 1)] {
        let mut g = game();
        g.give(g.me, BLEACH.name, Zone::Battlefield);
        if other_blue {
            casts(&mut g, &BLUE_SPELL);
        }
        assert_eq!(gains(&mut g, &THIEF), gained);
    }
}
