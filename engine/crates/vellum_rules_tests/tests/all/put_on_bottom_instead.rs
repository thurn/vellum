//! "If a card would be put into enchanted player's graveyard from anywhere, instead that card is
//! revealed and put on the bottom of that player's library" ([`Replacement::put_on_bottom`]).

use vellum_card::prelude::{
    Ability, CardDef, Duration, Effect, Face, Filter, ManaCost, Modification, Players, Replacement,
    Subtype, Subtypes, TargetSpec, Types, Zone, card, create_tokens, creature, destroy,
    discard_cards, each_player, hand_of, mill, modify, nontoken, permanents, you,
};

use vellum_card::LibraryPosition;
use vellum_card::effect::build::{
    counter_to_library_bottom, put_into_library, sequence, target, this,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Event;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Scratch};

static WHEEL: CardDef = card(
    "Test Wheel",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::player()),
            Ability::replacing(&Replacement::put_on_bottom(
                &Filter::All(&[Filter::Owned(&Players::Enchanted), nontoken()]),
                Zone::Graveyard,
            )),
        ])],
);
/// "If a card or token would be put into a graveyard from anywhere, exile it instead."
static REST: CardDef = card(
    "Test Rest",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            Zone::Graveyard,
            Zone::Exile,
        ))])],
);
static OX: CardDef = card(
    "Test Ox",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 2)],
);
static TOKEN: CardDef = card(
    "Test Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);
/// Free sorcery: "Create a token."
static MAKE: CardDef = card(
    "Test Make",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&create_tokens(you(), &TOKEN, 1))])],
)
.creating(&[&TOKEN]);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);

/// Free sorcery: "Each player discards their hand."
static DISCARD: CardDef = card(
    "Test Discard",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&discard_cards(hand_of(&each_player())))])],
);
/// Free sorcery: "Mill three cards."
static MILL: CardDef = card(
    "Test Mill",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&mill(you(), 3))])],
);
/// Free sorcery: "Destroy all creatures."
static WRATH: CardDef = card(
    "Test Wrath",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&destroy(permanents(creature())))])],
);
/// Free sorcery: "All creatures get -2/-2 until end of turn."
static SHRINK: CardDef = card(
    "Test Shrink",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&modify(
            permanents(creature()),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])],
);
/// Free sorcery: "Destroy all enchantments."
static SWEEP: CardDef = card(
    "Test Sweep",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))
        ])],
);
/// Free sorcery: "(nothing)"
static NOTHING: CardDef = card(
    "Test Nothing",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::NOTHING)])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SHRINK, &MAKE, &OX, &WHEEL, &REST, &BEAR, &DISCARD, &MILL, &WRATH, &SWEEP, &NOTHING,
]);
const DECK: &Decklist = &[
    (16, LAND.name),
    (4, SHRINK.name),
    (4, OX.name),
    (4, MAKE.name),
    (4, WHEEL.name),
    (4, REST.name),
    (4, BEAR.name),
    (4, DISCARD.name),
    (4, MILL.name),
    (4, WRATH.name),
    (4, SWEEP.name),
    (4, NOTHING.name),
];

/// A game in which `enchanted` picks whom the active player's Aura is attached to.
fn wheeling(enchanted: fn(&Game) -> Seat) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.x = Scratch::recording();
    let player = enchanted(&g);
    let wheel = g.give(g.me, WHEEL.name, Zone::Hand);
    g.pick(cast(wheel));
    g.pick(Opt::Player(player));
    g.pass_both();
    assert_eq!(g.s.object(wheel).enchanted_player(), Some(player));
    (g, wheel)
}

fn mine(g: &Game) -> Seat {
    g.me
}

fn theirs(g: &Game) -> Seat {
    g.them
}

