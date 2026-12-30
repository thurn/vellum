//! An ability that makes its creature an Aura, "You may pay {U} to end this effect.", and the special
//! action that ends it ([CR 116.2c]).
//!
//! [CR 116.2c]: https://yawgatog.com/resources/magic-rules/#R1162c

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, ISLAND, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{AttackTarget, Continuous, Duration as Lasts, LayerChange, TurnStep};
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

/// A blue 2/2: "{U}, {T}: This creature loses this ability and becomes an Aura enchantment with
/// enchant creature. Attach it to target creature. You may pay {U} to end this effect." and
/// "Enchanted creature gets +1/+1."
pub(crate) static LEECH: CardDef = card(
    "Test Leech",
    &[Face::EMPTY
        .cost(mana("{U}"))
        .colors(Colors::BLUE)
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Cat]))
        .power_toughness(2, 2)
        .abilities(&[
            Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                    attach(this(), target()),
                    Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                        "{U}",
                    )))),
                ])),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
        ])
        .grants(&[Ability::spell().target(&TargetSpec::creature())])],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);
/// A 2/2 with protection from blue, which the Leech's ability can't target.
static KNIGHT: CardDef = card(
    "Test Knight",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE,
            ))],
        })])],
);
/// "Split second. You gain 1 life."
static SPLIT: CardDef = card(
    "Test Split",
    &[Face::EMPTY
        .cost(ManaCost::generic(0))
        .types(Types::INSTANT)
        .abilities(&[
            Ability::split_second(),
            Ability::spell().effect(&gain_life(you(), 1)),
        ])],
);
/// "Destroy target creature."
static KILL: CardDef = card(
    "Test Kill",
    &[Face::EMPTY
        .cost(ManaCost::generic(0))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))])],
);
/// "Create a token that's a copy of target permanent."
static TWIN: CardDef = card(
    "Test Twin",
    &[Face::EMPTY
        .cost(ManaCost::generic(0))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&create_copy(you(), target()))])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &ISLAND, &LEECH, &BEAR, &KNIGHT, &SPLIT, &KILL, &TWIN]);

fn game() -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (20, LAND.name),
            (8, ISLAND.name),
            (3, LEECH.name),
            (3, BEAR.name),
            (1, KNIGHT.name),
            (3, SPLIT.name),
            (2, KILL.name),
            (1, TWIN.name),
        ],
        Profile::EXACT,
    );
    islands(&mut g, 2);
    // Something to do at each priority, so that the engine asks for it.
    g.give(g.me, SPLIT.name, Zone::Hand);
    g
}

/// Gives each player `n` untapped Islands.
fn islands(g: &mut Game, n: usize) {
    for _ in 0..n {
        for player in [g.me, g.them] {
            g.give(player, ISLAND.name, Zone::Battlefield);
        }
    }
}

const BECOME: ObjectAbility = ObjectAbility::own(0);

/// Activates the Leech's ability at `host`, and stops with it on the stack.
fn activate(g: &mut Game, leech: Slot, host: Slot) {
    g.pick(Opt::Activate {
        slot: leech,
        ability: BECOME,
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(host);
    }
}

/// A Leech of `g.me`'s that enchants `host`.
fn enchants(g: &mut Game, host: Slot) -> Slot {
    let leech = g.give(g.me, LEECH.name, Zone::Battlefield);
    activate(g, leech, host);
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(leech).attached_to(), Some(host));
    leech
}

/// The payments to end an effect that `player` is offered if they have priority now.
fn payments(g: &mut Game, player: Seat) -> Vec<Opt> {
    g.s.board().set_priority(player);
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, player));
    (0..d.len())
        .filter_map(|i| d.candidates.option(crate::facade::Choice::at(i)))
        .filter(|o| matches!(o, Opt::EndEffect(_)))
        .collect()
}

fn types(g: &mut Game, slot: Slot) -> Types {
    g.current();
    g.s.derived(slot).types
}

fn pt(g: &mut Game, slot: Slot) -> (i64, i64) {
    use vellum_kernel::Number as _;
    g.current();
    let d = g.s.derived(slot);
    (d.power.to_i64(), d.toughness.to_i64())
}

fn offers_ability(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    let become_aura = Opt::Activate {
        slot,
        ability: BECOME,
    };
    index_of(&d, become_aura).is_some()
}

