//! "When the last [kind] counter is removed from this", in any zone: shown with a
//! vanishing-shaped permanent, a suspend-shaped card in exile and a planeswalker whose loyalty
//! cost removes its last loyalty counter.

use vellum_card::effect::build::{add_counters, delay_with, gain_life, target, this, you};
use vellum_card::phrases::creature_you_control;
use vellum_card::{
    Amount, ChoiceEffect, Cost, CostPart, CounterChoice, DamageInstruction, Effect, Filter,
    ObjectAbility, Objects, Players, Recipients, Replacement, Subject, TargetSpec, TurnStep,
};

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::card::{Ability, CardDef, Face, Trigger, Types};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};
use vellum_card::ZoneSet;

/// "When the last time counter is removed from this permanent, you gain 1 life."
static FADER: CardDef = vellum_card::definition::card(
    "Test Fader",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::triggered(
            &const { Trigger::last_counter_removed(CounterKind::Time) },
        )
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "When the last time counter is removed from this card, if it's in exile, you gain 1 life":
/// suspend's last trigger, working only in exile.
static SUSPENDED: CardDef = vellum_card::definition::card(
    "Test Suspended",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::triggered(
            &const { Trigger::last_counter_removed(CounterKind::Time) },
        )
        .in_zones(ZoneSet::of(Zone::Exile))
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "−1: You gain 1 life." and "When the last loyalty counter is removed from this
/// planeswalker, you gain 2 life."
static WALKER: CardDef = vellum_card::definition::card(
    "Test Walker",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::PLANESWALKER)
        .loyalty(1)
        .abilities(&[
            Ability::loyalty(-1).effect(&gain_life(you(), 1)),
            Ability::triggered(&const { Trigger::last_counter_removed(CounterKind::Loyalty) })
                .effect(&gain_life(you(), 2)),
        ])],
);

/// "Whenever one or more loyalty counters are removed from this planeswalker, you gain 10 plus that
/// much life", so that two triggers gain more than one does.
static STEADY: CardDef = vellum_card::definition::card(
    "Test Steady",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::PLANESWALKER)
        .loyalty(7)
        .abilities(&[Ability::triggered(
            &const { Trigger::counters_removed(CounterKind::Loyalty, Subject::This) },
        )
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Plus(10, &Amount::Carried),
        })])],
);
const YOUR_CREATURES: Objects = Objects::All {
    zone: vellum_card::Zone::Battlefield,
    filter: creature_you_control(),
};
/// "Creatures you control each deal damage equal to their power to target planeswalker."
static VOLLEY: CardDef = vellum_card::definition::card(
    "Test Volley",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::permanent(Filter::Types(Types::PLANESWALKER)))
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: YOUR_CREATURES,
                to: &Recipients::Permanents(target()),
                amount: Amount::Power(YOUR_CREATURES),
            }))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Hydra-shaped creature: prevents damage removing that many +1/+1 counters, and whenever a +1/+1
