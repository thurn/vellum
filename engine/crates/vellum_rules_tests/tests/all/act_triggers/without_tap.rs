//! "Whenever an artifact becomes tapped or a player activates an artifact's ability without {T} in
//! its activation cost" ([`Act::ActivatesWithoutTap`]), "if it wasn't sacrificed"
//! ([`Condition::Sacrificed`]) and "if it doesn't have rampage" ([`Filter::HasRampage`]), with
//! test-only cards.

use vellum_card::effect::build::{
    deal_damage_to, destroy, gain_life, if_then, permanents, target, this, you,
};
use vellum_card::{
    Ability, Act, Acts, CardDef, Condition, Cost, CostPart, Effect, Face, Filter, ManaColor,
    ManaCost, ManaSet, ObjectAbility, Objects, Players, Subject, TargetSpec, Trigger, TriggerEvent,
    Types,
};

use super::super::cast::{Game, cast};
use super::{LAND, card, life, sorcery};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, PlayerSet, Profile};

const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);

const fn permanent(types: Types, abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(types)
        .abilities(abilities)
}

const DO_NOTHING: Effect = gain_life(you(), 0);

/// Abilities with {T}, without it, that tap the artifact as an effect, and that sacrifice it for
/// their cost, and a mana ability without {T}.
static IDOL: CardDef = card(
    "Test Idol",
    &permanent(
        Types::ARTIFACT,
        &[
            Ability::activated(Cost::TAP).effect(&DO_NOTHING),
            Ability::activated(Cost::NONE).effect(&DO_NOTHING),
            Ability::activated(Cost::NONE).effect(&Effect::Tap(this())),
            Ability::activated(Cost::part(&CostPart::SACRIFICE)).effect(&DO_NOTHING),
            Ability::activated(Cost::mana(ManaCost::new(0, [0, 0, 0, 0, 1, 0])))
                .effect(&DO_NOTHING),
        ],
    ),
);

/// "Sacrifice this artifact: Add {G}."
static PETAL: CardDef = card(
    "Test Petal",
    &permanent(
        Types::ARTIFACT,
        &[Ability::mana(
            Cost::part(&CostPart::SACRIFICE),
            ManaSet::one(ManaColor::Green),
        )],
    ),
);

/// "Sacrifice an artifact: Add {G}."
static FOUNDRY: CardDef = card(
    "Test Foundry",
    &permanent(
        Types::ARTIFACT,
        &[Ability::mana(
            Cost::part(&CostPart::sacrifice(ARTIFACT)),
            ManaSet::one(ManaColor::Green),
        )],
    ),
);

static ANYONE_ACTIVATES: Trigger = Trigger::activates_without_tap_of(Players::EachPlayer, ARTIFACT);

/// Haunting Wind's shape.
static WIND: CardDef = card(
    "Test Wind",
    &permanent(
        Types::ENCHANTMENT,
        &[Ability::triggered(
            &const { Trigger::becomes_tapped(Subject::A(ARTIFACT)).also(&ANYONE_ACTIVATES) },
        )
        .effect(&deal_damage_to(
            Players::ControllerOf(Objects::TriggeredOn),
            1,
        ))],
    ),
);

static HOST_ACTIVATES: Trigger = Trigger::of(
    TriggerEvent::Acts(Acts::of(Act::ActivatesWithoutTap)),
    Subject::AttachedTo,
);

/// Artifact Possession's shape.
static CURSE: CardDef = card(
    "Test Curse",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(vellum_card::Subtypes::of(&[vellum_card::Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::permanent(ARTIFACT)),
            Ability::triggered(
                &const { Trigger::becomes_tapped(Subject::AttachedTo).also(&HOST_ACTIVATES) },
            )
            .effect(&deal_damage_to(
                Players::ControllerOf(Objects::TriggeredOn),
                2,
            )),
        ]),
);

static OPPONENT_ACTIVATES: Trigger =
    Trigger::activates_without_tap_of(Players::EachOpponent, ARTIFACT);

/// Powerleech's shape.
static LEECH: CardDef = card(
    "Test Leech",
    &permanent(
        Types::ENCHANTMENT,
        &[Ability::triggered(
            &const {
                Trigger::becomes_tapped(Subject::A(Filter::All(&[
                    ARTIFACT,
                    Filter::Whose(&Players::EachOpponent),
                ])))
                .also(&OPPONENT_ACTIVATES)
            },
        )
        .effect(&gain_life(you(), 1))],
    ),
);

