//! "Whenever ~ deals 4 or more damage" counts all the damage its source deals at one time, "a
//! creature with the greatest power among creatures that player controls dies" reads the
//! creatures as they last existed on the battlefield (CR 603.10a), "deals 6 or more damage to an
//! opponent" counts what one source deals that player at one time, and "all damage that would be
//! dealt to you is dealt to enchanted creature instead" (CR 614.9) moves combat damage.

mod by_source;

use vellum_card::effect::build::{gain_life, if_then, permanents, sequence, you};
use vellum_card::{
    Amount, Condition, DamageMatch, Dealing, Recipients, Regeneration, Replacement, Stat,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, CardDef, Effect, Face, Keywords, Objects, Players, Subject, Trigger, TriggerEvent,
    Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Step, TurnStep, next,
};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

const fn creature(
    name: &'static str,
    power: i8,
    toughness: i8,
    abilities: &'static [Ability],
) -> Face {
    Face {
        name,
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        keywords: Keywords::NONE,
        abilities,
        ..Face::EMPTY
    }
}

/// "Whenever this creature deals 4 or more damage, you gain 10 life."
static BRUISER: CardDef = vellum_card::definition::card(
    "Test Bruiser",
    &[creature(
        "Test Bruiser",
        4,
        9,
        &[
            Ability::triggered(&const { Trigger::deals_at_least(Subject::This, 4) })
                .effect(&gain_life(you(), 10)),
        ],
    )],
);
/// As the Bruiser, with 3 power.
static SCRAPPER: CardDef = vellum_card::definition::card(
    "Test Scrapper",
    &[creature(
        "Test Scrapper",
        3,
        9,
        &[
            Ability::triggered(&const { Trigger::deals_at_least(Subject::This, 4) })
                .effect(&gain_life(you(), 10)),
        ],
    )],
);
/// "Whenever a creature an opponent controls with the greatest power among creatures that player
/// controls dies, you gain 10 life."
static HUNTER: CardDef = vellum_card::definition::card(
    "Test Hunter",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Dies,
                    Subject::A(Filter::All(&[
                        CREATURE,
                        Filter::Whose(&Players::EachOpponent),
                        Filter::GreatestOfController(Stat::Power, Types::CREATURE),
                    ])),
                )
            },
        )
        .effect(&gain_life(you(), 10))])],
);
/// "Destroy all creatures."
static WRATH: CardDef = vellum_card::definition::card(
    "Test Wrath",
    &[Face {
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&Effect::Destroy {
            objects: permanents(CREATURE),
            regeneration: Regeneration::Allowed,
        })],
        ..Face::EMPTY
    }],
);
/// A free instant, whose holder is asked at every priority, so that [`combat`] stops in the
/// postcombat main phase.
static TRICK: CardDef = vellum_card::definition::card(
    "Test Trick",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);
