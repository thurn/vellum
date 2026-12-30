//! "Copy that spell for each other permanent or player the spell could target. Each copy targets a
//! different one of those permanents and players." ([CR 707.10d]), said of a target spell
//! ([`StackEffect::CopyForEachPermanentOrPlayer`]), on test-only cards.
//!
//! [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d

use vellum_card::SpecIx;
use vellum_card::prelude::*;
use vellum_kernel::Number as _;

use super::LAND;
use super::cast::{Game, cast};
use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone as In;
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Scratch, apply,
};

const PERMANENT_OR_PLAYER: Recipients = Recipients::Both(each_player(), permanents(Filter::Any));

const fn instant(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(abilities)
}

static RADIATE: CardDef = card(
    "Test Radiate",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                instant_or_sorcery(),
                Filter::Targets {
                    what: &PERMANENT_OR_PLAYER,
                    only: true,
                },
            ]),
        ))
        .effect(&Effect::OnStack(
            StackEffect::CopyForEachPermanentOrPlayer(target()),
        ))])],
);

/// "Test Shock deals 1 damage to any target."
static SHOCK: CardDef = card(
    "Test Shock",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Fixed(1),
        })])],
);

const PUT_ONE: Effect = add_counters(target(), CounterKind::PlusOne, 1);

/// "Put a +1/+1 counter on target creature."
static GROWTH: CardDef = card(
    "Test Growth",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&PUT_ONE)])],
);

/// "Put a +1/+1 counter on target creature you control."
static OWN_GROWTH: CardDef = card(
    "Test Own Growth",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
        .effect(&PUT_ONE)])],
);

/// "Put a +1/+1 counter on target creature. Put a +1/+1 counter on target creature."
static TWIN_GROWTH: CardDef = card(
    "Test Twin Growth",
    &[instant(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
        .effect(&sequence(&[
            PUT_ONE,
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])],
);

const fn bear(keywords: Keywords) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .keywords(keywords)
        .power_toughness(2, 4)
}

static BEAR: CardDef = card("Test Bear", &[bear(Keywords::NONE)]);
static HEXPROOF: CardDef = card("Test Hexproof Bear", &[bear(Keywords::HEXPROOF)]);

/// Radiate that takes an ability too: "target spell or ability that targets only a single
/// permanent or player".
static ECHO: CardDef = card(
    "Test Echo",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrAbility,
            Filter::Targets {
                what: &PERMANENT_OR_PLAYER,
                only: true,
            },
        ))
        .effect(&Effect::OnStack(
            StackEffect::CopyForEachPermanentOrPlayer(target()),
        ))])],
);

/// "{0}: This creature deals 1 damage to any target."
static PINGER: CardDef = card(
    "Test Pinger",
    &[
        bear(Keywords::NONE).abilities(&[Ability::activated(Cost::mana(mana("{0}")))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Fixed(1),
            })]),
    ],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &RADIATE,
    &SHOCK,
    &GROWTH,
    &OWN_GROWTH,
    &TWIN_GROWTH,
    &BEAR,
    &HEXPROOF,
    &ECHO,
    &PINGER,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, RADIATE.name),
    (2, SHOCK.name),
    (2, GROWTH.name),
    (2, OWN_GROWTH.name),
    (2, TWIN_GROWTH.name),
    (4, BEAR.name),
    (4, HEXPROOF.name),
    (2, ECHO.name),
    (2, PINGER.name),
];

/// A game with a Bear of each player's and a land of the active player's.
fn game() -> (Game, [Slot; 2]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, LAND.name, In::Battlefield);
    let bears = [me, them].map(|player| g.give(player, BEAR.name, In::Battlefield));
    (g, bears)
}

/// `player` casts `name` at each of `aims` in turn, in their main phase.
fn cast_at(g: &mut Game, player: Seat, name: &str, aims: &[Opt]) {
    g.main(player);
    let spell = g.give(player, name, In::Hand);
    g.pick(cast(spell));
    for &aim in aims {
        // A target that can't be a player is offered as an object.
        match aim {
            Opt::Object(slot) => g.pick_object(slot),
            aim => g.pick(aim),
        }
    }
    assert_eq!(g.s.stack().len(), 1);
}

/// `player`, who has priority now, casts the Radiate at the only spell and it resolves up to its
/// first question.
fn radiate(g: &mut Game, player: Seat) {
    let radiate = g.give(player, RADIATE.name, In::Hand);
    g.pick(cast(radiate));
    assert_eq!(g.s.stack().len(), 2, "the only spell is the only target");
    g.pass_both();
}