/// counter is removed from it, puts two +1/+1 counters on it at the beginning of the next end
/// step, plus an activated ability whose cost removes 2 +1/+1 counters from it.
static HYDRA: CardDef = vellum_card::definition::card(
    "Test Hydra",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(0),
        abilities: &[
            Ability::replacing(&Replacement::prevents_damage_removing_up_to_that_many(
                CounterKind::PlusOne,
            )),
            Ability::triggered(&Trigger::each_counter_removed(
                CounterKind::PlusOne,
                Subject::This,
            ))
            .effect(&delay_with(2, this())),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&add_counters(Objects::Carried, CounterKind::PlusOne, 2)),
            Ability::activated(Cost::of(
                vellum_card::ManaCost::NONE,
                &[CostPart::remove_n(CounterKind::PlusOne, 2)],
            ))
            .effect(&gain_life(you(), 1)),
            Ability::activated(Cost::NONE).effect(&add_counters(this(), CounterKind::MinusOne, 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever one or more +1/+1 counters are removed from this creature, you gain 10 plus that
/// much life", so that one removal of two counters and two removals of one differ.
static WATCHER: CardDef = vellum_card::definition::card(
    "Test Watcher",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::triggered(
            &const { Trigger::counters_removed(CounterKind::PlusOne, Subject::This) },
        )
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Plus(10, &Amount::Carried),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// Galloping Lizrog-shaped sorcery: "Remove any number of +1/+1 counters from among creatures you
/// control."
static GATHER: CardDef = vellum_card::definition::card(
    "Test Gather",
    &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&Effect::Choice(ChoiceEffect::Counters(
                CounterChoice::RemoveAnyCountersAmong {
                    among: YOUR_CREATURES,
                    kind: CounterKind::PlusOne,
                },
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Remove three +1/+1 counters from among creatures you control: You gain 1 life."
static PAYER: CardDef = vellum_card::definition::card(
    "Test Payer",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::activated(Cost::of(
            vellum_card::ManaCost::NONE,
            &[CostPart::remove_counters_among(
                CounterKind::PlusOne,
                3,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &FADER, &SUSPENDED, &WALKER, &STEADY, &VOLLEY, &HYDRA, &WATCHER, &GATHER, &PAYER,
]);

const DECK: &Decklist = &[
    (18, LAND.name),
    (2, FADER.name),
    (2, SUSPENDED.name),
    (2, WALKER.name),
    (2, STEADY.name),
    (2, VOLLEY.name),
    (2, HYDRA.name),
    (6, WATCHER.name),
    (2, GATHER.name),
    (2, PAYER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Gives the object in `slot`, in any zone, `n` counters of `kind`, matching no trigger.
fn hold(g: &mut Game, slot: Slot, kind: CounterKind, n: u8) {
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    let _added = g.s.add_counters(object, kind, n, false).unwrap();
}

/// Removes `n` counters of `kind` from the object in `slot`, as the event of it.
fn remove(g: &mut Game, slot: Slot, kind: CounterKind, n: u8) {
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    let e = g.s.remove_counters(object, kind, n, false);
    event::settle(&mut g.s, &g.t, &mut g.x.events, e).unwrap();
}

#[test]
fn removing_the_last_two_counters_at_once_triggers_once() {
    let mut g = game();
    let fader = g.give(g.me, FADER.name, Zone::Battlefield);
    hold(&mut g, fader, CounterKind::Time, 2);
    remove(&mut g, fader, CounterKind::Time, 2);
    assert_eq!(g.s.triggers().len(), 1);
    assert_eq!(g.s.triggers()[0].of.source, Some(g.s.object_ref(fader)));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 21);
}

#[test]
fn removing_one_of_two_counters_does_not_trigger() {
    let mut g = game();
    let fader = g.give(g.me, FADER.name, Zone::Battlefield);
    hold(&mut g, fader, CounterKind::Time, 2);
    remove(&mut g, fader, CounterKind::Time, 1);
    assert!(g.s.triggers().is_empty());
    remove(&mut g, fader, CounterKind::Time, 1);
    assert_eq!(g.s.triggers().len(), 1, "the second removal takes the last");
}

#[test]
fn removing_the_last_counter_of_another_kind_does_not_trigger() {
    let mut g = game();
    let fader = g.give(g.me, FADER.name, Zone::Battlefield);
    hold(&mut g, fader, CounterKind::Time, 1);
    hold(&mut g, fader, CounterKind::Charge, 1);
    remove(&mut g, fader, CounterKind::Charge, 1);
    assert!(g.s.triggers().is_empty());
}

/// CR 122.2: "Counters on an object are not retained if that object moves from one zone to
/// another." Nothing removes them, so nothing triggers.
#[test]
fn counters_lost_by_changing_zones_do_not_trigger() {
    let mut g = game();
    let fader = g.give(g.me, FADER.name, Zone::Battlefield);
    hold(&mut g, fader, CounterKind::Time, 1);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        fader,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    assert!(g.s.triggers().is_empty());
}

#[test]
fn a_suspended_cards_last_counter_triggers_from_exile_only() {
    let mut g = game();
    let exiled = g.give(g.me, SUSPENDED.name, Zone::Exile);
    hold(&mut g, exiled, CounterKind::Time, 1);
    remove(&mut g, exiled, CounterKind::Time, 1);
    assert_eq!(g.s.triggers().len(), 1);
    assert_eq!(g.s.triggers()[0].of.source, Some(g.s.object_ref(exiled)));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 21);

    let buried = g.give(g.me, SUSPENDED.name, Zone::Graveyard);
    hold(&mut g, buried, CounterKind::Time, 1);
    remove(&mut g, buried, CounterKind::Time, 1);
    assert!(g.s.triggers().is_empty(), "its ability works only in exile");
}

#[test]
fn a_loyalty_cost_that_removes_the_last_loyalty_counter_triggers() {
    let mut g = game();
    let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
    assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 1);
    g.pick(Opt::Activate {
        slot: walker,
        ability: ObjectAbility::own(0),
    });
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(
        g.s.player(g.me).life(),
        23,
        "the loyalty ability and the trigger"
    );
    assert_eq!(g.s.object(walker).zone(), Zone::Graveyard, "see CR 704.5i");
}

/// CR 603.2c: "An ability triggers only once each time its trigger event occurs." The damage of
/// one instruction's several sources is dealt at once, so it removes loyalty counters once.
#[test]
fn loyalty_that_several_sources_remove_at_once_triggers_once() {
    for creatures in 1..=2_u8 {
        let mut g = game();
        g.main(g.me);
        let volley = g.give(g.me, VOLLEY.name, Zone::Battlefield);
        let steady = g.give(g.me, STEADY.name, Zone::Battlefield);
        for _ in 0..creatures {
            g.give(g.me, FADER.name, Zone::Battlefield);
        }
        let life = g.s.player(g.me).life();
        g.pick(Opt::Activate {
            slot: volley,
            ability: ObjectAbility::own(0),
        });
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert_eq!(g.s.counters_of(steady, CounterKind::Loyalty), 7 - creatures);
        assert_eq!(g.s.player(g.me).life(), life + 10 + i16::from(creatures));
    }
}

/// Advances from `active`'s postcombat main phase through their end step so end-step triggers fire
/// and resolve.
fn enter_end_step(active: Seat, g: &mut Game) {
    let turn = g.s.turn().number();
    g.at(active, TurnStep::PostcombatMain);
    while g.s.turn().number() == turn {
        let d = g.decide();
        if g.s.turn().number() != turn {
            break;
        }
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
}

#[test]
fn each_counter_removed_triggers_once_per_counter_and_adds_two_at_end_step() {
    let mut g = game();
    g.main(g.me);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    hold(&mut g, hydra, CounterKind::PlusOne, 5);
    remove(&mut g, hydra, CounterKind::PlusOne, 3);
    assert_eq!(
        g.s.triggers().len(),
        3,
        "three counters make three triggers"
    );
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 2);

    enter_end_step(g.me, &mut g);
    assert_eq!(
        g.s.counters_of(hydra, CounterKind::PlusOne),
        8,
        "2 remaining + 6 from three delayed triggers"
    );
}

#[test]
fn each_counter_removed_triggers_from_damage_cost_and_minus_counter_sba() {
    // 1. Damage prevention (clause 3) removes 2 counters -> 2 triggers -> +4 at end step.
    let mut g = game();
    g.main(g.me);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    let fader = g.give(g.them, FADER.name, Zone::Battlefield);
    hold(&mut g, hydra, CounterKind::PlusOne, 4);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let (source, to) = (g.s.object_ref(fader), g.s.object_ref(hydra));
    {
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
        crate::facade::combat::damage::deal(
            &mut game,
            source,
            crate::facade::replacement::event::Recipient::Permanent(to),
            2,
            false,
        )
        .unwrap();
    }
    assert_eq!(g.s.triggers().len(), 2, "two counters removed by damage");
    resolve_all(&g.t, &mut g.s, &mut g.x);
    enter_end_step(g.me, &mut g);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 6);

    // 2. Cost removes 2 counters -> 2 triggers.
    let mut g = game();
    g.main(g.me);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    hold(&mut g, hydra, CounterKind::PlusOne, 3);
    g.pick(Opt::Activate {
        slot: hydra,
        ability: ObjectAbility::own(3),
    });
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 1);
    enter_end_step(g.me, &mut g);
    assert_eq!(
        g.s.counters_of(hydra, CounterKind::PlusOne),
        5,
        "1 remaining + 4 from two triggers for removing 2 counters as a cost"
    );

    // 3. -1/-1 counter SBA (CR 704.5q) removes a +1/+1 counter -> 1 trigger.
    let mut g = game();
    g.main(g.me);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    hold(&mut g, hydra, CounterKind::PlusOne, 3);
    g.pick(Opt::Activate {
        slot: hydra,
        ability: ObjectAbility::own(4),
    });
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 2);
    enter_end_step(g.me, &mut g);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 4);
}

#[test]
fn each_counter_removed_during_end_step_waits_for_next_end_step() {
    let mut g = game();
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    hold(&mut g, hydra, CounterKind::PlusOne, 3);
    g.at(g.me, TurnStep::End);
    resolve_all(&g.t, &mut g.s, &mut g.x);

    remove(&mut g, hydra, CounterKind::PlusOne, 1);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(
        g.s.counters_of(hydra, CounterKind::PlusOne),
        2,
        "does not trigger during the current end step"
    );

    enter_end_step(g.them, &mut g);
    assert_eq!(
        g.s.counters_of(hydra, CounterKind::PlusOne),
        4,
        "triggers at the beginning of the next turn's end step"
    );
}

#[test]
fn each_counter_removed_leaving_before_end_step_and_dying_with_counters() {
    // Leaves before end step: delayed trigger does nothing.
    let mut g = game();
    g.main(g.me);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    hold(&mut g, hydra, CounterKind::PlusOne, 3);
    remove(&mut g, hydra, CounterKind::PlusOne, 1);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        hydra,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    g.at(g.me, TurnStep::End);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(hydra).zone(), Zone::Graveyard);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 0);

    // Dying with counters: counters are not "removed", so nothing triggers.
    let mut g = game();
    g.main(g.me);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    hold(&mut g, hydra, CounterKind::PlusOne, 3);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        hydra,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    assert!(g.s.triggers().is_empty());
}

/// Two [`WATCHER`]s with three and five +1/+1 counters, so that no pick finds them alike.
fn watched() -> (Game, Slot, Slot) {
    let mut g = game();
    g.main(g.me);
    let first = g.give(g.me, WATCHER.name, Zone::Battlefield);
    let second = g.give(g.me, WATCHER.name, Zone::Battlefield);
    hold(&mut g, first, CounterKind::PlusOne, 3);
    hold(&mut g, second, CounterKind::PlusOne, 5);
    (g, first, second)
}

/// Picks `first`, `second` and `first` again, each pick asked with the counters picked before it
/// already gone.
fn pick_three(g: &mut Game, first: Slot, second: Slot) {
    for (slot, left) in [(first, [3, 5]), (second, [2, 5]), (first, [2, 4])] {
        // A cost offers the permanents alone, an effect offers Done beside them.
        let kind = g.decide().kind;
        let seen = [first, second].map(|s| g.s.counters_of(s, CounterKind::PlusOne));
        assert_eq!(seen, left);
        if kind == DecisionKind::ChooseObject {
            g.pick_object(slot);
        } else {
            g.pick(Opt::Object(slot));
        }
    }
}

/// Passes priority until the stack is empty, ordering triggers as they come.
fn resolve_stack(g: &mut Game) {
    while !g.s.stack().is_empty() || !g.s.triggers().is_empty() {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
}

/// CR 603.2c: "An ability triggers only once each time its trigger event occurs." The picks are
/// one removal from each creature, so the first's ability gains 12 and the second's 11.
#[test]
fn counters_picked_from_among_creatures_leave_each_in_one_removal() {
    let (mut g, first, second) = watched();
    let spell = g.give(g.me, GATHER.name, Zone::Hand);
    g.pick(cast(spell));
    pick_three(&mut g, first, second);
    g.decide();
    let seen = [first, second].map(|s| g.s.counters_of(s, CounterKind::PlusOne));
    assert_eq!(seen, [1, 4]);
    g.pick(Opt::Done);
    resolve_stack(&mut g);
    assert_eq!(g.s.player(g.me).life(), 20 + 12 + 11);
}

#[test]
fn a_cost_taken_from_among_creatures_takes_from_each_in_one_removal() {
    let (mut g, first, second) = watched();
    let payer = g.give(g.me, PAYER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: payer,
        ability: ObjectAbility::own(0),
    });
    pick_three(&mut g, first, second);
    resolve_stack(&mut g);
    assert_eq!(g.s.player(g.me).life(), 20 + 12 + 11 + 1);
}
