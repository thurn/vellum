//! "Target spell can't be countered.", as Vexing Shusher says (CR 101.2): the spell still may
//! be targeted by what would counter it, which does the rest of what it says (CR 701.6a). The
//! protection belongs to that spell alone, not to a copy of it or to the card once it has left
//! the stack (CR 400.7).

use vellum_card::effect::build::{
    copy_spell_keeping_targets, counter, gain_life, lose_life, return_to_hand, sequence, target,
    you,
};
use vellum_card::{CANT_BE_COUNTERED, Effect, KeywordEffect, Players};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, AbilityIx, CardDef, Cost, Face, ObjectAbility, TargetSpec, Types,
};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const INSTANT: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::INSTANT);

/// "{0}: Target spell can't be countered."
static SHUSHER: CardDef = vellum_card::definition::card(
    "Test Shusher",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::spell())
            .effect(&Effect::Keyword(&KeywordEffect::CantBeCountered(target())))])],
);
/// "Each opponent loses 1 life."
static DRAIN: CardDef = vellum_card::definition::card(
    "Test Shush Drain",
    &[INSTANT.abilities(&[Ability::spell().effect(&lose_life(Players::EachOpponent, 1))])],
);
/// The same, and it can't be countered to begin with.
static STUBBORN: CardDef = vellum_card::definition::card(
    "Test Shush Stubborn",
    &[INSTANT.abilities(&[
        Ability::rule_change(&CANT_BE_COUNTERED),
        Ability::spell().effect(&lose_life(Players::EachOpponent, 1)),
    ])],
);
/// "Counter target spell. You gain 2 life."
static DENY: CardDef = vellum_card::definition::card(
    "Test Shush Deny",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), gain_life(you(), 2)]))])],
);
static FORK: CardDef = vellum_card::definition::card(
    "Test Shush Fork",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&copy_spell_keeping_targets(target()))])],
);
/// "Return target creature to its owner's hand. You gain 3 life."
static BOUNCE: CardDef = vellum_card::definition::card(
    "Test Shush Bounce",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 3)]))])],
);
static GUY: CardDef = vellum_card::definition::card(
    "Test Shush Guy",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SHUSHER, &DRAIN, &STUBBORN, &DENY, &FORK, &BOUNCE, &GUY,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, SHUSHER.name),
    (2, DRAIN.name),
    (1, STUBBORN.name),
    (3, DENY.name),
    (1, FORK.name),
    (2, BOUNCE.name),
    (2, GUY.name),
];

/// A game in my main phase with a Shusher of mine on the battlefield.
fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shusher = g.give(g.me, SHUSHER.name, Zone::Battlefield);
    (g, shusher)
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    }
}

/// Passes priority once, for whoever has it.
fn pass(g: &mut Game) {
    assert_eq!(g.current().kind, DecisionKind::Priority);
    g.choose(crate::facade::Choice(0));
}

/// Passes until the entry on top of the stack has resolved.
fn resolve_top(g: &mut Game) {
    let height = g.s.stack().len();
    while g.s.stack().len() >= height {
        pass(g);
    }
}

/// Casts the card in `slot`, choosing `at` if it asks for a target.
fn cast_at(g: &mut Game, slot: Slot, at: Slot) {
    g.pick(cast(slot));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(at);
    }
}

/// Activates the Shusher at `spell`, without resolving it.
fn shush(g: &mut Game, shusher: Slot, spell: Slot) {
    g.pick(activate(shusher));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(spell);
    }
}

#[test]
fn a_counterspell_cast_later_targets_it_and_does_only_the_rest() {
    let (mut g, shusher) = game();
    let (me, them) = (g.me, g.them);
    let drain = g.give(me, DRAIN.name, Zone::Hand);
    let deny = g.give(me, DENY.name, Zone::Hand);
    let [mine, theirs] = [life(&g, me), life(&g, them)];
    g.pick(cast(drain));
    shush(&mut g, shusher, drain);
    resolve_top(&mut g);
    cast_at(&mut g, deny, drain);
    resolve_top(&mut g);
    assert_eq!(g.s.stack().len(), 1, "the drain stays");
    assert_eq!(life(&g, me), mine + 2);
    resolve_top(&mut g);
    assert_eq!(life(&g, them), theirs - 1);
}

#[test]
fn a_counterspell_already_above_it_does_nothing_to_it() {
    let (mut g, shusher) = game();
    let (me, them) = (g.me, g.them);
    let drain = g.give(me, DRAIN.name, Zone::Hand);
    let deny = g.give(me, DENY.name, Zone::Hand);
    let [mine, theirs] = [life(&g, me), life(&g, them)];
    g.pick(cast(drain));
    cast_at(&mut g, deny, drain);
    shush(&mut g, shusher, drain);
    resolve_top(&mut g);
    resolve_top(&mut g);
    assert_eq!(g.s.stack().len(), 1, "the drain stays");
    assert_eq!(life(&g, me), mine + 2);
    resolve_top(&mut g);
    assert_eq!(life(&g, them), theirs - 1);
}