fn cast(g: &mut Game, name: &str, at: Slot) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.s.board().set_priority(g.me);
    let d = g.current();
    let cast = (0..d.len())
        .filter_map(|i| d.candidates.option(crate::facade::Choice::at(i)))
        .find(|o| matches!(o, Opt::Cast { slot: s, .. } if *s == slot))
        .expect("the spell is offered");
    g.pick(cast);
    if g.current().kind == DecisionKind::Target {
        g.pick_object(at);
    }
}

fn sound(g: &Game) {
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
}

#[test]
fn it_becomes_only_an_aura_and_payment_turns_it_back_without_the_stack() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = g.give(g.me, LEECH.name, Zone::Battlefield);
    // It was an artifact too, which the new types replace.
    let source = g.s.card_really_is(leech);
    let artifact = Continuous::Layer(
        g.s.permanent_at(leech).unwrap(),
        LayerChange::AddTypes(Types::ARTIFACT),
    );
    g.s.start_effect(source, artifact, Lasts::Indefinite)
        .unwrap();
    let before = g.s.object_ref(leech);
    activate(&mut g, leech, bear);
    g.pass_both();
    g.decide();
    assert_eq!(types(&mut g, leech), Types::ENCHANTMENT);
    let subtypes = g.s.derived(leech).subtypes;
    assert!(subtypes.contains(g.t.subtypes(), Subtype::Aura));
    assert!(!subtypes.contains(g.t.subtypes(), Subtype::Cat));
    assert!(g.s.object(leech).is_tapped());
    assert_eq!(g.s.object_ref(leech), before, "it is the same object");
    assert_eq!(pt(&mut g, bear), (3, 3));
    sound(&g);

    // Untapped, it has lost the ability.
    g.s.board().set_tapped(leech, false);
    assert!(!offers_ability(&mut g, leech));

    let me = g.me;
    let pay = payments(&mut g, me);
    assert_eq!(pay.len(), 1);
    g.pick(pay[0]);
    g.decide();
    assert!(g.s.stack().is_empty());
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, me));
    assert_eq!(types(&mut g, leech), Types::CREATURE.union(Types::ARTIFACT));
    assert_eq!(g.s.object(leech).attached_to(), None);
    assert_eq!(pt(&mut g, bear), (2, 2));
    assert_eq!(g.s.object_ref(leech), before);
    assert!(payments(&mut g, me).is_empty());
    islands(&mut g, 1);
    assert!(offers_ability(&mut g, leech), "it has the ability again");
    sound(&g);
}

#[test]
fn the_host_dying_puts_the_aura_into_the_graveyard() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = enchants(&mut g, bear);
    cast(&mut g, KILL.name, bear);
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(leech).zone(), Zone::Graveyard);
    let me = g.me;
    assert!(payments(&mut g, me).is_empty());
    sound(&g);
}

#[test]
fn an_illegal_target_leaves_it_a_creature() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = g.give(g.me, LEECH.name, Zone::Battlefield);
    activate(&mut g, leech, bear);
    g.s.move_object(&mut Sink::off(), bear, Zone::Graveyard, Place::Top)
        .unwrap();
    g.pass_both();
    g.decide();
    assert_eq!(types(&mut g, leech), Types::CREATURE);
    let me = g.me;
    assert!(payments(&mut g, me).is_empty());
    sound(&g);
}

#[test]
fn it_leaving_in_response_does_nothing() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = g.give(g.me, LEECH.name, Zone::Battlefield);
    activate(&mut g, leech, bear);
    g.s.move_object(&mut Sink::off(), leech, Zone::Graveyard, Place::Top)
        .unwrap();
    g.pass_both();
    g.decide();
    assert_eq!(pt(&mut g, bear), (2, 2));
    assert!(g.s.effects().is_empty());
    let me = g.me;
    assert!(payments(&mut g, me).is_empty());
}

#[test]
fn targeting_itself_puts_it_into_the_graveyard() {
    // An Aura can't enchant itself (CR 303.4d), and this one is no creature either.
    let mut g = game();
    let leech = g.give(g.me, LEECH.name, Zone::Battlefield);
    activate(&mut g, leech, leech);
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(leech).zone(), Zone::Graveyard);
    sound(&g);
}

#[test]
fn whoever_controlled_the_ability_pays_whoever_controls_the_aura() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = enchants(&mut g, bear);
    let source = g.s.card_really_is(leech);
    let (me, them) = (g.me, g.them);
    let taken = Continuous::Layer(g.s.permanent_at(leech).unwrap(), LayerChange::Control(them));
    g.s.start_effect(source, taken, Lasts::Indefinite).unwrap();
    g.decide();
    assert_eq!(g.s.controller(leech), them);
    assert!(payments(&mut g, them).is_empty());
    let pay = payments(&mut g, me);
    assert_eq!(pay.len(), 1);
    g.pick(pay[0]);
    g.decide();
    assert_eq!(types(&mut g, leech), Types::CREATURE);
    assert_eq!(g.s.controller(leech), them, "the other effect goes on");
    sound(&g);
}

