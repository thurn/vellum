//! Effects on the next time a source would deal damage: all that it deals at one time, to however
//! many recipients, is prevented or multiplied, and its later damage is not (see CR 615.8). Also an
//! effect that makes all damage one amount, and prevention of what several targets would deal.

use vellum_card::effect::build::{
    choose_damage_source, creature, deal_damage_to_any_target_and_you,
    multiply_next_damage_by_that_source, prevent_damage, prevent_next_damage_by_chosen_source,
    redirect_next_spell_to_its_controller, sequence, set_all_damage,
};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Cost, DamageMatch, Duration, Effect, Face, Filter, ManaCost,
    ObjectAbility, Objects, Players, PreventSide, Prevention, Recipients, Rewrite, SpecIx,
    TargetKind, TargetSpec, Types, Zone as CardZone,
};

use crate::LAND;
use crate::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const TARGET: Objects = Objects::Target(SpecIx::new(0));

/// "Deals 2 damage to each creature and each player."
const TO_EACH: Effect = Effect::DealDamage {
    to: Recipients::Both(
        Players::EachPlayer,
        Objects::All {
            zone: CardZone::Battlefield,
            filter: creature(),
        },
    ),
    amount: Amount::Fixed(2),
};
static QUAKE: CardDef = card(
    "Test Quake",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&TO_EACH)])],
);
static STORMER: CardDef = card(
    "Test Stormer",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(5, 9)
        .abilities(&[Ability::activated(Cost::NONE).effect(&TO_EACH)])],
);
/// "The next time target creature would deal damage this turn, it deals double that damage instead."
static DOUBLED: CardDef = card(
    "Test Doubled",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &DamageMatch::ANY,
            rewrite: Rewrite::MultiplyNext {
                times: 2,
                by: TARGET,
            },
            duration: Duration::EndOfTurn,
        })])],
);
/// "The next time target creature would deal damage this turn, prevent that damage."
static STOPPED: CardDef = card(
    "Test Stopped",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(TARGET),
            Prevention::NextTime,
            None,
            PreventSide::By,
            false,
        ))])],
);
/// "Choose a source you control. The next time that source would deal damage this turn, it deals
/// double that damage instead."
static THAT_SOURCE: CardDef = card(
    "Test That Source",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            choose_damage_source(&Filter::Whose(&Players::You)),
            multiply_next_damage_by_that_source(2),
        ]))])],
);
static CHOSEN: CardDef = card(
    "Test Chosen",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell().effect(&prevent_next_damage_by_chosen_source(&Filter::Any))
    ])],
);
static LEVEL: CardDef = card(
    "Test Level",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&set_all_damage(2))])],
);
static MIRROR: CardDef = card(
    "Test Mirror",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&redirect_next_spell_to_its_controller())])],
);
/// "Prevent all damage two target creatures would deal this turn."
static CALM: CardDef = card(
    "Test Calm",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[prevent_damage(
            Recipients::Permanents(TARGET),
            Prevention::All,
            None,
            PreventSide::By,
            false,
        )]))])],
);