#[test]
fn an_opponents_spell_and_a_spell_that_already_cant_be_countered_may_be_chosen() {
    for name in [DRAIN.name, STUBBORN.name] {
        let (mut g, shusher) = game();
        let (me, them) = (g.me, g.them);
        let drain = g.give(them, name, Zone::Hand);
        let deny = g.give(me, DENY.name, Zone::Hand);
        let mine = life(&g, me);
        g.main(them);
        g.pick(cast(drain));
        pass(&mut g);
        shush(&mut g, shusher, drain);
        resolve_top(&mut g);
        pass(&mut g);
        cast_at(&mut g, deny, drain);
        resolve_top(&mut g);
        assert_eq!(g.s.stack().len(), 1, "{name}");
        resolve_top(&mut g);
        assert_eq!(life(&g, me), mine + 2 - 1, "{name}");
    }
}

#[test]
fn a_copy_of_the_spell_is_not_protected() {
    let (mut g, shusher) = game();
    let (me, them) = (g.me, g.them);
    let drain = g.give(me, DRAIN.name, Zone::Hand);
    let fork = g.give(me, FORK.name, Zone::Hand);
    let deny = g.give(me, DENY.name, Zone::Hand);
    let theirs = life(&g, them);
    g.pick(cast(drain));
    shush(&mut g, shusher, drain);
    resolve_top(&mut g);
    cast_at(&mut g, fork, drain);
    // The copy takes the place of the spell that made it.
    while g.s.object(fork).zone() == Zone::Stack {
        pass(&mut g);
    }
    let copy = g.s.stack()[1].spell().expect("the copy").slot;
    cast_at(&mut g, deny, copy);
    resolve_top(&mut g);
    assert_eq!(g.s.stack().len(), 1, "the copy was countered");
    resolve_top(&mut g);
    assert_eq!(life(&g, them), theirs - 1);
}

#[test]
fn the_permanent_and_a_later_cast_of_the_card_are_not_protected() {
    let (mut g, shusher) = game();
    let me = g.me;
    let guy = g.give(me, GUY.name, Zone::Hand);
    let bounce = g.give(me, BOUNCE.name, Zone::Hand);
    let deny = g.give(me, DENY.name, Zone::Hand);
    g.pick(cast(guy));
    shush(&mut g, shusher, guy);
    resolve_top(&mut g);
    resolve_top(&mut g);
    assert_eq!(g.s.object(guy).zone(), Zone::Battlefield);
    cast_at(&mut g, bounce, guy);
    resolve_top(&mut g);
    g.pick(cast(guy));
    cast_at(&mut g, deny, guy);
    resolve_top(&mut g);
    assert_eq!(g.s.object(guy).zone(), Zone::Graveyard);
}

/// CR 608.2b: a protected spell whose only target has gone still doesn't resolve.
#[test]
fn a_protected_spell_with_no_legal_target_does_not_resolve() {
    let (mut g, shusher) = game();
    let me = g.me;
    let guy = g.give(me, GUY.name, Zone::Battlefield);
    let first = g.give(me, BOUNCE.name, Zone::Hand);
    let mine = life(&g, me);
    g.pick(cast(first));
    shush(&mut g, shusher, first);
    resolve_top(&mut g);
    let second = g.give(me, BOUNCE.name, Zone::Hand);
    cast_at(&mut g, second, guy);
    resolve_top(&mut g);
    assert_eq!(life(&g, me), mine + 3);
    resolve_top(&mut g);
    assert_eq!(life(&g, me), mine + 3, "the first bounce did nothing");
}

#[test]
fn a_spell_that_has_left_the_stack_is_left_alone() {
    let (mut g, shusher) = game();
    let me = g.me;
    let drain = g.give(me, DRAIN.name, Zone::Hand);
    let deny = g.give(me, DENY.name, Zone::Hand);
    g.pick(cast(drain));
    shush(&mut g, shusher, drain);
    cast_at(&mut g, deny, drain);
    resolve_top(&mut g);
    assert_eq!(g.s.object(drain).zone(), Zone::Graveyard);
    resolve_top(&mut g);
    assert!(g.s.stack().is_empty() && !g.is_paused());
}

/// An ability on the stack is not a spell.
#[test]
fn an_ability_is_no_target() {
    let (mut g, shusher) = game();
    let me = g.me;
    let second = g.give(me, SHUSHER.name, Zone::Battlefield);
    let drain = g.give(me, DRAIN.name, Zone::Hand);
    let deny = g.give(me, DENY.name, Zone::Hand);
    g.pick(cast(drain));
    shush(&mut g, shusher, drain);
    cast_at(&mut g, deny, drain);
    resolve_top(&mut g);
    assert_eq!(g.s.stack().len(), 1, "only the ability is left");
    let d = g.current();
    assert!(
        super::cast::index_of(&d, activate(second)).is_none(),
        "{d:?}"
    );
}
