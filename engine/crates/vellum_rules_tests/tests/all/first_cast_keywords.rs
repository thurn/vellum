//! A keyword that a permanent gives only the first matching spell its controller casts each turn
//! (`Governed::GrantFirstCastKeyword`): convoke, which is read while the spell is paid for (see
//! CR 702.51a), and casualty, which is read then and again as the spell becomes cast (see
//! CR 702.153a).

use vellum_card::SpecIx;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);
const ARTIFACTS: Filter = Filter::Types(Types::ARTIFACT);

const GIVES_CONVOKE: &[Ability] = &[Ability::rule_change(&RuleChange::first_spell_pays_with(
    ARTIFACTS,
    Keywords::CONVOKE,
))];
const GIVES_CASUALTY: &[Ability] = &[Ability::rule_change(&RuleChange::first_spell_has_casualty(
    ARTIFACTS, 2,
))];

/// "The first artifact spell you cast each turn has convoke."
static CONVOKER: CardDef = card(
    "Test First Convoker",
    &[FREE.types(Types::ENCHANTMENT).abilities(GIVES_CONVOKE)],
);
/// "The first artifact spell you cast each turn has casualty 2."
static GIVER: CardDef = card(
    "Test First Casualty Giver",
    &[FREE.types(Types::ENCHANTMENT).abilities(GIVES_CASUALTY)],
);
/// A 4/4 that says the same.
static LEADER: CardDef = card(
    "Test First Casualty Leader",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(GIVES_CASUALTY)],
);
static BODY: CardDef = card(
    "Test First Body",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);
static TRINKET: CardDef = card("Test First Trinket", &[FREE.types(Types::ARTIFACT)]);
/// An artifact for {1}, which nothing but convoke pays for here.
static PRICED: CardDef = card(
    "Test First Priced",
    &[Face::EMPTY
        .cost(ManaCost::generic(1))
        .types(Types::ARTIFACT)],
);
/// "Copy target spell."
static COPY: CardDef = card(
    "Test First Copy",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
        .effect(&Effect::CopySpell {
            spells: Objects::Target(SpecIx::new(0)),
            count: Amount::Fixed(1),
            except: None,
            new_targets: false,
            controller: Players::You,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &CONVOKER, &GIVER, &LEADER, &BODY, &TRINKET, &PRICED, &COPY,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, CONVOKER.name),
    (2, GIVER.name),
    (1, LEADER.name),
    (4, BODY.name),
    (4, TRINKET.name),
    (2, PRICED.name),
    (1, COPY.name),
];

const PAID: Castings = Castings::only(0);
const BOTH: Castings = Castings::only(0).with(1);

/// A game in which I control `mine`.
fn game(mine: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for def in mine {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    g
}

/// The options that each way to cast `slot` offered now pays for, in order.
fn ways(g: &mut Game, slot: Slot) -> Vec<Castings> {
    let d = g.current();
    let mut found: Vec<_> = (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Cast {
                slot: of, costs, ..
            }) if of == slot => Some(costs),
            _ => None,
        })
        .collect();
    found.sort_by_key(|costs| costs.bits());
    found
}

/// Casts `slot` for `costs` and takes the first answer to everything until a player has priority.
/// Returns the number of objects on the stack.
fn begin(g: &mut Game, slot: Slot, costs: Castings) -> usize {
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    });
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.s.stack().len()
}

fn resolve_all(g: &mut Game) {
    while !g.s.stack().is_empty() {
        let d = g.current();
        g.choose(index_of(&d, Opt::Pass).unwrap_or(Choice(0)));
    }
}

/// Has `player` cast a free artifact with no option and resolves it.
fn cast_trinket(g: &mut Game, player: Seat) {
    let trinket = g.give(player, TRINKET.name, Zone::Hand);
    assert_eq!(begin(g, trinket, Castings::NONE), 1);
    resolve_all(g);
}

#[test]
fn only_the_first_matching_spell_has_convoke() {
    let mut g = game(&[&CONVOKER, &BODY]);
    let priced = g.give(g.me, PRICED.name, Zone::Hand);
    assert!(g.offers_cast(priced));
    // A creature spell is no artifact spell, and doesn't count.
    let body = g.give(g.me, BODY.name, Zone::Hand);
    begin(&mut g, body, Castings::NONE);
    resolve_all(&mut g);
    assert!(g.offers_cast(priced));
    let me = g.me;
    cast_trinket(&mut g, me);
    assert!(!g.offers_cast(priced));
}