/// Lets everything resolve, in the first order offered.
fn resolve(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority || !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
}

fn counters(g: &Game, slots: &[Slot]) -> Vec<u8> {
    (slots.iter())
        .map(|&slot| g.s.counters_of(slot, CounterKind::PlusOne))
        .collect()
}

fn life(g: &Game) -> [i64; 2] {
    [g.me, g.them].map(|player| g.s.player(player).life().to_i64())
}

#[test]
fn each_other_permanent_and_player_gets_one_copy() {
    let (mut g, bears) = game();
    let (me, them) = (g.me, g.them);
    cast_at(&mut g, me, SHOCK.name, &[Opt::Player(them)]);
    radiate(&mut g, me);
    // The two Bears and the caster are left to aim at: not the land, nor the player targeted.
    let asked = g.current();
    assert_eq!((asked.kind, asked.len()), (DecisionKind::ChooseObject, 3));
    resolve(&mut g);
    assert_eq!(life(&g), [19, 19]);
    assert_eq!(bears.map(|bear| g.s.object(bear).damage().to_i64()), [1, 1]);
}

/// The first one picked is the target of the copy that goes on the stack first.
#[test]
fn the_controller_orders_copies_for_players_among_those_for_permanents() {
    let (mut g, bears) = game();
    let (me, them) = (g.me, g.them);
    cast_at(&mut g, me, SHOCK.name, &[Opt::Player(them)]);
    radiate(&mut g, me);
    g.pick(Opt::Object(bears[1]));
    g.pick(Opt::Player(me));
    let aims: Vec<_> = (g.s.stack().iter())
        .map(|entry| entry.targets.as_slice()[0])
        .map(|target| {
            (
                target.as_player(),
                target.as_object().map(|object| object.slot),
            )
        })
        .collect();
    assert_eq!(
        aims,
        [
            (Some(them), None),
            (None, Some(bears[1])),
            (Some(me), None),
            (None, Some(bears[0])),
        ]
    );
}

#[test]
fn a_spell_that_targets_creatures_is_not_copied_for_players() {
    let (mut g, bears) = game();
    let me = g.me;
    cast_at(&mut g, me, GROWTH.name, &[Opt::Object(bears[0])]);
    radiate(&mut g, me);
    assert_eq!(g.s.stack().len(), 2, "one copy above the spell");
    resolve(&mut g);
    assert_eq!(counters(&g, &bears), [1, 1]);
}

/// The copies are the Radiate controller's: one gets none for a creature that only the spell's own
/// controller could target, nor for one that only they could.
#[test]
fn a_copy_needs_a_target_that_both_the_spell_and_the_copy_could_have() {
    let (mut g, bears) = game();
    let (me, them) = (g.me, g.them);
    let [mine, theirs, also_theirs] =
        [me, them, them].map(|player| g.give(player, HEXPROOF.name, In::Battlefield));
    cast_at(&mut g, them, GROWTH.name, &[Opt::Object(theirs)]);
    g.choose(Choice(0));
    radiate(&mut g, me);
    assert!(
        g.s.stack()
            .iter()
            .skip(1)
            .all(|entry| entry.controller() == me)
    );
    resolve(&mut g);
    assert_eq!(counters(&g, &bears), [1, 1]);
    assert_eq!(counters(&g, &[mine, theirs, also_theirs]), [0, 1, 0]);
}

#[test]
fn a_spell_for_its_controllers_creatures_gets_no_copy_from_an_opponent() {
    let (mut g, bears) = game();
    let (me, them) = (g.me, g.them);
    let second = g.give(them, HEXPROOF.name, In::Battlefield);
    cast_at(&mut g, them, OWN_GROWTH.name, &[Opt::Object(second)]);
    g.choose(Choice(0));
    radiate(&mut g, me);
    assert_eq!(g.s.stack().len(), 1);
    resolve(&mut g);
    assert_eq!(counters(&g, &bears), [0, 0]);
}

#[test]
fn a_spell_with_two_targets_that_are_one_creature_is_copied_with_both() {
    let (mut g, bears) = game();
    let me = g.me;
    cast_at(&mut g, me, TWIN_GROWTH.name, &[Opt::Object(bears[0]); 2]);
    radiate(&mut g, me);
    resolve(&mut g);
    assert_eq!(counters(&g, &bears), [2, 2]);
}

#[test]
fn a_spell_with_two_different_targets_is_no_target() {
    let (mut g, bears) = game();
    let me = g.me;
    cast_at(&mut g, me, TWIN_GROWTH.name, &bears.map(Opt::Object));
    let radiate = g.give(me, RADIATE.name, In::Hand);
    assert!(!g.offers_cast(radiate));
}