/// Char's effect: "deals 4 damage to any target and 2 damage to you".
static SEAR: CardDef = card(
    "Test Sear",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target_and_you::<4, 2>())])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &QUAKE,
    &STORMER,
    &DOUBLED,
    &STOPPED,
    &CHOSEN,
    &THAT_SOURCE,
    &LEVEL,
    &MIRROR,
    &CALM,
    &SEAR,
]);
const DECK: &Decklist = &[
    (40, LAND.name),
    (3, QUAKE.name),
    (3, STORMER.name),
    (1, DOUBLED.name),
    (1, STOPPED.name),
    (1, CHOSEN.name),
    (1, THAT_SOURCE.name),
    (1, LEVEL.name),
    (1, MIRROR.name),
    (1, CALM.name),
    (1, SEAR.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// I cast the card and it resolves. A target with one legal choice left is chosen without a question.
fn casts(g: &mut Game, name: &str, picks: &[Slot]) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    for &pick in picks {
        if g.current().kind == DecisionKind::Target {
            g.pick_object(pick);
        }
    }
    g.pass_both();
}

fn storms(g: &mut Game, stormer: Slot) {
    g.pick(Opt::Activate {
        slot: stormer,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
}

/// Deals `amount` noncombat damage from `source` to `to`.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap();
}

/// My life, theirs, and the damage on `creature`.
fn dealt(g: &Game, creature: Slot) -> (i32, i32, u8) {
    let life = |player| i32::from(g.s.player(player).life());
    (life(g.me), life(g.them), g.s.object(creature).damage())
}

#[test]
fn the_next_damage_of_a_creature_is_doubled_for_every_recipient_once() {
    let mut g = game();
    let stormer = g.give(g.me, STORMER.name, Zone::Battlefield);
    casts(&mut g, DOUBLED.name, &[stormer]);
    storms(&mut g, stormer);
    assert_eq!(dealt(&g, stormer), (16, 16, 4));
    storms(&mut g, stormer);
    assert_eq!(dealt(&g, stormer), (14, 14, 6));
}

#[test]
fn the_next_damage_of_a_creature_is_prevented_for_every_recipient_once() {
    let mut g = game();
    let stormer = g.give(g.me, STORMER.name, Zone::Battlefield);
    casts(&mut g, STOPPED.name, &[stormer]);
    storms(&mut g, stormer);
    assert_eq!(dealt(&g, stormer), (20, 20, 0));
    storms(&mut g, stormer);
    assert_eq!(dealt(&g, stormer), (18, 18, 2));
}

#[test]
fn the_next_damage_of_a_chosen_source_is_prevented_for_everything_once() {
    let mut g = game();
    let [chosen, other] = [(); 2].map(|()| g.give(g.me, STORMER.name, Zone::Battlefield));
    let spell = g.give(g.me, CHOSEN.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.pick_object(chosen);
    storms(&mut g, other);
    assert_eq!(dealt(&g, chosen), (18, 18, 2));
    storms(&mut g, chosen);
    assert_eq!(dealt(&g, chosen), (18, 18, 2));
    storms(&mut g, chosen);
    assert_eq!(dealt(&g, chosen), (16, 16, 4));
}

/// The source is a spell on the stack, and the next one its controller casts is another object.
#[test]
fn the_damage_of_a_chosen_spell_is_doubled_and_that_of_the_next_is_not() {
    let mut g = game();
    let stormer = g.give(g.them, STORMER.name, Zone::Battlefield);
    // Of two equal cards the lower slot is offered.
    let mut quakes = [(); 2].map(|()| g.give(g.me, QUAKE.name, Zone::Hand));
    quakes.sort_unstable();
    let [first, second] = quakes;
    let gambit = g.give(g.me, THAT_SOURCE.name, Zone::Hand);
    g.pick(cast(first));
    g.pick(cast(gambit));
    g.pass_both();
    g.pick_object(first);
    g.pass_both();
    assert_eq!(dealt(&g, stormer), (16, 16, 4));
    g.pick(cast(second));
    g.pass_both();
    assert_eq!(dealt(&g, stormer), (14, 14, 6));
}

/// All that the chosen permanent deals at one time is doubled, and only once.
#[test]
fn the_next_damage_of_a_source_chosen_earlier_is_multiplied_once() {
    let mut g = game();
    let [chosen, other] = [(); 2].map(|()| g.give(g.me, STORMER.name, Zone::Battlefield));
    let spell = g.give(g.me, THAT_SOURCE.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.pick_object(chosen);
    storms(&mut g, other);
    assert_eq!(dealt(&g, chosen), (18, 18, 2));
    storms(&mut g, chosen);
    assert_eq!(dealt(&g, chosen), (14, 14, 6));
    storms(&mut g, chosen);
    assert_eq!(dealt(&g, chosen), (12, 12, 8));
}

#[test]
fn a_set_amount_raises_and_lowers_damage_but_makes_none_of_no_damage() {
    let mut g = game();
    let stormer = g.give(g.me, STORMER.name, Zone::Battlefield);
    casts(&mut g, LEVEL.name, &[]);
    let me = Recipient::Player(g.me);
    for (amount, life) in [(5, 18), (1, 16), (0, 16)] {
        deal(&mut g, stormer, me, amount);
        assert_eq!(dealt(&g, stormer), (life, 20, 0));
    }
}

/// Damage from a permanent is no spell's, and damage from your own spell goes to its controller, you.
#[test]
fn only_a_spells_damage_to_you_uses_up_a_redirection_to_its_controller() {
    let mut g = game();
    let stormer = g.give(g.them, STORMER.name, Zone::Battlefield);
    casts(&mut g, MIRROR.name, &[]);
    let me = Recipient::Player(g.me);
    deal(&mut g, stormer, me, 1);
    assert_eq!(dealt(&g, stormer), (19, 20, 0));
    assert!(g.s.has_damage_effects());
    casts(&mut g, QUAKE.name, &[]);
    assert_eq!(dealt(&g, stormer), (17, 18, 2));
    assert!(!g.s.has_damage_effects(), "it is used up");
}

/// The opponent's Quake would deal 2 to each player and creature: my 2 is dealt to them as well, and
/// the damage to the others is as printed.
#[test]
fn an_opponents_spell_deals_its_damage_to_you_to_them_instead() {
    let mut g = game();
    let stormer = g.give(g.me, STORMER.name, Zone::Battlefield);
    casts(&mut g, MIRROR.name, &[]);
    let quake = g.give(g.them, QUAKE.name, Zone::Hand);
    g.main(g.them);
    g.pick(cast(quake));
    g.pass_both();
    assert_eq!(dealt(&g, stormer), (20, 16, 2));
}

/// The two targets are the only creatures there, and a third arrives later.
#[test]
fn all_that_each_of_two_targets_would_deal_is_prevented() {
    let mut g = game();
    let targets = [(); 2].map(|()| g.give(g.me, STORMER.name, Zone::Battlefield));
    casts(&mut g, CALM.name, &targets);
    let other = g.give(g.me, STORMER.name, Zone::Battlefield);
    let them = Recipient::Player(g.them);
    for (source, life) in [(targets[0], 20), (targets[1], 20), (other, 17)] {
        deal(&mut g, source, them, 3);
        assert_eq!(dealt(&g, other), (20, life, 0));
    }
}

#[test]
fn preventing_a_spells_next_damage_covers_its_target_and_its_controller() {
    let mut g = game();
    let creature = g.give(g.me, STORMER.name, Zone::Battlefield);
    let sear = g.give(g.me, SEAR.name, Zone::Hand);
    g.pick(cast(sear));
    g.pick(Opt::Object(creature));
    // The spell waits on the stack while its controller chooses it as the source.
    let chosen = g.give(g.me, CHOSEN.name, Zone::Hand);
    g.pick(cast(chosen));
    g.pass_both();
    g.pick_object(sear);
    g.pass_both();
    assert_eq!(dealt(&g, creature), (20, 20, 0));
}
