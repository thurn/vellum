//! Rules tests for combined-zone greatest mana value, departed triggering spell mana value
//! inside exile-until, chosen-type next-spell flash marks, carrying triggered counter counts,
//! and delayed upkeep triggers carrying a player.

use vellum_card::effect::build::{
    add_counters, cards_in, counter, delay, delay_for_player, draw, draw_up_to, each_opponent,
    exile, for_each_object, may, may_cast_free, nonland, permanents, put_triggered_counters,
    sequence, target, this, you, yours,
};
use vellum_card::phrases::power_is;
use vellum_card::{
    Ability, Amount, CardDef, CastNumber, ChosenKind, Cost, CostPart, CounterKind, Effect,
    ExileMatch, Face, Filter, Governed, KeywordEffect, LayerSpec, ManaCost, NextSpellEffect,
    NextSpellFlash, Objects, Players, Recipients, Replacement, RuleChange, Stat, Subject, Subtype,
    Subtypes, TargetSpec, Trigger, TurnStep, Types, When, Zone,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Seat;
use crate::facade::state::ZoneKey;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// "This creature's power is equal to the greatest mana value among noncreature permanents you
/// control and noncreature cards in your graveyard."
static COMBINED_POWER: CardDef = card(
    "Combined Power",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(0, 5)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Greatest(
                Stat::ManaValue,
                &Objects::And(
                    &permanents(Filter::All(&[
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                        yours(),
                    ])),
                    &cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                    ),
                ),
            ))],
        })]),
);

static MV3_ARTIFACT: CardDef = card(
    "MV3 Artifact",
    &Face::EMPTY
        .cost(ManaCost::new(3, [0; 6]))
        .types(Types::ARTIFACT),
);

static MV5_SORCERY: CardDef = card(
    "MV5 Sorcery",
    &Face::EMPTY
        .cost(ManaCost::new(5, [0; 6]))
        .types(Types::SORCERY),
);

static MV7_CREATURE: CardDef = card(
    "MV7 Creature",
    &Face::EMPTY
        .cost(ManaCost::new(7, [0; 6]))
        .types(Types::CREATURE)
        .power_toughness(7, 7),
);

static POWER_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &COMBINED_POWER,
    &MV3_ARTIFACT,
    &MV5_SORCERY,
    &MV7_CREATURE,
]);

const POWER_DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Combined Power"),
    (2, "MV3 Artifact"),
    (2, "MV5 Sorcery"),
    (2, "MV7 Creature"),
];

#[test]
fn greatest_mana_value_across_battlefield_and_graveyard() {
    let mut g = Game::with(&POWER_CARDS, POWER_DECK, Profile::EXACT);
    let me = g.me;
    let robot = g.give(me, COMBINED_POWER.name, Zone::Battlefield);
    g.give(me, MV7_CREATURE.name, Zone::Battlefield);
    g.give(me, MV7_CREATURE.name, Zone::Graveyard);
    g.main(me);
    crate::facade::continuous::layers::refresh(
        &mut g.s,
        &g.t,
        &mut crate::facade::replacement::event::Sink::off(),
    )
    .unwrap();

    // Creatures on battlefield and in graveyard do not count.
    assert_eq!(g.s.derived(robot).power, 0);

    // Noncreature permanent on battlefield counts.
    g.give(me, MV3_ARTIFACT.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(
        &mut g.s,
        &g.t,
        &mut crate::facade::replacement::event::Sink::off(),
    )
    .unwrap();
    assert_eq!(g.s.derived(robot).power, 3);

    // Higher-MV noncreature card in graveyard takes over.
    g.give(me, MV5_SORCERY.name, Zone::Graveyard);
    crate::facade::continuous::layers::refresh(
        &mut g.s,
        &g.t,
        &mut crate::facade::replacement::event::Sink::off(),
    )
    .unwrap();
    assert_eq!(g.s.derived(robot).power, 5);
}

/// "Whenever you cast your first instant or sorcery spell each turn, exile it, then exile cards
/// from the top of your library until you exile a nonland card. Deal damage to each opponent equal
/// to the difference between that spell's mana value and that nonland card's mana value. You may
/// cast that card without paying its mana cost."
static EXILE_DIFF: CardDef = card(
    "Exile Diff",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(5, 5)
        .abilities(&[Ability::triggered(
            &Trigger::casts(
                Players::You,
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            )
            .numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&sequence(&[
            exile(Objects::TriggeredOn),
            Effect::ExileUntil {
                player: you(),
                matching: ExileMatch::Card {
                    filter: nonland(),
                    below: None,
                },
                when_found: &for_each_object(
                    Objects::Those,
                    &sequence(&[
                        Effect::DealDamage {
                            to: Recipients::Players(each_opponent()),
                            amount: Amount::AbsoluteDifference(
                                &Amount::ManaValue(Objects::TriggeredOn),
                                &Amount::ManaValue(Objects::Each),
                            ),
                        },
                        may_cast_free(you(), Objects::Each),
                    ]),
                ),
            },
        ]))]),
);

static MV4_SORCERY: CardDef = card(
    "MV4 Sorcery",
    &Face::EMPTY
        .cost(ManaCost::new(4, [0; 6]))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&draw(you(), 0))]),
);