/// "All damage that would be dealt to you is dealt to this creature instead."
static GUARD: CardDef = vellum_card::definition::card(
    "Test Guard",
    &[creature(
        "Test Guard",
        0,
        9,
        &[Ability::replacing(&Replacement::redirects_damage(
            Players::You,
            Objects::This,
        ))],
    )],
);
/// "Prevent all damage that would be dealt to you."
static CHASM: CardDef = vellum_card::definition::card(
    "Test Chasm",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::prevents_damage_to(
            Players::You,
        ))])],
);
/// Damage "that would be dealt to you and other permanents you control".
static YOURS: DamageMatch = DamageMatch {
    to: Some(Recipients::Both(
        Players::You,
        Objects::Other(&permanents(Filter::Whose(&Players::You))),
    )),
    ..DamageMatch::ANY
};
/// "Damage isn't removed from this creature during cleanup steps. All damage that would be dealt
/// to you and other permanents you control is dealt to this creature instead. Whenever this
/// creature is dealt damage, you gain 1 life."
static TURTLE: CardDef = vellum_card::definition::card(
    "Test Turtle",
    &[creature(
        "Test Turtle",
        0,
        30,
        &[
            Ability::rule_change(&vellum_card::prelude::KEEPS_DAMAGE),
            Ability::replacing(&Replacement::redirects_damage_matching(
                &YOURS,
                Objects::This,
            )),
            Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&gain_life(you(), 1)),
        ],
    )],
);
/// "Trample. Whenever this creature deals damage, you gain 1 life."
static TRAMPLER: CardDef = vellum_card::definition::card(
    "Test Trampler",
    &[Face {
        keywords: Keywords::TRAMPLE,
        ..creature(
            "Test Trampler",
            6,
            6,
            &[Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&gain_life(you(), 1))],
        )
    }],
);
/// "This deals 2 damage to each creature and each player."
static SWEEP: CardDef = vellum_card::definition::card(
    "Test Sweep",
    &[Face {
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(Players::EachPlayer, permanents(CREATURE)),
            amount: Amount::Fixed(2),
        })],
        ..Face::EMPTY
    }],
);
/// "This deals 2 damage to each opponent. If a player is dealt damage this way, you gain 5 life."
static SCORCH: CardDef = vellum_card::definition::card(
    "Test Scorch",
    &[Face {
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(Players::EachOpponent),
                amount: Amount::Fixed(2),
            },
            if_then(Condition::Did, &gain_life(you(), 5)),
        ]))],
        ..Face::EMPTY
    }],
);
/// "Whenever this creature deals damage to one or more creatures, you gain 5 life", and "{0}: This
/// creature deals 1 damage to each other creature and each player."
static PATROL: CardDef =
    vellum_card::definition::card(
        "Test Patrol",
        &[creature(
            "Test Patrol",
            3,
            9,
            &[
                Ability::triggered(
                    &const {
                        Trigger::deals_damage_to_one_or_more(Subject::This, Dealing::Any, &CREATURE)
                    },
                )
                .effect(&gain_life(you(), 5)),
                Ability::activated(vellum_card::Cost::mana(vellum_card::prelude::mana("{0}")))
                    .effect(&Effect::DealDamage {
                        to: Recipients::Both(
                            Players::EachPlayer,
                            Objects::Other(&permanents(CREATURE)),
                        ),
                        amount: Amount::Fixed(1),
                    }),
            ],
        )],
    );
/// "Whenever this creature deals 6 or more damage to an opponent, you gain 5 life."
static CALAMITY: Ability = Ability::triggered(
    &const { Trigger::deals_at_least_to_player(Subject::This, 6).whose(Players::EachOpponent) },
)
.effect(&gain_life(you(), 5));
static GREATER: CardDef = vellum_card::definition::card(
    "Test Greater Calamity",
    &[creature("Test Greater Calamity", 6, 6, &[CALAMITY])],
);
static LESSER: CardDef = vellum_card::definition::card(
    "Test Lesser Calamity",
    &[creature("Test Lesser Calamity", 5, 5, &[CALAMITY])],
);
static TWICE: CardDef = vellum_card::definition::card(
    "Test Double Calamity",
    &[Face {
        keywords: Keywords::DOUBLE_STRIKE,
        ..creature("Test Double Calamity", 3, 3, &[CALAMITY])
    }],
);
static TRAMPLING: CardDef = vellum_card::definition::card(
    "Test Trampling Calamity",
    &[Face {
        keywords: Keywords::TRAMPLE,
        ..creature("Test Trampling Calamity", 9, 9, &[CALAMITY])
    }],
);
/// Absorbs 4 of the trampling creature's 9 damage.
static CLIFF: CardDef =
    vellum_card::definition::card("Test Cliff", &[creature("Test Cliff", 0, 4, &[])]);
/// "Whenever this creature deals 4 or more damage to a player, you gain 5 life", "{0}: This creature
/// deals 3 damage to each player" and "{0}: This creature deals 4 damage to each player".
static SPLASHER: CardDef = vellum_card::definition::card(
    "Test Splasher",
    &[creature(
        "Test Splasher",
        1,
        1,
        &[
            Ability::triggered(&const { Trigger::deals_at_least_to_player(Subject::This, 4) })
                .effect(&gain_life(you(), 5)),
            splash(3),
            splash(4),
        ],
    )],
);

/// "{0}: This creature deals `amount` damage to each player."
const fn splash(amount: u8) -> Ability {
    let cost = vellum_card::Cost::mana(vellum_card::prelude::mana("{0}"));
    Ability::activated(cost).effect(if amount == 3 {
        &Effect::DealDamage {
            to: Recipients::Players(Players::EachPlayer),
            amount: Amount::Fixed(3),
        }
    } else {
        &Effect::DealDamage {
            to: Recipients::Players(Players::EachPlayer),
            amount: Amount::Fixed(4),
        }
    })
}
/// "If a source would deal damage to a permanent or player, it deals double that damage instead."
static FURNACE: CardDef = vellum_card::definition::card(
    "Test Furnace",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::multiplies_damage(2))])],
);
/// "This deals X damage divided as you choose among any number of target creatures, where X is the
/// greatest amount of damage dealt by a source to a permanent or player this turn."
static ECHO: CardDef = vellum_card::definition::card(
    "Test Echo",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&vellum_card::TargetSpec::creature().range(0, u8::MAX))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(Objects::Target(vellum_card::SpecIx::new(0))),
                amount: Amount::Divided {
                    spec: vellum_card::SpecIx::new(0),
                    total: vellum_card::DividedTotal::Of(&Amount::GreatestDamageThisTurn),
                },
            })],
        ..Face::EMPTY
    }],
);
static BEAR: CardDef =
    vellum_card::definition::card("Test Bear", &[creature("Test Bear", 2, 2, &[])]);