#[test]
fn a_copy_of_the_aura_is_a_creature_with_the_ability() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = enchants(&mut g, bear);
    cast(&mut g, TWIN.name, leech);
    g.pass_both();
    g.decide();
    let copy = (g.s.battlefield().iter().copied())
        .find(|&slot| slot != leech && g.s.name(&g.t, slot) == LEECH.name)
        .expect("the token");
    assert_eq!(types(&mut g, copy), Types::CREATURE);
    assert_eq!(types(&mut g, leech), Types::ENCHANTMENT);
    let me = g.me;
    assert_eq!(
        payments(&mut g, me).len(),
        1,
        "the copy has no effect to end"
    );
    sound(&g);
}

#[test]
fn two_on_one_host_end_one_at_a_time() {
    let mut g = game();
    islands(&mut g, 2);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let first = enchants(&mut g, bear);
    let second = enchants(&mut g, bear);
    assert_eq!(pt(&mut g, bear), (4, 4));
    let me = g.me;
    let pay = payments(&mut g, me);
    assert_eq!(pay.len(), 2);
    g.pick(pay[1]);
    g.decide();
    assert_eq!(types(&mut g, first), Types::ENCHANTMENT);
    assert_eq!(types(&mut g, second), Types::CREATURE);
    assert_eq!(pt(&mut g, bear), (3, 3));
    assert_eq!(payments(&mut g, me).len(), 1);
    sound(&g);
}

#[test]
fn a_host_that_gains_protection_loses_the_aura() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let knight = g.give(g.them, KNIGHT.name, Zone::Battlefield);
    let leech = enchants(&mut g, bear);
    // The Knight can't be enchanted by it, so the Aura moved onto it goes to the graveyard.
    let (aura, host) = (
        g.s.permanent_at(leech).unwrap(),
        g.s.permanent_at(knight).unwrap(),
    );
    g.s.attach(aura, host);
    g.decide();
    assert_eq!(g.s.object(leech).zone(), Zone::Graveyard);
    sound(&g);
}

#[test]
fn split_second_does_not_stop_the_payment() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = enchants(&mut g, bear);
    cast(&mut g, SPLIT.name, bear);
    let me = g.me;
    let pay = payments(&mut g, me);
    assert_eq!(pay.len(), 1);
    g.pick(pay[0]);
    assert_eq!(types(&mut g, leech), Types::CREATURE);
    assert_eq!(g.s.stack().len(), 1, "the spell still waits to resolve");
    sound(&g);
}

#[test]
fn a_player_who_cannot_pay_is_offered_nothing() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    enchants(&mut g, bear);
    let me = g.me;
    for slot in g.s.battlefield().to_vec() {
        g.s.board().set_tapped(slot, true);
    }
    assert!(payments(&mut g, me).is_empty());
}

#[test]
fn a_leech_ended_while_its_host_fights_leaves_combat_as_it_was() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let leech = enchants(&mut g, bear);
    g.at(g.me, TurnStep::DeclareAttackers);
    let them = g.them;
    g.s.declare_attacker(g.s.permanent_at(bear).unwrap(), them);
    assert_eq!(pt(&mut g, bear), (3, 3));
    let me = g.me;
    let pay = payments(&mut g, me);
    g.pick(pay[0]);
    g.decide();
    assert_eq!(pt(&mut g, bear), (2, 2));
    assert_eq!(
        g.s.object(bear).attack_target(),
        Some(AttackTarget::Player(them))
    );
    assert_eq!(g.s.object(leech).attack_target(), None);
    assert_eq!(types(&mut g, leech), Types::CREATURE);
}

#[test]
fn an_attacker_that_becomes_an_aura_leaves_combat() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = g.give(g.me, LEECH.name, Zone::Battlefield);
    g.at(g.me, TurnStep::DeclareAttackers);
    let them = g.them;
    g.s.declare_attacker(g.s.permanent_at(leech).unwrap(), them);
    activate(&mut g, leech, bear);
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(leech).attached_to(), Some(bear));
    assert_eq!(g.s.object(leech).attack_target(), None);
    sound(&g);
}