static MV1_ARTIFACT: CardDef = card(
    "MV1 Artifact",
    &Face::EMPTY
        .cost(ManaCost::new(1, [0; 6]))
        .types(Types::ARTIFACT),
);

static EXILE_CARDS: CardTable = CardTable::new(&[&LAND, &EXILE_DIFF, &MV4_SORCERY, &MV1_ARTIFACT]);

const EXILE_DECK: &Decklist = &[
    (20, "Test Land"),
    (1, "Exile Diff"),
    (2, "MV4 Sorcery"),
    (2, "MV1 Artifact"),
];

#[test]
fn exile_triggering_spell_reads_mana_value_difference_and_casts_found() {
    let mut g = Game::with(&EXILE_CARDS, EXILE_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, EXILE_DIFF.name, Zone::Battlefield);
    for _ in 0..4 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let spell = g.give(me, MV4_SORCERY.name, Zone::Hand);
    let artifact = g.give(me, MV1_ARTIFACT.name, Zone::Library);
    g.give(me, LAND.name, Zone::Library);

    let before = life(&g, them);
    g.main(me);
    g.pick(cast(spell));
    while !g.s.stack().is_empty() {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.choose(Choice(0));
        } else if d.kind == DecisionKind::YesNo {
            g.pick(Opt::Yes);
        } else if d.candidates.option(Choice(0)) == Some(Opt::Pass) && d.len() > 1 {
            g.choose(Choice(1));
        } else {
            g.choose(Choice(0));
        }
    }

    // |4 - 1| = 3 damage to opponent, and MV1 Artifact was cast onto battlefield.
    assert_eq!(life(&g, them), before - 3);
    assert_eq!(g.s.object(artifact).zone(), Zone::Battlefield);
}

/// "Whenever you put one or more counters on another creature, you may put the same number and
/// kind of counters on this creature."
static COPY_COUNTERS: CardDef = card(
    "Copy Counters",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::triggered(
            &const {
                Trigger::counters_put(None, Subject::Another(Filter::Types(Types::CREATURE)))
                    .whose(Players::You)
                    .batched()
            },
        )
        .effect(&may(you(), &put_triggered_counters(this())))]),
);

static PUT_THREE: CardDef = card(
    "Put Three",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 3))]),
);

static COUNTER_CARDS: CardTable =
    CardTable::new(&[&LAND, &COPY_COUNTERS, &PUT_THREE, &MV7_CREATURE]);

const COUNTER_DECK: &Decklist = &[
    (20, "Test Land"),
    (1, "Copy Counters"),
    (2, "Put Three"),
    (2, "MV7 Creature"),
];

#[test]
fn put_same_number_and_kind_of_triggered_counters() {
    let mut g = Game::with(&COUNTER_CARDS, COUNTER_DECK, Profile::EXACT);
    let me = g.me;
    let copier = g.give(me, COPY_COUNTERS.name, Zone::Battlefield);
    let other = g.give(me, MV7_CREATURE.name, Zone::Battlefield);
    let spell = g.give(me, PUT_THREE.name, Zone::Hand);

    g.main(me);
    g.pick(cast(spell));
    g.pick_object(other);

    while !g.s.stack().is_empty() {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.choose(Choice(0));
        } else if d.kind == DecisionKind::YesNo {
            g.pick(Opt::Yes);
        } else if d.candidates.option(Choice(0)) == Some(Opt::Pass) && d.len() > 1 {
            g.choose(Choice(1));
        } else {
            g.choose(Choice(0));
        }
    }

    assert_eq!(g.s.counters(other).get(CounterKind::PlusOne), 3);
    assert_eq!(g.s.counters(copier).get(CounterKind::PlusOne), 3);
}

/// "As this artifact enters, choose a creature type. {T}: The next spell of the chosen type you
/// cast this turn can be cast as though it had flash."
static CHOSEN_FLASH: CardDef = card(
    "Chosen Flash",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
            Ability::activated(Cost::of_parts(&[CostPart::TAP])).effect(&Effect::Keyword(
                &KeywordEffect::NextSpell(NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                    players: you(),
                    flash: &RuleChange {
                        players: Players::You,
                        what: Governed::CastSpells(Filter::Chosen(ChosenKind::CreatureType)),
                        when: When::AsInstant,
                    },
                    cant_be_countered: false,
                    enters_with: None,
                })),
            )),
        ]),
);

static ELF_CREATURE: CardDef = card(
    "Elf Creature",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Elf]))
        .power_toughness(1, 1),
);

static GOBLIN_CREATURE: CardDef = card(
    "Goblin Creature",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Goblin]))
        .power_toughness(1, 1),
);

static FLASH_CARDS: CardTable =
    CardTable::new(&[&LAND, &CHOSEN_FLASH, &ELF_CREATURE, &GOBLIN_CREATURE]);

