//! All the damage of the next event dealt to something else
//! ([`vellum_card::Rewrite::RedirectNextEvent`], CR 614.9), damage to a player put on a permanent as
//! counters instead ([`vellum_card::Rewrite::AsCountersOnThis`]) and life not gained
//! ([`vellum_card::Rewrite::GainNoLife`]), where several apply at the same time.

use vellum_card::effect::build::{
    creature as a_creature, gain_life, redirect_next_combat_damage_by_this,
    redirect_next_event_from_chosen_source, redirect_next_event_to_any_target, redirect_next_event_to_this, you,
};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Cost, CounterKind, DamageMatch, Effect, Face, Filter, ManaCost,
    ObjectAbility, Objects, Players, Recipients, Replacement, SpecIx, TargetSpec, Types, Zone as CardZone,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

mod by_maker;
mod by_source;

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static PLAIN: CardDef = card(
    "Test Plain",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
/// "{0}: The next time damage would be dealt to this creature and/or you this turn, that damage is
/// dealt to any target instead."
static MIRROR: CardDef = card(
    "Test Mirror",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 9)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::any_target())
            .effect(&redirect_next_event_to_any_target())])],
);
/// "{0}: The next time a source of your choice would deal damage to you this turn, that damage is
/// dealt to this creature instead."
static BEACON: CardDef = card(
    "Test Beacon",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 9)
        .abilities(&[Ability::activated(Cost::NONE).effect(
            &redirect_next_event_from_chosen_source(Recipients::Permanents(Objects::This)),
        )])],
);
/// "{0}: The next time this creature would deal combat damage this turn, it deals that damage to you
/// instead."
static CLUMSY: CardDef = card(
    "Test Clumsy",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 9)
        .abilities(&[Ability::activated(Cost::NONE).effect(
            &redirect_next_combat_damage_by_this(Recipients::Players(Players::You)),
        )])],
);
/// "Deals 2 damage to each creature and each player."
static QUAKE: CardDef = card(
    "Test Quake",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: CardZone::Battlefield,
                    filter: a_creature(),
                },
            ),
            amount: Amount::Fixed(2),
        })])],
);
/// "If damage would be dealt to you, put that many depletion counters on this enchantment instead."
static BUBBLE: CardDef = card(
    "Test Bubble",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(
            &Replacement::damage_as_counters_on_this(
                &DamageMatch {
                    source: Filter::Any,
                    to: Some(Recipients::Players(Players::You)),
                    combat: None,
                },
                CounterKind::Depletion,
            ),
        )])],
);
/// "If a player would gain life, that player gains no life instead."
static VORTEX: CardDef = card(
    "Test Vortex",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::gains_no_life(
            Players::EachPlayer,
        ))])],
);
/// "If you would gain life, you gain twice that much life instead."
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::multiplies_life_gained(
            Players::You,
            2,
        ))])],
);
/// "If a player would gain life, that player loses that much life instead."
static REMEDY: CardDef = card(
    "Test Remedy",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::lose_instead_of_gain(
            Players::EachPlayer,
        ))])],
);
/// "You gain 3 life."
static GAIN: CardDef = card(
    "Test Gain",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 3))])],
);

