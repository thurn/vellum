//! What a game adds up of the damage dealt this turn by its source, and the shields that ask what
//! causes the damage: half the damage of one sorcery, the damage dealt to you by artifacts, the damage
//! dealt to a permanent by others of a name, damage dealt by an attacking creature, damage caused by
//! what targets a creature, damage that stays where it is, half of the next damage, and a
//! destruction replaced with no regeneration.

use vellum_card::effect::NextTime;
use vellum_card::effect::build::{
    change_rule, deal_half_of_spells_damage, exile, prevent_damage_caused_by_targeting,
    prevent_half_next_damage_from_chosen_source, sequence, target,
};
use vellum_card::prelude::delay_with;
use vellum_card::{
    Amount, Duration, Effect, Filter, Governed, KeywordEffect, RuleChange, Span, Tally, TargetSpec,
    When,
};

use super::{
    BEAR, CREATURE, Game, LAND, SWEEP, TURTLE, WALL, combat, creature, deal, marked, on_battlefield,
};
use crate::cast::cast;
use crate::facade::card::{
    Ability, CardDef, Face, Objects, Players, Subject, Trigger, TriggerEvent, Types,
};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Profile};

/// A free spell with one ability.
const fn spell(name: &'static str, types: Types, abilities: &'static [Ability]) -> Face {
    Face {
        name,
        has_mana_cost: true,
        types,
        abilities,
        ..Face::EMPTY
    }
}