const FLASH_DECK: &Decklist = &[
    (20, "Test Land"),
    (1, "Chosen Flash"),
    (2, "Elf Creature"),
    (2, "Goblin Creature"),
];

#[test]
fn next_spell_of_chosen_type_may_flash_only_matches_chosen_type() {
    let mut g = Game::with(&FLASH_CARDS, FLASH_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let icon = g.give(me, CHOSEN_FLASH.name, Zone::Battlefield);
    let (elf_num, _) = (g.t.subtypes().creature_types())
        .find(|&(_, each)| each == Subtype::Elf)
        .expect("Elf subtype");
    g.s.choose_anew(
        icon,
        vellum_kernel::chosen::ChosenValue::CreatureType(Some(elf_num)),
    )
    .unwrap();
    let elf1 = g.give(me, ELF_CREATURE.name, Zone::Hand);
    let elf2 = g.give(me, ELF_CREATURE.name, Zone::Hand);
    let goblin = g.give(me, GOBLIN_CREATURE.name, Zone::Hand);

    // Advance to opponent's main phase; pass priority to `me` so `me` activates Chosen Flash.
    g.main(them);
    g.pick(Opt::Pass);
    g.pick(Opt::Activate {
        slot: icon,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(1)),
    });
    while !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }

    // On opponent's turn, `me` can cast an Elf at instant speed, but NOT Goblin.
    if g.decide().player == them {
        g.pick(Opt::Pass);
    }
    let d = g.decide();
    assert_eq!(d.player, me);
    let castable_elf = (0..d.len()).find_map(|i| match d.candidates.option(Choice::at(i)) {
        Some(Opt::Cast { slot, .. }) if slot == elf1 || slot == elf2 => Some(slot),
        _ => None,
    });
    let castable_goblin = (0..d.len()).any(|i| {
        matches!(
            d.candidates.option(Choice::at(i)),
            Some(Opt::Cast { slot, .. }) if slot == goblin
        )
    });
    let first_elf = castable_elf.expect("an Elf should be castable with flash");
    assert!(!castable_goblin, "Goblin must not get flash");

    // Casting the first Elf consumes the mark, so the second Elf cannot be cast at instant speed.
    g.pick(cast(first_elf));
    let d = g.current();
    let second_elf_castable = (0..d.len()).any(|i| {
        matches!(
            d.candidates.option(Choice::at(i)),
            Some(Opt::Cast { slot, .. }) if slot == elf1 || slot == elf2
        )
    });
    assert!(!second_elf_castable, "second Elf must not get flash");
}

/// Arcane Denial's shape: counter target spell, its controller may draw up to two cards at the
/// beginning of the next turn's upkeep, and you draw a card at the beginning of the next turn's
/// upkeep.
static DELAYED_COUNTER: CardDef = card(
    "Delayed Counter",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::spell())
                .effect(&sequence(&[
                    counter(target()),
                    delay_for_player(1, Players::ControllerOf(target())),
                    delay(2),
                ])),
            Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep))
                .effect(&draw_up_to(Players::ThatPlayer, 2)),
            Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
        ]),
);

static DELAY_CARDS: CardTable = CardTable::new(&[&LAND, &DELAYED_COUNTER, &ELF_CREATURE]);

const DELAY_DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Delayed Counter"),
    (2, "Elf Creature"),
];

#[test]
fn delay_for_player_next_turn_upkeep_carries_countered_controller() {
    let mut g = Game::with(&DELAY_CARDS, DELAY_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let counter_spell = g.give(me, DELAYED_COUNTER.name, Zone::Hand);
    let elf = g.give(them, ELF_CREATURE.name, Zone::Hand);

    g.main(them);
    let start_turn = g.s.turn().number();
    let hand_len = |g: &Game, p: Seat| g.s.each_token(g.s.zone(ZoneKey::Of(p, Zone::Hand))).count();
    let me_before = hand_len(&g, me);
    let them_before = hand_len(&g, them);
    g.pick(cast(elf));
    if g.decide().player == them {
        g.pick(Opt::Pass);
    }
    g.pick(cast(counter_spell));

    // Resolve Delayed Counter, advance into `me`'s next turn, and resolve both delayed triggers
    // (`them` chooses 2).
    for _ in 0..200 {
        let d = g.decide();
        if matches!(d.candidates.option(Choice(0)), Some(Opt::Number(_))) {
            assert_eq!(d.player, them);
            g.pick(Opt::Number(2));
        } else if d.kind == DecisionKind::Priority {
            if g.s.turn().number() > start_turn
                && g.s.turn().step() != TurnStep::Upkeep
                && g.s.stack().is_empty()
            {
                break;
            }
            g.choose(Choice(0));
        } else {
            g.choose(Choice(0));
        }
    }

    // `them` drew 2 from Delayed Counter; `me` drew 1 from Delayed Counter + 1 for the draw step.
    assert_eq!(hand_len(&g, them), them_before - 1 + 2);
    assert_eq!(hand_len(&g, me), me_before - 1 + 2);
}