/// The active player casts `spell`, which resolves or stops at a question.
fn resolve(g: &mut Game, spell: &CardDef) -> Slot {
    let slot = g.give(g.me, spell.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    slot
}

/// The `count` lowest cards of `player`'s library, the lowest first.
fn bottom(g: &Game, player: Seat, count: usize) -> Vec<Slot> {
    g.s.library(player)[..count].to_vec()
}

fn revealed(g: &mut Game) -> Vec<Slot> {
    (g.x.events.drain())
        .filter_map(|event| match event {
            Event::Reveal { slot, .. } => Some(slot),
            _ => None,
        })
        .collect()
}

#[test]
fn a_discarded_card_is_revealed_and_everyone_knows_it_is_on_the_bottom() {
    let (mut g, _) = wheeling(theirs);
    let (me, them) = (g.me, g.them);
    let my_card = g.give(me, BEAR.name, Zone::Hand);
    let their_card = g.give(them, BEAR.name, Zone::Hand);
    let spell = resolve(&mut g, &DISCARD);
    assert_eq!(bottom(&g, them, 1), [their_card]);
    assert!(g.s.knows(me, their_card) && g.s.knows(them, their_card));
    assert_eq!(revealed(&mut g), [their_card]);
    // The other player's cards are put into their graveyard as ever, the spell among them.
    assert_eq!(g.s.graveyard(me), [my_card, spell]);
    assert!(g.s.graveyard(them).is_empty());
}

#[test]
fn a_spell_that_resolved_goes_to_the_bottom() {
    let (mut g, _) = wheeling(mine);
    let spell = resolve(&mut g, &NOTHING);
    assert_eq!(bottom(&g, g.me, 1), [spell]);
    assert!(g.s.graveyard(g.me).is_empty());
}

/// Cards that move together go to the bottom together, in an order only their owner knows.
#[test]
fn the_owner_orders_cards_milled_together_and_nobody_else_learns_it() {
    let (mut g, _) = wheeling(mine);
    let (me, them) = (g.me, g.them);
    g.on_top(me, WRATH.name);
    g.on_top(me, REST.name);
    g.on_top(me, BEAR.name);
    resolve(&mut g, &MILL);
    let name = |g: &Game, slot| g.s.definition_name(&g.t, slot);
    for lowest in [REST.name, BEAR.name] {
        let question = g.current();
        assert_eq!(
            (question.prompt.purpose, question.player),
            (Purpose::PileOrder, me)
        );
        for i in 0..question.len() {
            let slot = question.candidates.object(crate::facade::Choice::at(i));
            assert!(
                g.s.knows(me, slot.unwrap()),
                "the owner sees what they arrange"
            );
        }
        let slot = (0..question.len())
            .filter_map(|i| question.candidates.object(crate::facade::Choice::at(i)))
            .find(|&slot| name(&g, slot) == lowest)
            .expect("a card milled");
        g.pick_object(slot);
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    // The spell that milled them went below them, once it had resolved.
    let lowest = bottom(&g, me, 4);
    let names: Vec<_> = lowest.iter().map(|&slot| name(&g, slot)).collect();
    assert_eq!(names, [MILL.name, REST.name, BEAR.name, WRATH.name]);
    for &slot in &lowest[1..] {
        assert!(g.s.knows(me, slot));
        assert!(!g.s.knows(them, slot), "the owner doesn't reveal the order");
    }
    assert_eq!(revealed(&mut g).len(), 3);
}

/// The graveyard a permanent would go to is its owner's, whoever the Aura's controller is.
#[test]
fn a_destroyed_creature_goes_to_the_bottom_of_its_owners_library() {
    let (mut g, _) = wheeling(theirs);
    let (me, them) = (g.me, g.them);
    let my_bear = g.give(me, BEAR.name, Zone::Battlefield);
    let their_bear = g.give(them, BEAR.name, Zone::Battlefield);
    resolve(&mut g, &WRATH);
    assert_eq!(bottom(&g, them, 1), [their_bear]);
    assert_eq!(g.s.object(my_bear).zone(), Zone::Graveyard);
}

/// It is on the battlefield as its own move is decided (see CR 614.12), so it replaces that too.
#[test]
fn the_aura_itself_goes_to_the_bottom_of_its_owners_library() {
    let (mut g, wheel) = wheeling(mine);
    let spell = resolve(&mut g, &SWEEP);
    assert_eq!(g.s.object(wheel).zone(), Zone::Library);
    // The spell finished resolving after the Aura had left.
    assert_eq!(g.s.graveyard(g.me), [spell]);
}

#[test]
fn the_affected_player_chooses_between_it_and_an_exile() {
    for (exile, zone) in [(true, Zone::Exile), (false, Zone::Library)] {
        let (mut g, wheel) = wheeling(theirs);
        let (me, them) = (g.me, g.them);
        let rest = g.give(me, REST.name, Zone::Battlefield);
        let card = g.give(them, BEAR.name, Zone::Hand);
        resolve(&mut g, &DISCARD);
        let question = g.current();
        assert_eq!(
            (question.prompt.purpose, question.player),
            (Purpose::Replace, them)
        );
        g.pick(Opt::Object(if exile { rest } else { wheel }));
        assert_eq!(g.s.object(card).zone(), zone);
    }
}

/// Two creatures that die at once to state-based actions are arranged, though no spell or ability
/// is resolving.
#[test]
fn creatures_that_die_to_state_based_actions_are_arranged() {
    let (mut g, _) = wheeling(theirs);
    let them = g.them;
    let creatures = [BEAR.name, OX.name].map(|name| g.give(them, name, Zone::Battlefield));
    resolve(&mut g, &SHRINK);
    let question = g.decide();
    assert_eq!(
        (question.prompt.purpose, question.player),
        (Purpose::PileOrder, them)
    );
    g.pick_object(creatures[1]);
    g.current();
    let names: Vec<_> = (bottom(&g, them, 2).iter())
        .map(|&slot| g.s.definition_name(&g.t, slot))
        .collect();
    assert_eq!(names, [OX.name, BEAR.name]);
}

/// A token is no card, so it dies as ever.
#[test]
fn a_token_is_not_put_on_the_bottom() {
    let (mut g, _) = wheeling(mine);
    let me = g.me;
    resolve(&mut g, &MAKE);
    let before = g.s.library(me).len();
    let spell = resolve(&mut g, &WRATH);
    g.current();
    assert_eq!(bottom(&g, me, 1), [spell]);
    // The spell came from the library and went back.
    assert_eq!(g.s.library(me).len(), before);
    assert!(
        g.s.in_zone(Zone::Battlefield)
            .filter(|slot| g.s.object(slot).is_token())
            .is_empty()
    );
}

/// The choice between two replacements is the owner's for a creature that dies to state-based
/// actions too (see CR 616.1).
#[test]
fn a_dying_creatures_owner_chooses_between_it_and_an_exile() {
    for (exile, zone) in [(true, Zone::Exile), (false, Zone::Library)] {
        let (mut g, wheel) = wheeling(theirs);
        let (me, them) = (g.me, g.them);
        let rest = g.give(me, REST.name, Zone::Battlefield);
        let bear = g.give(them, BEAR.name, Zone::Battlefield);
        resolve(&mut g, &SHRINK);
        let question = g.decide();
        assert_eq!(
            (question.prompt.purpose, question.player),
            (Purpose::Replace, them)
        );
        g.pick(Opt::Object(if exile { rest } else { wheel }));
        assert_eq!(g.s.object(bear).zone(), zone);
    }
}

/// "Counter target spell. If that spell is countered this way, put it on the bottom of its
/// owner's library instead. Put [this] on the bottom of its owner's library."
static CRUMPLE: CardDef = card(
    "Test Crumple",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&sequence(&[
                counter_to_library_bottom(target()),
                put_into_library(this(), LibraryPosition::Bottom),
            ]))])],
);