const ARTIFACT_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[ARTIFACT, Filter::Whose(&Players::You)])),
);

/// Urza's Miter's shape: 10 life for each artifact that wasn't sacrificed, and 100 for each that
/// was.
static MITER: CardDef = card(
    "Test Miter",
    &permanent(
        Types::ARTIFACT,
        &[
            Ability::triggered(&ARTIFACT_DIES)
                .only_if(&Condition::Not(&Condition::Sacrificed(
                    Objects::TriggeredOn,
                )))
                .effect(&gain_life(you(), 10)),
            Ability::triggered(&ARTIFACT_DIES)
                .only_if(&Condition::Sacrificed(Objects::TriggeredOn))
                .effect(&gain_life(you(), 100)),
        ],
    ),
);

/// "Destroy all artifacts."
static STORM: CardDef = card(
    "Test Storm",
    &sorcery(&[Ability::spell().effect(&destroy(permanents(ARTIFACT)))]),
);

/// "If target creature doesn't have rampage, you gain 7 life."
static ASKS: CardDef = card(
    "Test Asks",
    &sorcery(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_then(
            Condition::Not(&Condition::Is(target(), Filter::HasRampage)),
            &gain_life(you(), 7),
        ))]),
);

/// "Target creature gains rampage 2 until end of turn."
static GIVES: CardDef = card(
    "Test Gives",
    &sorcery(&[Ability::spell().target(&TargetSpec::creature()).effect(
        &vellum_card::effect::build::modify(
            target(),
            &[vellum_card::Modification::grant(0)],
            vellum_card::Duration::EndOfTurn,
        ),
    )])
    .grants(&[Ability::rampage(2)]),
);

static BEAST: CardDef = card(
    "Test Beast",
    &permanent(Types::CREATURE, &[Ability::PROVOKE]).power_toughness(2, 2),
);

static RAMPAGER: CardDef = card(
    "Test Rampager",
    &permanent(Types::CREATURE, &[Ability::rampage(1)]).power_toughness(2, 2),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &IDOL, &PETAL, &FOUNDRY, &WIND, &CURSE, &LEECH, &MITER, &STORM, &ASKS, &GIVES, &BEAST,
    &RAMPAGER,
]);

const DECK: &Decklist = &[
    (18, "Test Land"),
    (2, "Test Idol"),
    (2, "Test Petal"),
    (2, "Test Foundry"),
    (2, "Test Wind"),
    (2, "Test Curse"),
    (2, "Test Leech"),
    (2, "Test Miter"),
    (2, "Test Storm"),
    (2, "Test Asks"),
    (2, "Test Gives"),
    (1, "Test Beast"),
    (1, "Test Rampager"),
];

fn settle(g: &mut Game) {
    loop {
        if g.current().kind == DecisionKind::Priority {
            if g.s.stack().is_empty() {
                break;
            }
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
}

fn play(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    settle(g);
}

fn activate(g: &mut Game, slot: Slot, ability: u8) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    });
    settle(g);
}

/// What my life and the other player's change by as I activate each ability of an artifact of mine
/// in turn, each in a game of its own where `watcher` is on `whose` battlefield.
fn changes(watcher: &str, mine: bool) -> Vec<(i64, i64)> {
    (0..4)
        .map(|ability| {
            let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
            let (me, them) = (g.me, g.them);
            let idol = g.give(me, IDOL.name, Zone::Battlefield);
            if watcher == CURSE.name {
                play(&mut g, watcher);
            } else {
                g.give(if mine { me } else { them }, watcher, Zone::Battlefield);
            }
            activate(&mut g, idol, ability);
            (life(&g, me) - 20, life(&g, them) - 20)
        })
        .collect()
}

/// An ability with {T} triggers once, from the tap. One whose effect taps the artifact triggers on
/// both, and one that sacrifices it is dealt with its last controller.
#[test]
fn an_activation_or_a_tap_damages_the_artifacts_controller() {
    let each = |n: i64| vec![(-n, 0), (-n, 0), (-2 * n, 0), (-n, 0)];
    assert_eq!(changes(WIND.name, true), each(1));
    assert_eq!(changes(WIND.name, false), each(1));
    assert_eq!(changes(CURSE.name, true), each(2));
}

