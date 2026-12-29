//! Damage that is halved ([`vellum_card::Rewrite::HalveRoundedDown`]), that destroys its permanent
//! instead ([`vellum_card::Rewrite::DestroyInsteadOnce`], CR 614.1a), or that a shield prevents with
//! something for each 1 damage ([`vellum_card::Prevention::AllThen`], CR 615.5).

use vellum_card::effect::build::{
    add_counters, creature as a_creature, damage_from, deal_damage_to_any_target,
    deal_unpreventable_damage_to_any_target, destroy_instead_of_next_damage,
    prevent_all_damage_by_and_gain_life, prevent_all_damage_for_counters, prevent_damage,
    prevent_next_damage_to_any_target, regenerate, target,
};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, CounterKind, DamageMatch, Face, Keywords, ManaCost, Objects, Players,
    PreventSide, Prevention, Recipients, Replacement, SpecIx, TargetSpec, Trigger, Types,
    Zone as CardZone,
};

use super::super::LAND;
use super::super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const INSTANT: Face = FREE.types(Types::INSTANT);
const CREATURE: Face = FREE.types(Types::CREATURE);

/// "The next time damage would be dealt to target creature this turn, destroy that creature instead."
static DOOM: CardDef = card(
    "Test Doom",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy_instead_of_next_damage(target()))])],
);
/// "Prevent all damage that would be dealt to target creature this turn. For each 1 damage prevented
/// this way, put a +1/+1 counter on that creature."
static BRACE: CardDef = card(
    "Test Brace",
    &[
        INSTANT.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &prevent_all_damage_for_counters(target(), CounterKind::PlusOne),
        )]),
    ],
);
/// "Prevent all damage that would be dealt by creatures this turn. You gain life equal to the damage
/// prevented this way."
static CHANT: CardDef = card(
    "Test Chant",
    &[INSTANT
        .abilities(&[Ability::spell().effect(&prevent_all_damage_by_and_gain_life(a_creature()))])],
);
/// "Prevent the next 2 damage that would be dealt to any target this turn."
static MENDING: CardDef = card(
    "Test Mending",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage_to_any_target(2))])],
);
/// "The next time damage would be dealt to target creature this turn, prevent that damage."
static WARD: CardDef = card(
    "Test Ward",
    &[
        INSTANT.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &prevent_damage(
                Recipients::Permanents(target()),
                Prevention::NextTime,
                None,
                PreventSide::To,
                false,
            ),
        )]),
    ],
);
static REGROWTH: CardDef = card(
    "Test Regrowth",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&regenerate(target()))])],
);
static BOLT: CardDef = card(
    "Test Bolt",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])],
);
/// "Test Spite deals 3 damage to any target. The damage can't be prevented."
static SPITE: CardDef = card(
    "Test Spite",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_unpreventable_damage_to_any_target(3))])],
);
/// "Each creature deals 1 damage to any target."
static GANG: CardDef = card(
    "Test Gang",
    &[
        INSTANT.abilities(&[Ability::spell().target(&TargetSpec::any_target()).effect(
            &damage_from(
                Objects::All {
                    zone: CardZone::Battlefield,
                    filter: a_creature(),
                },
                &Recipients::target(SpecIx::new(0)),
                Amount::Fixed(1),
            ),
        )]),
    ],
);
static HALVER: CardDef = card(
    "Test Halver",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::halves_damage_matching(
            &DamageMatch::ANY,
        ))])],
);
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::multiplies_damage(2))])],
);
static BODY: CardDef = card("Test Body", &[CREATURE.power_toughness(1, 9)]);
static IDOL: CardDef = card(
    "Test Idol",
    &[CREATURE
        .keywords(Keywords::INDESTRUCTIBLE)
        .power_toughness(1, 9)],
);
/// "Whenever you gain life, put a +1/+1 counter on this creature."
static WITNESS: CardDef = card(
    "Test Witness",
    &[CREATURE
        .power_toughness(1, 9)
        .abilities(&[Ability::triggered(&Trigger::gains_life(Players::You))
            .effect(&add_counters(Objects::This, CounterKind::PlusOne, 1))])],
);