#[test]
fn a_creature_taps_for_the_first_spell_and_none_for_the_second() {
    let mut g = game(&[&CONVOKER, &BODY, &BODY]);
    let first = g.give(g.me, PRICED.name, Zone::Hand);
    assert_eq!(begin(&mut g, first, Castings::NONE), 1);
    let tapped = (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count();
    assert_eq!(tapped, 1);
    resolve_all(&mut g);
    let second = g.give(g.me, PRICED.name, Zone::Hand);
    assert!(!g.offers_cast(second));
}

#[test]
fn a_spell_cast_before_the_permanent_arrived_counts() {
    let mut g = game(&[&BODY]);
    let me = g.me;
    cast_trinket(&mut g, me);
    g.give(me, CONVOKER.name, Zone::Battlefield);
    g.give(me, GIVER.name, Zone::Battlefield);
    let priced = g.give(me, PRICED.name, Zone::Hand);
    let trinket = g.give(me, TRINKET.name, Zone::Hand);
    assert!(!g.offers_cast(priced));
    assert_eq!(ways(&mut g, trinket), [Castings::NONE]);
}

#[test]
fn an_opponents_spells_are_given_nothing_and_do_not_count() {
    let mut g = game(&[&GIVER, &BODY]);
    let (me, them) = (g.me, g.them);
    g.give(them, BODY.name, Zone::Battlefield);
    let theirs = g.give(them, TRINKET.name, Zone::Hand);
    g.main(them);
    assert_eq!(ways(&mut g, theirs), [Castings::NONE]);
    begin(&mut g, theirs, Castings::NONE);
    resolve_all(&mut g);
    // My first of the same turn still has it.
    g.main(me);
    let mine = g.give(me, TRINKET.name, Zone::Hand);
    assert_eq!(ways(&mut g, mine), [Castings::NONE, PAID]);
}

/// A copy of a spell is not cast (see CR 707.10), so my copy of an opponent's artifact spell leaves
/// my own first one its casualty.
#[test]
fn a_copy_on_the_stack_does_not_count() {
    let mut g = game(&[&GIVER, &BODY]);
    let (me, them) = (g.me, g.them);
    g.main(them);
    let theirs = g.give(them, TRINKET.name, Zone::Hand);
    let copy = g.give(me, COPY.name, Zone::Hand);
    g.pick(cast(theirs));
    // They pass, and their spell waits for an answer from me.
    g.choose(Choice(0));
    begin(&mut g, copy, Castings::NONE);
    resolve_all(&mut g);
    let copied = (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == TRINKET.name)
        .count();
    assert_eq!(copied, 2);
    g.main(me);
    let mine = g.give(me, TRINKET.name, Zone::Hand);
    assert_eq!(ways(&mut g, mine), [Castings::NONE, PAID]);
}

/// Each of two permanents gives the same spell an instance, which is paid for by itself (see
/// CR 702.153b), and neither gives the second spell any.
#[test]
fn two_permanents_give_the_first_spell_two_casualties() {
    let mut g = game(&[&GIVER, &GIVER, &BODY, &BODY]);
    let first = g.give(g.me, TRINKET.name, Zone::Hand);
    assert_eq!(ways(&mut g, first), [Castings::NONE, PAID, BOTH]);
    // The spell and a trigger for each payment.
    assert_eq!(begin(&mut g, first, BOTH), 3);
    resolve_all(&mut g);
    let made = (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == TRINKET.name)
        .count();
    assert_eq!(made, 3);
    g.give(g.me, BODY.name, Zone::Battlefield);
    let second = g.give(g.me, TRINKET.name, Zone::Hand);
    assert_eq!(ways(&mut g, second), [Castings::NONE]);
}

/// The spell has casualty only while the permanent that gives it is there as it becomes cast (see
/// CR 601.2i).
#[test]
fn the_giver_sacrificed_for_its_own_casualty_makes_no_copy() {
    let mut g = game(&[&LEADER]);
    let spell = g.give(g.me, TRINKET.name, Zone::Hand);
    assert_eq!(ways(&mut g, spell), [Castings::NONE, PAID]);
    assert_eq!(begin(&mut g, spell, PAID), 1);
    assert!((g.s.battlefield().iter()).all(|&slot| g.s.definition_name(&g.t, slot) != LEADER.name));
}