/// "This deals 5 damage to each opponent."
static SPIKE: CardDef = vellum_card::definition::card(
    "Test Spike",
    &[spell(
        "Test Spike",
        Types::SORCERY,
        &[Ability::spell().effect(&Effect::DealDamage {
            to: vellum_card::Recipients::Players(Players::EachOpponent),
            amount: Amount::Fixed(5),
        })],
    )],
);
/// "Choose a player who cast one or more sorcery spells this turn. This deals damage to that player
/// equal to half the damage dealt by one of those sorcery spells this turn, rounded down."
static HALVE: CardDef = vellum_card::definition::card(
    "Test Halve",
    &[spell(
        "Test Halve",
        Types::INSTANT,
        &[Ability::spell().effect(&deal_half_of_spells_damage(&Filter::Types(Types::SORCERY)))],
    )],
);
/// "You gain life equal to the damage dealt to you this turn by artifacts."
static ABSORB: CardDef = vellum_card::definition::card(
    "Test Absorb",
    &[spell(
        "Test Absorb",
        Types::INSTANT,
        &[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Tally(
                Players::You,
                Tally::DamageTakenFrom(&Filter::Types(Types::ARTIFACT)),
                Span::ThisTurn,
            ),
        })],
    )],
);
/// A 3/9 artifact creature.
static GOLEM: CardDef = vellum_card::definition::card(
    "Test Golem",
    &[Face {
        types: Types(Types::CREATURE.0 | Types::ARTIFACT.0),
        ..creature("Test Golem", 3, 9, &[])
    }],
);
/// "When this creature dies, it deals X damage to target creature, where X is 3 plus the amount of
/// damage dealt to this creature this turn by other sources named Test Effigy."
static EFFIGY: CardDef = vellum_card::definition::card(
    "Test Effigy",
    &[creature(
        "Test Effigy",
        0,
        3,
        &[
            Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::This) })
                .target(&TargetSpec::creature())
                .effect(&Effect::DealDamage {
                    to: vellum_card::Recipients::Permanents(target()),
                    amount: Amount::Plus(
                        3,
                        &Amount::DamageTakenThisTurnFrom(
                            &Objects::This,
                            &Filter::Named("Test Effigy"),
                        ),
                    ),
                }),
        ],
    )],
);
/// "Choose target creature. Whenever that creature is dealt damage by an attacking creature this
/// turn, you gain that much life."
static GLYPH: CardDef = vellum_card::definition::card(
    "Test Glyph",
    &[spell(
        "Test Glyph",
        Types::INSTANT,
        &[
            Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&delay_with(1, target())),
            Ability::triggered(
                &const {
                    Trigger::is_dealt_damage_by_each_source(Subject::Carried(Filter::Any), false)
                        .dealt_by(&Filter::All(&[CREATURE, Filter::Attacking]))
                        .until(Duration::EndOfTurn)
                },
            )
            .effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Carried,
            }),
        ],
    )],
);
/// "Choose target creature. If a spell or ability that targets that creature would cause a source to
/// deal damage to that creature this turn, prevent that damage."
static OUTLINE: CardDef = vellum_card::definition::card(
    "Test Outline",
    &[spell(
        "Test Outline",
        Types::INSTANT,
        &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&prevent_damage_caused_by_targeting(target()))],
    )],
);
/// "This deals 2 damage to target creature."
static DART: CardDef = vellum_card::definition::card(
    "Test Dart",
    &[spell(
        "Test Dart",
        Types::INSTANT,
        &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: vellum_card::Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            })],
    )],
);
/// "Damage that would be dealt to target creature this turn can't be prevented or dealt instead to
/// another permanent or player. When the creature dies this turn, exile the creature."
static FIX: CardDef = vellum_card::definition::card(
    "Test Fix",
    &[spell(
        "Test Fix",
        Types::INSTANT,
        &[
            Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::PreventOrRedirectDamageTo(target()),
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                    delay_with(1, target()),
                ])),
            Ability::triggered(&Trigger::carried_dies_this_turn())
                .effect(&exile(Objects::TriggeredOnIn(vellum_card::Zone::Graveyard))),
        ],
    )],
);
/// "The next time a source of your choice would deal damage to you this turn, prevent half that
/// damage, rounded down."
static SPHERE: CardDef = vellum_card::definition::card(
    "Test Sphere",
    &[spell(
        "Test Sphere",
        Types::INSTANT,
        &[
            Ability::spell().effect(&prevent_half_next_damage_from_chosen_source(
                Players::You,
                &Filter::Any,
            )),
        ],
    )],
);
const A_LAND: TargetSpec = TargetSpec::permanent(Filter::Types(Types::LAND));
/// "The next time target land would be destroyed this turn, remove all damage marked on it instead."
static PRESERVE: CardDef = vellum_card::definition::card(
    "Test Preserve",
    &[spell(
        "Test Preserve",
        Types::INSTANT,
        &[Ability::spell()
            .target(&A_LAND)
            .effect(&Effect::Keyword(&KeywordEffect::NextTime(
                NextTime::SurviveDestruction(target()),
            )))],
    )],
);
/// "Destroy target land. It can't be regenerated."
static RAZE: CardDef = vellum_card::definition::card(
    "Test Raze",
    &[spell(
        "Test Raze",
        Types::INSTANT,
        &[Ability::spell().target(&A_LAND).effect(&Effect::Destroy {
            objects: target(),
            regeneration: vellum_card::Regeneration::Forbidden,
        })],
    )],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &super::TRICK,
    &SWEEP,
    &BEAR,
    &WALL,
    &TURTLE,
    &SPIKE,
    &HALVE,
    &ABSORB,
    &GOLEM,
    &EFFIGY,
    &GLYPH,
    &OUTLINE,
    &DART,
    &FIX,
    &SPHERE,
    &PRESERVE,
    &RAZE,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (1, super::TRICK.name),
    (1, SWEEP.name),
    (3, BEAR.name),
    (3, WALL.name),
    (1, TURTLE.name),
    (1, SPIKE.name),
    (1, HALVE.name),
    (1, ABSORB.name),
    (1, GOLEM.name),
    (3, EFFIGY.name),
    (1, GLYPH.name),
    (1, OUTLINE.name),
    (3, DART.name),
    (1, FIX.name),
    (2, SPHERE.name),
    (2, PRESERVE.name),
    (3, RAZE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts my `name`, aimed at `at` if it targets, up to its resolution's first question if it asks
/// one.
fn cast_at(g: &mut Game, name: &str, at: Option<Slot>) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    if let Some(at) = at
        && g.current().kind == DecisionKind::Target
    {
        g.pick_object(at);
    }
    g.pass_both();
}

/// Has the state-based actions happen and triggers go on the stack. I hold a card to cast, so that I am
/// asked at the next priority.
fn settle(g: &mut Game) {
    if g.s.hand_by_definition(g.me).is_empty() {
        g.give(g.me, super::TRICK.name, Zone::Hand);
    }
    g.decide();
}

fn life(g: &Game) -> i32 {
    i32::from(g.s.player(g.me).life())
}

/// The sorceries of the one player who cast any are offered with the one that dealt the most first,
/// and half of what the chosen one dealt to players and permanents is dealt, rounded down.
#[test]
fn half_of_one_chosen_sorcerys_damage_is_dealt_to_its_caster() {
    // The Sweep deals 2 to each of two players and a Wall: 6 in all. The Spike deals 5.
    for (choice, dealt) in [(0, 3), (1, 2)] {
        let mut g = game();
        on_battlefield(&mut g, true, WALL.name);
        cast_at(&mut g, SPIKE.name, None);
        cast_at(&mut g, SWEEP.name, None);
        assert_eq!(life(&g), 18);
        cast_at(&mut g, HALVE.name, None);
        let asked = g.current();
        assert_eq!((asked.kind, asked.len()), (DecisionKind::Mode, 2));
        g.choose(crate::facade::Choice(choice));
        assert_eq!(life(&g), 18 - dealt);
    }
}

/// With no sorcery cast, nobody can be chosen and nothing happens.
#[test]
fn with_no_sorcery_cast_nothing_is_halved() {
    let mut g = game();
    cast_at(&mut g, HALVE.name, None);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!((life(&g), g.s.player(g.them).life()), (20, 20));
}

/// Only the damage of artifacts counts, an artifact creature's too, and it still counts once the
/// artifact has left. The next turn begins at none.
#[test]
fn damage_from_artifacts_counts_after_they_leave() {
    let mut g = game();
    let golem = on_battlefield(&mut g, false, GOLEM.name);
    let bear = on_battlefield(&mut g, false, BEAR.name);
    let (me, them) = (Recipient::Player(g.me), Recipient::Player(g.them));
    deal(&mut g, golem, me, 3);
    deal(&mut g, golem, me, 1);
    deal(&mut g, golem, them, 7);
    deal(&mut g, bear, me, 2);
    let gone = Recipient::Permanent(g.s.object_ref(golem));
    deal(&mut g, bear, gone, 9);
    settle(&mut g);
    assert_eq!(g.s.object(golem).zone(), Zone::Graveyard);
    cast_at(&mut g, ABSORB.name, None);
    assert_eq!(life(&g), 20 - 6 + 4);
}

/// Damage from another Effigy counts whoever controls it, and neither the Effigy's own damage to
/// itself nor that of anything else does.
#[test]
fn damage_from_others_of_the_name_is_read_after_death() {
    let mut g = game();
    let mine = on_battlefield(&mut g, true, EFFIGY.name);
    let theirs = on_battlefield(&mut g, false, EFFIGY.name);
    let bear = on_battlefield(&mut g, false, BEAR.name);
    let golem = on_battlefield(&mut g, false, GOLEM.name);
    let to = Recipient::Permanent(g.s.object_ref(mine));
    for source in [theirs, mine, bear] {
        deal(&mut g, source, to, 1);
    }
    settle(&mut g);
    assert_eq!(g.current().kind, DecisionKind::Target);
    g.pick_object(golem);
    g.pass_both();
    assert_eq!(marked(&g, golem), 3 + 1);
}

/// Only damage dealt by a creature that attacks as it deals it gains life, and the creature that is
/// dealt the damage may be an opponent's.
#[test]
fn damage_from_an_attacking_creature_gains_that_much_life() {
    let mut g = game();
    on_battlefield(&mut g, true, GOLEM.name);
    let wall = on_battlefield(&mut g, false, WALL.name);
    let bear = on_battlefield(&mut g, false, BEAR.name);
    cast_at(&mut g, GLYPH.name, Some(wall));
    let to = Recipient::Permanent(g.s.object_ref(wall));
    deal(&mut g, bear, to, 1);
    let bear = Recipient::Permanent(g.s.object_ref(bear));
    deal(&mut g, wall, bear, 2);
    assert_eq!(life(&g), 20);
    combat(&mut g, 1);
    assert_eq!(life(&g), 23);
}

/// Damage is prevented if what resolves targets the creature, and not from a spell that doesn't.
/// Another creature is not protected.
#[test]
fn damage_from_what_targets_the_creature_is_prevented() {
    let mut g = game();
    let wall = on_battlefield(&mut g, false, WALL.name);
    let other = on_battlefield(&mut g, false, GOLEM.name);
    cast_at(&mut g, OUTLINE.name, Some(wall));
    cast_at(&mut g, DART.name, Some(wall));
    cast_at(&mut g, DART.name, Some(other));
    assert_eq!((marked(&g, wall), marked(&g, other)), (0, 2));
    cast_at(&mut g, SWEEP.name, None);
    assert_eq!((marked(&g, wall), marked(&g, other)), (2, 4));
    let to = Recipient::Permanent(g.s.object_ref(wall));
    deal(&mut g, other, to, 1);
    assert_eq!(marked(&g, wall), 3, "nothing that targets it causes this");
}

/// Damage to the creature is neither prevented nor dealt to the Turtle, which takes the damage of
/// every other permanent of its controller's. The creature is exiled once it dies.
#[test]
fn damage_to_the_creature_is_neither_prevented_nor_redirected() {
    let mut g = game();
    let bear = on_battlefield(&mut g, false, BEAR.name);
    let turtle = on_battlefield(&mut g, false, TURTLE.name);
    cast_at(&mut g, OUTLINE.name, Some(bear));
    cast_at(&mut g, FIX.name, Some(bear));
    cast_at(&mut g, DART.name, Some(bear));
    assert_eq!(marked(&g, turtle), 0);
    settle(&mut g);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Exile);
}