static COUNTER_SHIELD: CardDef = card(
    "Test Counter Shield",
    &[
        INSTANT.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &prevent_damage(
                Recipients::Permanents(target()),
                Prevention::AllThen(vellum_card::Follow::CountersOfDamage(CounterKind::PlusOne)),
                None,
                PreventSide::To,
                false,
            ),
        )]),
    ],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DOOM,
    &BRACE,
    &COUNTER_SHIELD,
    &CHANT,
    &MENDING,
    &WARD,
    &REGROWTH,
    &BOLT,
    &SPITE,
    &GANG,
    &HALVER,
    &DOUBLER,
    &BODY,
    &IDOL,
    &WITNESS,
]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (2, DOOM.name),
    (2, BRACE.name),
    (2, COUNTER_SHIELD.name),
    (2, CHANT.name),
    (2, MENDING.name),
    (2, WARD.name),
    (2, REGROWTH.name),
    (4, BOLT.name),
    (2, SPITE.name),
    (2, GANG.name),
    (2, HALVER.name),
    (2, DOUBLER.name),
    (4, BODY.name),
    (2, IDOL.name),
    (2, WITNESS.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Answers with `opt`, whether the question lists options or objects alone.
fn chooses(g: &mut Game, opt: Opt) {
    let d = g.current();
    let object = if let Opt::Object(slot) = opt {
        object_index(&d, slot)
    } else {
        None
    };
    let choice = index_of(&d, opt).or(object).expect("an answer on offer");
    g.choose(choice);
}

/// P0 casts `card` at `at`, if it has a target, and it resolves. Returns its card.
fn casts(g: &mut Game, card: &CardDef, at: Option<Opt>) -> Slot {
    let spell = g.give(g.me, card.name, Zone::Hand);
    g.pick(cast(spell));
    // The one legal target is chosen without asking.
    if let Some(at) = at
        && g.current().kind == DecisionKind::Target
    {
        chooses(g, at);
    }
    g.pass_both();
    spell
}

fn counters(g: &Game, slot: Slot) -> u32 {
    u32::from(g.s.counters_of(slot, CounterKind::PlusOne))
}

#[test]
fn the_next_damage_destroys_the_creature_even_if_it_cant_be_prevented() {
    for damage in [&BOLT, &SPITE] {
        let mut g = game();
        let body = g.give(g.them, BODY.name, Zone::Battlefield);
        casts(&mut g, &DOOM, Some(Opt::Object(body)));
        assert!(g.s.object(body).on_battlefield());
        casts(&mut g, damage, Some(Opt::Object(body)));
        assert!(!g.s.object(body).on_battlefield());
        assert!(!g.s.has_damage_effects(), "it is used up");
    }
}

/// The damage is not dealt, though the creature is not destroyed, and later damage is.
#[test]
fn an_indestructible_or_regenerated_creature_stays_undamaged_and_later_damage_is_dealt() {
    for regenerates in [false, true] {
        let mut g = game();
        let name = if regenerates { BODY.name } else { IDOL.name };
        let body = g.give(g.them, name, Zone::Battlefield);
        if regenerates {
            casts(&mut g, &REGROWTH, Some(Opt::Object(body)));
        }
        casts(&mut g, &DOOM, Some(Opt::Object(body)));
        casts(&mut g, &BOLT, Some(Opt::Object(body)));
        assert!(g.s.object(body).on_battlefield());
        assert_eq!(g.s.object(body).damage(), 0);
        assert_eq!(g.s.object(body).is_tapped(), regenerates);
        casts(&mut g, &BOLT, Some(Opt::Object(body)));
        assert_eq!(g.s.object(body).damage(), 3);
    }
}

/// Two creatures would each deal it 1 damage at once. The effect replaces the damage of one source.
#[test]
fn it_replaces_the_damage_of_one_of_two_simultaneous_sources() {
    let mut g = game();
    let idol = g.give(g.them, IDOL.name, Zone::Battlefield);
    g.give(g.them, BODY.name, Zone::Battlefield);
    casts(&mut g, &DOOM, Some(Opt::Object(idol)));
    casts(&mut g, &GANG, Some(Opt::Object(idol)));
    assert_eq!(g.s.object(idol).damage(), 1);
}

/// A regeneration shield replaces one destruction, and two effects destroy the creature twice.
#[test]
fn two_of_them_and_two_sources_destroy_a_creature_with_one_regeneration_shield() {
    let mut g = game();
    let body = g.give(g.them, BODY.name, Zone::Battlefield);
    g.give(g.them, IDOL.name, Zone::Battlefield);
    casts(&mut g, &REGROWTH, Some(Opt::Object(body)));
    casts(&mut g, &DOOM, Some(Opt::Object(body)));
    casts(&mut g, &DOOM, Some(Opt::Object(body)));
    casts(&mut g, &GANG, Some(Opt::Object(body)));
    assert!(!g.s.object(body).on_battlefield());
}

/// See CR 616.1. Halved first, 1 damage is none, so nothing destroys the creature. More damage makes
/// no difference to the destruction, so a doubler asks nothing.
#[test]
fn damage_that_another_effect_leaves_none_of_destroys_nothing() {
    for halved_first in [true, false] {
        let mut g = game();
        let halver = g.give(g.them, HALVER.name, Zone::Battlefield);
        let body = g.give(g.me, BODY.name, Zone::Battlefield);
        let doom = casts(&mut g, &DOOM, Some(Opt::Object(body)));
        casts(&mut g, &GANG, Some(Opt::Object(body)));
        assert_eq!(g.current().kind, DecisionKind::ChooseObject);
        chooses(
            &mut g,
            Opt::Object(if halved_first { halver } else { doom }),
        );
        assert_eq!(g.s.object(body).on_battlefield(), halved_first);
        assert_eq!(g.s.has_damage_effects(), halved_first);
    }
    let mut g = game();
    g.give(g.them, DOUBLER.name, Zone::Battlefield);
    let body = g.give(g.me, BODY.name, Zone::Battlefield);
    casts(&mut g, &DOOM, Some(Opt::Object(body)));
    casts(&mut g, &BOLT, Some(Opt::Object(body)));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(!g.s.object(body).on_battlefield());
}

#[test]
fn a_shield_puts_a_counter_for_each_damage_each_time_and_none_for_unpreventable_damage() {
    let mut g = game();
    let body = g.give(g.them, BODY.name, Zone::Battlefield);
    let other = g.give(g.them, BODY.name, Zone::Battlefield);
    casts(&mut g, &BRACE, Some(Opt::Object(body)));
    casts(&mut g, &BOLT, Some(Opt::Object(body)));
    assert_eq!((counters(&g, body), g.s.object(body).damage()), (3, 0));
    // From each of the two creatures at once.
    casts(&mut g, &GANG, Some(Opt::Object(body)));
    assert_eq!((counters(&g, body), g.s.object(body).damage()), (5, 0));
    casts(&mut g, &SPITE, Some(Opt::Object(body)));
    assert_eq!((counters(&g, body), g.s.object(body).damage()), (5, 3));
    casts(&mut g, &BOLT, Some(Opt::Object(other)));
    assert_eq!((counters(&g, other), g.s.object(other).damage()), (0, 3));
}

/// Creatures' damage alone is prevented, that of one that arrived later too, and all that is dealt at
/// one time is one gain of life.
#[test]
fn a_shield_against_creatures_gains_life_once_for_damage_dealt_at_one_time() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let witness = g.give(me, WITNESS.name, Zone::Battlefield);
    casts(&mut g, &CHANT, None);
    g.give(them, BODY.name, Zone::Battlefield);
    casts(&mut g, &GANG, Some(Opt::Player(them)));
    g.pass_both();
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (22, 20));
    assert_eq!(counters(&g, witness), 1, "it triggered once");
    casts(&mut g, &BOLT, Some(Opt::Player(them)));
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (22, 17));
}