/// "{0}: The next time damage would be dealt to this creature this turn, that damage is dealt to
/// any target instead."
static THICKET: CardDef = card(
    "Test Thicket",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 9)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::any_target())
            .effect(&redirect_next_event_to_this())])],
);
/// "Deals 3 damage to any target. If this would deal damage to a creature, that damage can't be
/// prevented or dealt instead to another permanent or player."
static BURST: CardDef = card(
    "Test Burst",
    &[FREE.types(Types::SORCERY).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamageUnstoppable {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Fixed(3),
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &PLAIN, &MIRROR, &BEACON, &CLUMSY, &QUAKE, &BUBBLE, &VORTEX, &DOUBLER, &REMEDY, &GAIN, &THICKET,
    &BURST,
]);
const DECK: &Decklist = &[
    (27, LAND.name),
    (1, THICKET.name),
    (1, BURST.name),
    (3, PLAIN.name),
    (1, MIRROR.name),
    (1, BEACON.name),
    (1, CLUMSY.name),
    (1, QUAKE.name),
    (3, BUBBLE.name),
    (1, VORTEX.name),
    (1, DOUBLER.name),
    (1, REMEDY.name),
    (2, GAIN.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Activates the one ability of `slot`.
fn activates(g: &mut Game, slot: Slot) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
}

/// Deals `amount` damage from `source` to `to`, combat damage with `combat`.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8, combat: bool) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, combat).unwrap();
}

/// See CR 510.2 and CR 614.9. One spell deals its damage to the creature and its controller at the
/// same time, so both are redirected, however much each is. The redirection is then used up.
#[test]
fn all_the_damage_of_one_event_is_redirected_and_none_of_the_next() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mirror = g.give(me, MIRROR.name, Zone::Battlefield);
    let target = g.give(them, PLAIN.name, Zone::Battlefield);
    activates(&mut g, mirror);
    g.pick(Opt::Object(target));
    g.pass_both();
    let quake = g.give(me, QUAKE.name, Zone::Hand);
    g.pick(cast(quake));
    g.pass_both();
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (20, 18));
    assert_eq!(g.s.object(mirror).damage(), 0);
    assert_eq!(g.s.object(target).damage(), 6, "its own 2 and both others");
    assert!(!g.s.has_damage_effects(), "it is used up");
    deal(&mut g, target, Recipient::Player(me), 3, false);
    assert_eq!(g.s.player(me).life(), 17);
}

/// Another source's damage leaves the redirection, and all the damage of the chosen one uses it up.
#[test]
fn a_chosen_source_is_redirected_once_whatever_it_deals() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let beacon = g.give(me, BEACON.name, Zone::Battlefield);
    let source = g.give(them, PLAIN.name, Zone::Battlefield);
    let other = g.give(them, PLAIN.name, Zone::Battlefield);
    activates(&mut g, beacon);
    g.pass_both();
    g.pick_object(source);
    deal(&mut g, other, Recipient::Player(me), 1, false);
    let to_beacon = Recipient::Permanent(g.s.object_ref(beacon));
    deal(&mut g, source, to_beacon, 1, false);
    assert_eq!(
        (g.s.player(me).life(), g.s.object(beacon).damage()),
        (19, 1)
    );
    deal(&mut g, source, Recipient::Player(me), 7, true);
    assert_eq!(
        (g.s.player(me).life(), g.s.object(beacon).damage()),
        (19, 8)
    );
    deal(&mut g, source, Recipient::Player(me), 2, true);
    assert_eq!(
        (g.s.player(me).life(), g.s.object(beacon).damage()),
        (17, 8)
    );
}

/// See CR 614.9: with the creature gone, the effect does nothing.
#[test]
fn a_creature_that_left_is_dealt_no_damage_for_you() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let beacon = g.give(me, BEACON.name, Zone::Battlefield);
    let source = g.give(them, PLAIN.name, Zone::Battlefield);
    activates(&mut g, beacon);
    g.pass_both();
    g.pick_object(source);
    (g.s.move_object(&mut Sink::off(), beacon, Zone::Graveyard, Place::Top)).unwrap();
    deal(&mut g, source, Recipient::Player(me), 2, false);
    assert_eq!(g.s.player(me).life(), 18);
}

/// Only its combat damage is, whatever it would be dealt to, and only once.
#[test]
fn the_combat_damage_of_a_creature_is_dealt_to_its_controller_once() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let clumsy = g.give(me, CLUMSY.name, Zone::Battlefield);
    let blocker = g.give(them, PLAIN.name, Zone::Battlefield);
    activates(&mut g, clumsy);
    g.pass_both();
    deal(&mut g, clumsy, Recipient::Player(them), 1, false);
    deal(&mut g, blocker, Recipient::Player(them), 1, true);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (20, 18));
    let to_blocker = Recipient::Permanent(g.s.object_ref(blocker));
    deal(&mut g, clumsy, to_blocker, 2, true);
    assert_eq!(
        (g.s.player(me).life(), g.s.object(blocker).damage()),
        (18, 0)
    );
    deal(&mut g, clumsy, to_blocker, 2, true);
    assert_eq!(
        (g.s.player(me).life(), g.s.object(blocker).damage()),
        (18, 2)
    );
}