/// A target that has left is ignored (see CR 115.9b), so the spell no longer targets a single
/// permanent, and there are no copies of it.
#[test]
fn a_spell_whose_target_has_left_is_no_longer_a_target() {
    let (mut g, bears) = game();
    let me = g.me;
    let third = g.give(me, BEAR.name, In::Battlefield);
    cast_at(&mut g, me, GROWTH.name, &[Opt::Object(bears[0])]);
    let radiate = g.give(me, RADIATE.name, In::Hand);
    g.pick(cast(radiate));
    (g.s.move_object(&mut Sink::off(), bears[0], In::Graveyard, Place::Top)).unwrap();
    g.pass_both();
    resolve(&mut g);
    assert_eq!(counters(&g, &[bears[1], third]), [0, 0]);
}

/// In a stack of three like tokens each one but the spell's target gets a copy.
#[test]
fn each_other_token_of_a_stack_gets_a_copy() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let bears = put_token_stack_on_battlefield(&t, &mut s, me, &BEAR, 3);
    let mut to_cast = [GROWTH.name, RADIATE.name].map(|name| {
        let slot = *(s.library(me).iter())
            .find(|&&slot| s.definition_name(&t, slot) == name)
            .expect("the spell in the library");
        (s.move_object(&mut Sink::off(), slot, In::Hand, Place::Top)).unwrap();
        slot
    });
    to_cast.reverse();
    let mut to_cast = to_cast.to_vec();
    let mut x = Scratch::new();
    // Growth, then Radiate over it, and then everything resolves.
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if to_cast.is_empty() && d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let options = || (0..d.len()).map(|i| d.candidates.option(Choice::at(i)));
        let next = to_cast.last().copied();
        let casts = |opt| matches!(opt, Some(Opt::Cast { slot, .. }) if Some(slot) == next);
        let choice = if d.kind == DecisionKind::Priority && options().any(casts) {
            to_cast.pop();
            options().position(casts)
        } else {
            options().position(|opt| opt == Some(Opt::Object(bears)) || opt == Some(Opt::Pass))
        };
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            Choice::at(choice.unwrap_or(0)),
        );
    }
    let grown: u64 = (s.battlefield().iter())
        .filter(|&&slot| s.definition_name(&t, slot) == BEAR.name)
        .filter(|&&slot| s.derived(slot).power.to_i64() == 3)
        .map(|&slot| s.multiplicity(slot))
        .sum();
    assert_eq!(grown, 3);
}

#[test]
fn an_ability_is_copied_for_each_other_permanent_and_player() {
    let (mut g, bears) = game();
    let (me, them) = (g.me, g.them);
    let pinger = g.give(me, PINGER.name, In::Battlefield);
    g.main(me);
    let ping = Opt::Activate {
        slot: pinger,
        ability: vellum_card::ObjectAbility::own(0),
    };
    g.pick(ping);
    g.pick(Opt::Player(them));
    let echo = g.give(me, ECHO.name, In::Hand);
    g.pick(cast(echo));
    g.pass_both();
    resolve(&mut g);
    // The ping and one copy each for its controller, both Bears and the Pinger itself.
    assert_eq!(life(&g), [19, 19]);
    assert_eq!(bears.map(|bear| g.s.object(bear).damage().to_i64()), [1, 1]);
    assert_eq!(g.s.object(pinger).damage().to_i64(), 1);
}

/// The ability's source has left, so it gets no copy, and neither does an opponent's creature
/// with hexproof, which is no legal target for a copy.
#[test]
fn an_ability_whose_source_has_left_is_copied_only_for_legal_targets() {
    let (mut g, bears) = game();
    let (me, them) = (g.me, g.them);
    let hexproof = g.give(them, HEXPROOF.name, In::Battlefield);
    let pinger = g.give(me, PINGER.name, In::Battlefield);
    g.main(me);
    g.pick(Opt::Activate {
        slot: pinger,
        ability: vellum_card::ObjectAbility::own(0),
    });
    g.pick(Opt::Player(them));
    let echo = g.give(me, ECHO.name, In::Hand);
    g.pick(cast(echo));
    (g.s.move_object(&mut Sink::off(), pinger, In::Graveyard, Place::Top)).unwrap();
    g.pass_both();
    resolve(&mut g);
    assert_eq!(life(&g), [19, 19]);
    assert_eq!(bears.map(|bear| g.s.object(bear).damage().to_i64()), [1, 1]);
    assert_eq!(g.s.object(hexproof).damage().to_i64(), 0);
}