/// See CR 616.1. What a shield prevents first is counted before or after the damage is doubled.
#[test]
fn the_affected_player_orders_a_shield_that_puts_counters_and_a_doubler() {
    for doubled_first in [true, false] {
        let mut g = game();
        let doubler = g.give(g.them, DOUBLER.name, Zone::Battlefield);
        let body = g.give(g.me, BODY.name, Zone::Battlefield);
        let brace = casts(&mut g, &BRACE, Some(Opt::Object(body)));
        casts(&mut g, &BOLT, Some(Opt::Object(body)));
        assert_eq!(g.current().kind, DecisionKind::ChooseObject);
        chooses(
            &mut g,
            Opt::Object(if doubled_first { doubler } else { brace }),
        );
        assert_eq!(counters(&g, body), if doubled_first { 6 } else { 3 });
        assert_eq!(g.s.object(body).damage(), 0);
    }
}

#[test]
fn damage_is_halved_rounded_down_by_each_even_if_it_cant_be_prevented() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, HALVER.name, Zone::Battlefield);
    casts(&mut g, &BOLT, Some(Opt::Player(them)));
    assert_eq!(g.s.player(them).life(), 19);
    casts(&mut g, &SPITE, Some(Opt::Player(them)));
    assert_eq!(g.s.player(them).life(), 18);
    g.give(them, HALVER.name, Zone::Battlefield);
    casts(&mut g, &BOLT, Some(Opt::Player(them)));
    assert_eq!(g.s.player(them).life(), 18, "3 is 1 and then none");
}