/// Of 5 damage, one shield prevents 2 and a second prevents 1 of the 3 left, and both are used up.
#[test]
fn half_of_the_next_damage_is_prevented_rounded_down() {
    let mut g = game();
    let golem = on_battlefield(&mut g, false, GOLEM.name);
    let bear = on_battlefield(&mut g, false, BEAR.name);
    let me = Recipient::Player(g.me);
    for _ in 0..2 {
        cast_at(&mut g, SPHERE.name, None);
        g.pick_object(golem);
    }
    deal(&mut g, bear, me, 4);
    assert_eq!(life(&g), 16, "another source");
    deal(&mut g, golem, me, 5);
    assert_eq!(life(&g), 14);
    deal(&mut g, golem, me, 5);
    assert_eq!(life(&g), 9);
}

/// A shield prevents none of 1 damage and is used up by it.
#[test]
fn one_damage_uses_up_a_shield_of_half() {
    let mut g = game();
    let golem = on_battlefield(&mut g, false, GOLEM.name);
    on_battlefield(&mut g, false, BEAR.name);
    let me = Recipient::Player(g.me);
    cast_at(&mut g, SPHERE.name, None);
    g.pick_object(golem);
    deal(&mut g, golem, me, 1);
    assert_eq!(life(&g), 19);
    deal(&mut g, golem, me, 4);
    assert_eq!(life(&g), 15);
}