static WALL: CardDef =
    vellum_card::definition::card("Test Wall", &[creature("Test Wall", 1, 2, &[])]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BRUISER, &SCRAPPER, &HUNTER, &WRATH, &GUARD, &BEAR, &WALL, &TRICK, &CHASM, &TURTLE,
    &TRAMPLER, &SWEEP, &SCORCH, &PATROL, &GREATER, &LESSER, &TWICE, &TRAMPLING, &CLIFF, &SPLASHER,
    &FURNACE, &ECHO,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (1, BRUISER.name),
    (1, SCRAPPER.name),
    (1, HUNTER.name),
    (1, WRATH.name),
    (1, GUARD.name),
    (3, BEAR.name),
    (3, WALL.name),
    (1, TRICK.name),
    (1, CHASM.name),
    (2, TURTLE.name),
    (1, TRAMPLER.name),
    (1, SWEEP.name),
    (1, SCORCH.name),
    (1, PATROL.name),
    (1, GREATER.name),
    (1, LESSER.name),
    (1, TWICE.name),
    (1, TRAMPLING.name),
    (1, CLIFF.name),
    (1, SPLASHER.name),
    (1, FURNACE.name),
    (1, ECHO.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Plays this turn's combat to the postcombat main phase: everything attacks, `blockers` blocks
/// are declared, and damage is divided by taking `division` in turn, the choices of a
/// [`DecisionKind::DamageDivision`].
fn combat(g: &mut Game, blockers: usize) {
    g.give(g.me, TRICK.name, Zone::Hand);
    let mut left = blockers;
    loop {
        let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
            return;
        };
        if g.s.turn().step() == TurnStep::PostcombatMain
            && g.s.stack().is_empty()
            && g.s.triggers().is_empty()
        {
            return;
        }
        let first = |wanted: fn(Opt) -> bool| {
            (0..d.len() as u16)
                .map(Choice)
                .find(|&c| d.candidates.option(c).is_some_and(wanted))
        };
        match d.kind {
            DecisionKind::Attacker => match first(|o| matches!(o, Opt::Attack { .. })) {
                Some(c) => g.choose(c),
                None => g.pick(Opt::Done),
            },
            DecisionKind::Blocker if left > 0 => {
                left -= 1;
                let c = first(|o| matches!(o, Opt::Block(_))).expect("a blocker");
                g.choose(c);
            }
            DecisionKind::Blocker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
}

/// "To one or more creatures" is once for each time the source deals damage, whatever else it
/// damages, and never for damage to a player alone.
#[test]
fn damage_to_several_creatures_at_once_is_one_time() {
    for (blockers, life) in [(0, 20), (1, 25), (2, 25)] {
        let mut g = game();
        on_battlefield(&mut g, true, PATROL.name);
        on_battlefield(&mut g, false, WALL.name);
        on_battlefield(&mut g, false, WALL.name);
        combat(&mut g, blockers);
        assert_eq!(g.s.player(g.me).life(), life, "{blockers} blockers");
    }
}

/// Noncombat damage to two creatures and both players is one time, and a second activation is
/// another.
#[test]
fn each_time_noncombat_damage_reaches_creatures_counts() {
    let mut g = game();
    let patrol = on_battlefield(&mut g, true, PATROL.name);
    on_battlefield(&mut g, false, WALL.name);
    on_battlefield(&mut g, false, BEAR.name);
    for life in [24, 28] {
        g.pick(Opt::Activate {
            slot: patrol,
            ability: crate::facade::card::ObjectAbility::own(1),
        });
        for _ in 0..12 {
            if g.current().kind != DecisionKind::Priority
                || (g.s.stack().is_empty() && g.s.triggers().is_empty())
            {
                break;
            }
            g.pick(Opt::Pass);
        }
        assert_eq!(g.s.player(g.me).life(), life);
    }
}

fn on_battlefield(g: &mut Game, mine: bool, name: &str) -> Slot {
    let player = if mine { g.me } else { g.them };
    g.give(player, name, Zone::Battlefield)
}

#[test]
fn damage_split_between_two_blockers_counts_together() {
    let mut g = game();
    on_battlefield(&mut g, true, BRUISER.name);
    on_battlefield(&mut g, false, WALL.name);
    on_battlefield(&mut g, false, WALL.name);
    combat(&mut g, 2);
    assert_eq!(g.s.player(g.me).life(), 30);
}

#[test]
fn less_damage_than_the_number_triggers_nothing() {
    let mut g = game();
    on_battlefield(&mut g, true, SCRAPPER.name);
    combat(&mut g, 0);
    assert_eq!(g.s.player(g.them).life(), 17);
    assert_eq!(g.s.player(g.me).life(), 20);
}

/// The oracles compare each creature with those still on the battlefield as it dies, so they
/// would count the Wall too.
#[test]
fn a_lesser_creature_dying_with_the_greatest_does_not_count() {
    let mut g = game();
    on_battlefield(&mut g, true, HUNTER.name);
    for name in [BEAR.name, BEAR.name, WALL.name] {
        on_battlefield(&mut g, false, name);
    }
    let wrath = g.give(g.me, WRATH.name, Zone::Hand);
    g.pick(cast(wrath));
    for _ in 0..8 {
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            break;
        }
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
    assert_eq!(g.s.player(g.me).life(), 40);
}

#[test]
fn combat_damage_to_the_player_is_dealt_to_the_creature() {
    let mut g = game();
    on_battlefield(&mut g, true, BEAR.name);
    on_battlefield(&mut g, true, BEAR.name);
    let guard = on_battlefield(&mut g, false, GUARD.name);
    combat(&mut g, 0);
    assert_eq!(g.s.player(g.them).life(), 20);
    assert_eq!(
        vellum_kernel::UnsignedNumber::to_u64(g.s.object(guard).damage()),
        4
    );
}

/// "The affected object's controller ... or the affected player chooses one to apply" (see
/// CR 616.1): redirected first, damage that would be prevented is dealt to the creature.
#[test]
fn the_player_chooses_between_preventing_and_redirecting() {
    for redirects in [false, true] {
        let mut g = game();
        on_battlefield(&mut g, true, BEAR.name);
        let guard = on_battlefield(&mut g, false, GUARD.name);
        let chasm = on_battlefield(&mut g, false, CHASM.name);
        g.give(g.me, TRICK.name, Zone::Hand);
        let mut asked = false;
        for _ in 0..60 {
            let d = g.current();
            if g.s.turn().step() == TurnStep::PostcombatMain {
                break;
            }
            match d.kind {
                DecisionKind::ChooseObject => {
                    asked = true;
                    g.pick(Opt::Object(if redirects { guard } else { chasm }));
                }
                DecisionKind::Attacker if d.len() > 1 => {
                    let attack = (0..d.len() as u16)
                        .map(Choice)
                        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Attack { .. })));
                    match attack {
                        Some(c) => g.choose(c),
                        None => g.pick(Opt::Done),
                    }
                }
                DecisionKind::Blocker => g.pick(Opt::Done),
                _ => g.choose(Choice(0)),
            }
        }
        assert!(asked);
        assert_eq!(g.s.player(g.them).life(), 20);
        let dealt = vellum_kernel::UnsignedNumber::to_u64(g.s.object(guard).damage());
        assert_eq!(dealt, if redirects { 2 } else { 0 });
    }
}