/// See CR 616.1. Of 3 damage, halving first leaves 1, which is doubled to 2 or prevented, and a
/// shield for 2 or a doubler first leaves none or 3.
#[test]
fn the_affected_player_orders_halving_with_a_doubler_and_a_shield() {
    for (other, halved_first, life) in [
        (&DOUBLER, true, 18),
        (&DOUBLER, false, 17),
        (&MENDING, true, 20),
        (&MENDING, false, 20),
    ] {
        let mut g = game();
        let me = g.me;
        let halver = g.give(g.them, HALVER.name, Zone::Battlefield);
        let other = if other.name == DOUBLER.name {
            g.give(g.them, other.name, Zone::Battlefield)
        } else {
            casts(&mut g, other, Some(Opt::Player(me)))
        };
        casts(&mut g, &BOLT, Some(Opt::Player(me)));
        assert_eq!(g.current().kind, DecisionKind::ChooseObject);
        chooses(
            &mut g,
            Opt::Object(if halved_first { halver } else { other }),
        );
        assert_eq!(g.s.player(me).life(), life);
    }
}

/// Counters come before halving unless the player chooses otherwise.
#[test]
fn halving_is_offered_after_what_counts_the_damage() {
    let mut g = game();
    let halver = g.give(g.them, HALVER.name, Zone::Battlefield);
    let body = g.give(g.me, BODY.name, Zone::Battlefield);
    let brace = casts(&mut g, &BRACE, Some(Opt::Object(body)));
    casts(&mut g, &BOLT, Some(Opt::Object(body)));
    let d = g.current();
    assert_eq!(
        d.candidates.option(crate::facade::Choice(0)),
        Some(Opt::Object(brace))
    );
    assert_eq!(d.len(), 2);
    chooses(&mut g, Opt::Object(halver));
    assert_eq!(counters(&g, body), 1);
}

/// Halving 1 damage leaves none, so it keeps a shield that the damage would use up.
#[test]
fn halving_one_damage_first_keeps_a_shield_against_the_next() {
    for halved_first in [true, false] {
        let mut g = game();
        let halver = g.give(g.them, HALVER.name, Zone::Battlefield);
        let body = g.give(g.me, BODY.name, Zone::Battlefield);
        let ward = casts(&mut g, &WARD, Some(Opt::Object(body)));
        casts(&mut g, &GANG, Some(Opt::Object(body)));
        assert_eq!(g.current().kind, DecisionKind::ChooseObject);
        chooses(
            &mut g,
            Opt::Object(if halved_first { halver } else { ward }),
        );
        assert_eq!(g.s.object(body).damage(), 0);
        assert_eq!(g.s.has_damage_effects(), halved_first);
    }
}

/// A shield with `Follow::CountersOfDamage` still puts +1/+1 counters on the creature when
/// damage can't be prevented, and the unpreventable damage is still dealt (CR 615.12).
#[test]
fn counters_of_damage_still_puts_counters_on_unpreventable_damage() {
    let mut g = game();
    let body = g.give(g.me, BODY.name, Zone::Battlefield);
    casts(&mut g, &COUNTER_SHIELD, Some(Opt::Object(body)));
    casts(&mut g, &SPITE, Some(Opt::Object(body)));
    assert_eq!(g.s.object(body).damage(), 3);
    assert_eq!(counters(&g, body), 3);
}