/// See CR 616.1. The player chooses which of the three takes the damage, and that one takes all of it.
#[test]
fn one_of_three_enchantments_takes_all_the_damage() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bubbles = [(); 3].map(|()| g.give(me, BUBBLE.name, Zone::Battlefield));
    let quake = g.give(me, QUAKE.name, Zone::Hand);
    g.pick(cast(quake));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick(Opt::Object(bubbles[2]));
    let on = |g: &Game, slot| g.s.counters_of(slot, CounterKind::Depletion);
    assert_eq!(bubbles.map(|slot| on(&g, slot)), [0, 0, 2]);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (20, 18));
}

/// However much life would be gained, none is, so no order is asked for. Losing that much life
/// instead is something else to choose (see CR 616.1).
#[test]
fn no_life_is_gained_unless_another_effect_is_chosen_first() {
    let mut g = game();
    let me = g.me;
    let vortex = g.give(me, VORTEX.name, Zone::Battlefield);
    g.give(me, DOUBLER.name, Zone::Battlefield);
    let gain = g.give(me, GAIN.name, Zone::Hand);
    g.pick(cast(gain));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.player(me).life(), 20);

    g.give(me, REMEDY.name, Zone::Battlefield);
    let gain = g.give(me, GAIN.name, Zone::Hand);
    g.pick(cast(gain));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick(Opt::Object(vortex));
    assert_eq!(g.s.player(me).life(), 20);
}

/// See CR 614.9: with the target gone the creature is dealt the damage, and the redirection waits
/// for later damage.
#[test]
fn damage_to_one_creature_alone_is_redirected_while_the_target_can_be_dealt_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let thicket = g.give(me, THICKET.name, Zone::Battlefield);
    let target = g.give(them, PLAIN.name, Zone::Battlefield);
    let source = g.give(them, PLAIN.name, Zone::Battlefield);
    activates(&mut g, thicket);
    g.pick(Opt::Object(target));
    g.pass_both();
    let to_thicket = Recipient::Permanent(g.s.object_ref(thicket));
    deal(&mut g, source, Recipient::Player(me), 2, false);
    deal(&mut g, source, to_thicket, 3, false);
    assert_eq!(g.s.player(me).life(), 18);
    assert_eq!(
        (g.s.object(thicket).damage(), g.s.object(target).damage()),
        (0, 3)
    );

    activates(&mut g, thicket);
    g.pick(Opt::Object(target));
    g.pass_both();
    (g.s.move_object(&mut Sink::off(), target, Zone::Graveyard, Place::Top)).unwrap();
    deal(&mut g, source, to_thicket, 1, false);
    assert_eq!(g.s.object(thicket).damage(), 1);
    assert!(g.s.has_damage_effects(), "nothing of it was used up");
}

/// See CR 614.9 and CR 615.12: damage that can't be dealt instead to another stays on the creature.
#[test]
fn unstoppable_damage_to_a_creature_is_not_redirected() {
    let mut g = game();
    let me = g.me;
    let mirror = g.give(me, MIRROR.name, Zone::Battlefield);
    let target = g.give(g.them, PLAIN.name, Zone::Battlefield);
    activates(&mut g, mirror);
    g.pick(Opt::Object(target));
    g.pass_both();
    let burst = g.give(me, BURST.name, Zone::Hand);
    g.pick(cast(burst));
    g.pick(Opt::Object(mirror));
    g.pass_both();
    assert_eq!(
        (g.s.object(mirror).damage(), g.s.object(target).damage()),
        (3, 0)
    );
}