#[test]
fn only_an_opponents_artifact_or_activation_is_watched() {
    assert_eq!(changes(LEECH.name, true), [(0, 0); 4]);
    assert_eq!(changes(LEECH.name, false), [(0, 1), (0, 1), (0, 2), (0, 1)]);
}

/// A mana ability without {T} counts, though the permanent is gone before anything resolves.
#[test]
fn a_mana_ability_that_sacrifices_its_artifact_counts() {
    for watcher in [&WIND, &CURSE] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.s.set_profile(Profile {
            taps_mana: PlayerSet::only(g.me),
            ..Profile::EXACT
        });
        let petal = g.give(g.me, PETAL.name, Zone::Battlefield);
        if watcher.name == CURSE.name {
            play(&mut g, watcher.name);
        } else {
            g.give(g.them, watcher.name, Zone::Battlefield);
        }
        // An ability to spend the mana on, or the game would not offer to make it.
        g.give(g.me, IDOL.name, Zone::Battlefield);
        let d = g.decide();
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&c| {
                matches!(d.candidates.option(c), Some(Opt::Mana { slot, .. }) if slot == petal)
            })
            .expect("the petal's mana ability");
        g.choose(choice);
        settle(&mut g);
        let damage = if watcher.name == CURSE.name { 2 } else { 1 };
        assert_eq!(life(&g, g.me), 20 - damage, "{}", watcher.name);
    }
}

/// The artifact whose ability is being activated is sacrificed for the mana that pays for it, by
/// another artifact's mana ability, before the activation is complete.
#[test]
fn an_artifact_sacrificed_for_mana_for_its_own_ability_counts() {
    for (watcher, damage) in [(&WIND, 2), (&CURSE, 2)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.s.set_profile(Profile {
            taps_mana: PlayerSet::only(g.me),
            ..Profile::EXACT
        });
        let idol = g.give(g.me, IDOL.name, Zone::Battlefield);
        if watcher.name == CURSE.name {
            play(&mut g, watcher.name);
        } else {
            g.give(g.them, watcher.name, Zone::Battlefield);
        }
        let foundry = g.give(g.me, FOUNDRY.name, Zone::Battlefield);
        g.pick(Opt::Activate {
            slot: idol,
            ability: ObjectAbility::own(4),
        });
        while g.s.object(idol).zone() == Zone::Battlefield {
            let d = g.current();
            let choice = (0..d.len())
                .map(Choice::at)
                .find(|&c| {
                    d.candidates.object(c) == Some(idol)
                        || matches!(d.candidates.option(c),
                            Some(Opt::Mana { slot, .. }) if slot == foundry)
                })
                .unwrap_or_else(|| panic!("no way to sacrifice the idol: {d:?}"));
            g.choose(choice);
        }
        settle(&mut g);
        assert_eq!(life(&g, g.me), 20 - damage, "{}", watcher.name);
    }
}

fn with_miter() -> (Game, Seat, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, MITER.name, Zone::Battlefield);
    let idol = g.give(me, IDOL.name, Zone::Battlefield);
    (g, me, idol)
}

#[test]
fn a_sacrifice_that_pays_a_cost_is_told_from_other_deaths() {
    let (mut g, me, idol) = with_miter();
    activate(&mut g, idol, 3);
    assert_eq!(life(&g, me), 120);
}

/// The artifact with the ability dies too, and sees both.
#[test]
fn artifacts_destroyed_together_trigger_once_each() {
    let (mut g, me, _) = with_miter();
    play(&mut g, STORM.name);
    assert_eq!(life(&g, me), 40);
}

#[test]
fn rampage_counts_printed_or_given() {
    for (creature, given, gained) in [(&BEAST, false, 7), (&BEAST, true, 0), (&RAMPAGER, false, 0)]
    {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let me = g.me;
        g.give(me, creature.name, Zone::Battlefield);
        if given {
            play(&mut g, GIVES.name);
        }
        play(&mut g, ASKS.name);
        assert_eq!(life(&g, me), 20 + gained, "{} {given}", creature.name);
    }
}