static CRUMPLE_CARDS: CardTable = CardTable::new(&[&LAND, &NOTHING, &CRUMPLE]);
const CRUMPLE_DECK: &Decklist = &[(20, LAND.name), (4, NOTHING.name), (4, CRUMPLE.name)];

/// Casts a spell of the active player's and `crumples` Crumples of the other's, each aimed at
/// the first spell, and resolves them all.
fn crumpled(crumples: usize) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CRUMPLE_CARDS, CRUMPLE_DECK, Profile::EXACT);
    let spell = g.give(g.me, NOTHING.name, Zone::Hand);
    let held: Vec<Slot> = (0..crumples)
        .map(|_| g.give(g.them, CRUMPLE.name, Zone::Hand))
        .collect();
    g.main(g.me);
    g.pick(cast(spell));
    // The caster passes with their spell on the stack.
    g.choose(Choice(0));
    for &crumple in &held {
        g.pick(cast(crumple));
        if g.current().kind == DecisionKind::Target {
            g.pick_object(spell);
        }
    }
    while !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
    (g, spell, held)
}

#[test]
fn the_countered_spell_and_the_counter_both_go_to_the_bottom_of_their_owners_libraries() {
    let (g, spell, held) = crumpled(1);
    assert_eq!(bottom(&g, g.me, 1), [spell]);
    assert_eq!(bottom(&g, g.them, 1), [held[0]]);
    assert!(g.s.graveyard(g.me).is_empty() && g.s.graveyard(g.them).is_empty());
}

/// The second Crumple has no target left as it would resolve, so it goes to the graveyard and
/// not to the bottom.
#[test]
fn a_crumple_whose_target_has_gone_does_not_go_to_the_bottom() {
    let (g, spell, held) = crumpled(2);
    assert_eq!(bottom(&g, g.me, 1), [spell]);
    assert_eq!(bottom(&g, g.them, 1), [held[1]]);
    assert_eq!(g.s.graveyard(g.them), [held[0]]);
}
