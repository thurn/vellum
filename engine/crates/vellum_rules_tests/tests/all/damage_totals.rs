//! "Whenever ~ deals 4 or more damage" counts all the damage its source deals at one time, "a
//! creature with the greatest power among creatures that player controls dies" reads the
//! creatures as they last existed on the battlefield (CR 603.10a), and "all damage that would be
//! dealt to you is dealt to enchanted creature instead" (CR 614.9) moves combat damage.

use vellum_card::effect::build::{gain_life, permanents, you};
use vellum_card::{Regeneration, Replacement, Stat};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, CardDef, Effect, Face, Keywords, Objects, Players, Subject, Trigger, TriggerEvent,
    Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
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
                        Filter::GreatestOfController(Stat::Power),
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
static BEAR: CardDef =
    vellum_card::definition::card("Test Bear", &[creature("Test Bear", 2, 2, &[])]);
static WALL: CardDef =
    vellum_card::definition::card("Test Wall", &[creature("Test Wall", 1, 2, &[])]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BRUISER, &SCRAPPER, &HUNTER, &WRATH, &GUARD, &BEAR, &WALL, &TRICK, &CHASM,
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