fn marked(g: &Game, slot: Slot) -> u64 {
    vellum_kernel::UnsignedNumber::to_u64(g.s.object(slot).damage())
}

/// Casts the sorcery `name` and passes until the main phase ends: `decide` runs the state-based
/// actions and puts triggers on the stack.
fn resolve(g: &mut Game, name: &str) {
    let sorcery = g.give(g.me, name, Zone::Hand);
    g.pick(cast(sorcery));
    for _ in 0..12 {
        g.decide();
        if g.s.turn().step() != TurnStep::PrecombatMain {
            return;
        }
        // Passes priority.
        g.choose(Choice(0));
    }
    panic!("the main phase did not end");
}

/// One spell deals 2 damage each to you, the Turtle and two Bears: the Turtle is dealt 8 damage
/// at one time, which triggers it once.
#[test]
fn one_sources_damage_to_several_is_dealt_to_the_turtle_as_one_amount() {
    let mut g = game();
    let turtle = on_battlefield(&mut g, true, TURTLE.name);
    let bears = [BEAR.name; 2].map(|name| on_battlefield(&mut g, true, name));
    let theirs = on_battlefield(&mut g, false, BEAR.name);
    resolve(&mut g, SWEEP.name);
    assert_eq!(marked(&g, turtle), 8);
    for bear in bears {
        assert!(g.s.object(bear).on_battlefield());
    }
    assert!(!g.s.object(theirs).on_battlefield());
    assert_eq!(g.s.player(g.me).life(), 21);
    assert_eq!(g.s.player(g.them).life(), 18);
}