/// Each effect replaces one destruction, also one that forbids regeneration, and taps nothing.
#[test]
fn a_land_survives_one_destruction_for_each_effect() {
    let mut g = game();
    let land = on_battlefield(&mut g, true, LAND.name);
    for _ in 0..2 {
        cast_at(&mut g, PRESERVE.name, Some(land));
    }
    for _ in 0..2 {
        cast_at(&mut g, RAZE.name, Some(land));
        assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
        assert!(!g.s.object(land).is_tapped());
    }
    cast_at(&mut g, RAZE.name, Some(land));
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
}

/// Recording damage dealt by an artifact while a static ability reads whether a creature was dealt
/// damage this turn refreshes layers before the damage-total filter inspects the source.
#[test]
fn damage_total_reads_source_after_static_ability_reads_damage_counts() {
    use vellum_card::{Condition, LayerSpec, Modification};
    static BRUISER: CardDef = vellum_card::definition::card(
        "Test Bruiser",
        &[Face {
            abilities: &[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::DealtDamageThisTurn(Players::EachOpponent)),
                modifications: &[Modification::ModifyPt(1, 1)],
            })],
            ..creature("Test Bruiser", 2, 4, &[])
        }],
    );
    static CARDS_LOCAL: CardTable = CardTable::new(&[&LAND, &GOLEM, &ABSORB, &BRUISER]);
    const DECK_LOCAL: &Decklist = &[
        (10, "Test Land"),
        (10, "Test Golem"),
        (10, "Test Absorb"),
        (10, "Test Bruiser"),
    ];
    let mut g = Game::with(&CARDS_LOCAL, DECK_LOCAL, Profile::EXACT);
    let golem = on_battlefield(&mut g, false, GOLEM.name);
    let bruiser = on_battlefield(&mut g, true, BRUISER.name);
    g.give(g.me, LAND.name, Zone::Hand);
    let them = Recipient::Player(g.them);
    deal(&mut g, golem, them, 2);
    assert_eq!(g.s.player(g.them).life(), 18);
    assert_eq!(g.s.derived(bruiser).power, 3);
    assert_eq!(g.s.derived(bruiser).toughness, 5);
}