/// A trampling attacker's damage to its blocker and to the player is one amount to the Turtle, so
/// its own trigger on dealing damage triggers once too.
#[test]
fn trample_damage_to_the_turtle_is_one_amount() {
    let mut g = game();
    on_battlefield(&mut g, true, TRAMPLER.name);
    let wall = on_battlefield(&mut g, false, WALL.name);
    let turtle = on_battlefield(&mut g, false, TURTLE.name);
    combat(&mut g, 1);
    assert_eq!(marked(&g, turtle), 6);
    assert!(g.s.object(wall).on_battlefield());
    assert_eq!(g.s.player(g.me).life(), 21);
    assert_eq!(g.s.player(g.them).life(), 21);
}

/// With two Turtles, each applies once to the same damage (see CR 614.5), and the one the player
/// applies last is dealt it.
#[test]
fn the_player_orders_two_redirections() {
    for first in [0, 1] {
        let mut g = game();
        on_battlefield(&mut g, true, BEAR.name);
        let turtles = [TURTLE.name; 2].map(|name| on_battlefield(&mut g, false, name));
        g.give(g.me, TRICK.name, Zone::Hand);
        for _ in 0..60 {
            let d = g.current();
            if g.s.turn().step() == TurnStep::PostcombatMain {
                break;
            }
            match d.kind {
                DecisionKind::ChooseObject => g.pick(Opt::Object(turtles[first])),
                DecisionKind::Attacker if d.len() > 1 => {
                    let attack = (0..d.len() as u16)
                        .map(Choice)
                        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Attack { .. })));
                    match attack {
                        Some(c) => g.choose(c),
                        None => g.pick(Opt::Done),
                    }
                }
                DecisionKind::Blocker => g.pick(Opt::Done),
                _ => g.choose(Choice(0)),
            }
        }
        assert_eq!(g.s.player(g.them).life(), 21);
        assert_eq!(marked(&g, turtles[first]), 0);
        assert_eq!(marked(&g, turtles[1 - first]), 2);
    }
}

/// Damage a creature is dealt instead of a player is not dealt to a player.
#[test]
fn a_player_whose_damage_is_redirected_is_not_dealt_damage_this_way() {
    for redirects in [false, true] {
        let mut g = game();
        if redirects {
            on_battlefield(&mut g, false, GUARD.name);
        }
        resolve(&mut g, SCORCH.name);
        let (mine, theirs) = if redirects { (20, 20) } else { (25, 18) };
        assert_eq!(g.s.player(g.me).life(), mine);
        assert_eq!(g.s.player(g.them).life(), theirs);
    }
}

/// "6 or more damage to an opponent" counts what one combat damage step deals to the player: not 5,
/// not 3 in each of two steps, not what a blocker takes, and not what is prevented or dealt to a
/// creature instead. A doubling of the damage counts.
#[test]
fn damage_to_an_opponent_is_compared_with_the_number_each_time() {
    for (attacker, mine, theirs, life) in [
        (GREATER.name, None, None, 25),
        (LESSER.name, None, None, 20),
        (LESSER.name, Some(FURNACE.name), None, 25),
        (TWICE.name, None, None, 20),
        (TWICE.name, Some(FURNACE.name), None, 30),
        (TRAMPLING.name, None, Some(CLIFF.name), 20),
        (GREATER.name, None, Some(CHASM.name), 20),
        (GREATER.name, None, Some(GUARD.name), 20),
    ] {
        let mut g = game();
        on_battlefield(&mut g, true, attacker);
        for (name, mine) in [(mine, true), (theirs, false)] {
            if let Some(name) = name {
                on_battlefield(&mut g, mine, name);
            }
        }
        combat(&mut g, usize::from(theirs == Some(CLIFF.name)));
        assert_eq!(
            g.s.player(g.me).life(),
            life,
            "{attacker}, {mine:?} and {theirs:?}"
        );
    }
}

/// Noncombat damage counts too, and only damage to an opponent.
#[test]
fn noncombat_damage_to_an_opponent_counts_and_no_other_does() {
    let mut g = game();
    let source = on_battlefield(&mut g, true, GREATER.name);
    let turtle = on_battlefield(&mut g, false, TRAMPLER.name);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let from = g.s.object_ref(source);
    for (to, amount, triggers) in [
        (Recipient::Player(g.them), 5, 0),
        (Recipient::Player(g.me), 6, 0),
        (Recipient::Permanent(g.s.object_ref(turtle)), 6, 0),
        (Recipient::Player(g.them), 6, 1),
    ] {
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
        crate::facade::combat::damage::deal(&mut game, from, to, amount, false).unwrap();
        assert_eq!(g.s.triggers().len(), triggers, "{amount} to {to:?}");
    }
    let info = g.s.triggers()[0].info;
    assert_eq!((info.player(), info.amount), (g.them, 6));
}

/// Each player dealt damage at one time is compared alone, and each who is dealt enough triggers it.
#[test]
fn each_player_dealt_enough_damage_triggers_once() {
    for (ability, life) in [(1, 20 - 3), (2, 20 - 4 + 5 + 5)] {
        let mut g = game();
        let splasher = on_battlefield(&mut g, true, SPLASHER.name);
        g.pick(Opt::Activate {
            slot: splasher,
            ability: crate::facade::card::ObjectAbility::own(ability),
        });
        for _ in 0..12 {
            if g.s.stack().is_empty() && g.s.triggers().is_empty() {
                break;
            }
            g.choose(Choice(0));
        }
        assert_eq!(g.s.player(g.me).life(), life);
    }
}

/// `amount` damage from `source` to `to` outside combat.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let from = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, from, to, amount, false).unwrap();
}

/// The most that one source dealt one permanent or player at one time counts, whoever controls the
/// source. Neither damage to several nor damage at several times is added up, prevented damage is
/// none, and the next turn begins at 0.
#[test]
fn the_greatest_damage_of_the_turn_is_of_one_source_to_one_recipient() {
    let mut g = game();
    let (mine, theirs) = (
        on_battlefield(&mut g, true, BEAR.name),
        on_battlefield(&mut g, false, TRAMPLER.name),
    );
    assert_eq!(g.s.greatest_damage(&g.t), 0);
    // 2 damage to each creature and each player.
    let sweep = g.give(g.me, SWEEP.name, Zone::Hand);
    g.pick(cast(sweep));
    g.pass_both();
    assert_eq!(g.s.greatest_damage(&g.t), 2);
    let me = Recipient::Player(g.me);
    let them = Recipient::Player(g.them);
    deal(&mut g, mine, them, 2);
    assert_eq!(g.s.greatest_damage(&g.t), 2, "not a total");
    deal(&mut g, theirs, me, 5);
    deal(&mut g, theirs, me, 3);
    assert_eq!(g.s.greatest_damage(&g.t), 5);
    on_battlefield(&mut g, true, CHASM.name);
    deal(&mut g, theirs, me, 9);
    assert_eq!(
        g.s.greatest_damage(&g.t),
        5,
        "prevented damage is not dealt"
    );
    let walker = Recipient::Permanent(g.s.object_ref(theirs));
    deal(&mut g, theirs, walker, 6);
    assert_eq!(g.s.greatest_damage(&g.t), 6, "a permanent counts too");
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(g.s.greatest_damage(&g.t), 0);
}

/// See CR 601.2d: the damage is divided as the spell is cast, so damage dealt before it resolves
/// changes nothing.
#[test]
fn the_divided_amount_is_fixed_as_the_spell_is_cast() {
    let mut g = game();
    let turtle = on_battlefield(&mut g, false, CLIFF.name);
    let them = Recipient::Player(g.them);
    deal(&mut g, turtle, them, 2);
    let echo = g.give(g.me, ECHO.name, Zone::Hand);
    g.pick(cast(echo));
    if g.current().kind == DecisionKind::TargetCount {
        g.pick(Opt::Number(1));
    }
    if g.current().kind == DecisionKind::Target {
        g.pick_object(turtle);
    }
    deal(&mut g, turtle, them, 7);
    g.pass_both();
    assert_eq!(marked(&g, turtle), 2);
}
