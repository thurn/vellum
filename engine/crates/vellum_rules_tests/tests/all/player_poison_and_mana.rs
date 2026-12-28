//! "You can't get poison counters", "all damage is dealt to you as though its source had infect",
//! "the exiled creature card's toughness" and "spend only mana produced by creatures", with
//! test-only cards.

use vellum_card::effect::build::{exile_linked, target};
use vellum_card::{
    Ability, Amount, CardDef, Castings, Comparison, Condition, Cost, CostPart, CounterKind, Effect,
    Face, FaceIx, Filter, Governed, Keywords, LayerSpec, ManaColor, ManaSet, Modification, Objects,
    PlayerRules, Players, Recipients, RuleChange, Supertypes, TargetKind, TargetSpec, Trigger,
    Types, When, card, mana,
};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::combat::damage;
use crate::facade::decision::DecisionKind;
use crate::facade::ids::{Seat, Slot};
use crate::facade::next;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, Decklist, Opt, PlayerSet, Profile, Replay, Step, TurnStep};

static NO_POISON: CardDef = card(
    "Test Poison Ward",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GetCounters(CounterKind::Poison),
            when: When::Never,
        })])],
);

static INFECT_LIFELINK: CardDef = card(
    "Test Infect Lifelink",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .keywords(Keywords::INFECT.union(Keywords::LIFELINK))],
);

static UNLIFE: CardDef = card(
    "Test Unlife",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DAMAGE_AS_INFECT),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtMost,
            Amount::Fixed(0),
        )),
    ])],
);

/// "When this creature dies, it deals 1 damage to each opponent."
static STINGER: CardDef = card(
    "Test Stinger",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
                to: Recipients::Players(Players::EachOpponent),
                amount: Amount::Fixed(1),
            }),
        ])],
);

/// "Whenever you put one or more counters on a permanent or player, you gain that much life."
static COUNTER_WATCHER: CardDef = card(
    "Test Counter Watcher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::counters_put_anywhere(Players::You)).effect(
                &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Carried,
                },
            ),
        ])],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);

static BIG_CREATURE: CardDef = card(
    "Test Big Creature",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(4, 7)],
);

static VEHICLE: CardDef = card(
    "Test Vehicle",
    &[Face::EMPTY.types(Types::ARTIFACT).power_toughness(5, 6)],
);

const EXILED: Objects = Objects::Matching(&Objects::ExiledWithThis, Filter::Types(Types::CREATURE));

static INGESTER: CardDef = card(
    "Test Ingester",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
                .effect(&exile_linked(target())),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::plus_pt_by(
                    &Amount::Power(EXILED),
                    &Amount::Toughness(EXILED),
                )],
            }),
        ])],
);

static CREATURE_ONLY_SPELL: CardDef = card(
    "Test Creature Only Spell",
    &[Face::EMPTY
        .cost(mana("{2}"))
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .power_toughness(5, 6)
        .abilities(&[Ability::spend_only_mana_from(Types::CREATURE)])],
);

static MANA_ELF: CardDef = card(
    "Test Mana Elf",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .keywords(Keywords::HASTE)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static SAC_MANA_CREATURE: CardDef = card(
    "Test Sac Mana Creature",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::mana(
            Cost::of(mana("{0}"), &[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Green),
        )])],
);

static MANA_LAND: CardDef = card(
    "Test Mana Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static BASIC_LAND_ONLY_SPELL: CardDef = card(
    "Test Basic Land Only Spell",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .cost(mana("{2}"))
        .power_toughness(5, 5)
        .abilities(&[Ability::spend_only_mana_from_basic_lands()])],
);

static BASIC_MANA_LAND: CardDef = card(
    "Test Basic Mana Land",
    &[Face::EMPTY
        .supertypes(Supertypes::BASIC)
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &NO_POISON,
    &INFECT_LIFELINK,
    &UNLIFE,
    &BEAR,
    &STINGER,
    &COUNTER_WATCHER,
    &BIG_CREATURE,
    &VEHICLE,
    &INGESTER,
    &CREATURE_ONLY_SPELL,
    &MANA_ELF,
    &SAC_MANA_CREATURE,
    &MANA_LAND,
    &BASIC_LAND_ONLY_SPELL,
    &BASIC_MANA_LAND,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Poison Ward"),
    (4, "Test Infect Lifelink"),
    (4, "Test Unlife"),
    (4, "Test Bear"),
    (4, "Test Stinger"),
    (4, "Test Counter Watcher"),
    (4, "Test Big Creature"),
    (4, "Test Vehicle"),
    (4, "Test Ingester"),
    (4, "Test Creature Only Spell"),
    (4, "Test Basic Land Only Spell"),
    (4, "Test Basic Mana Land"),
    (4, "Test Mana Elf"),
    (4, "Test Sac Mana Creature"),
    (4, "Test Mana Land"),
];

fn poison(g: &Game, who: Seat) -> u8 {
    g.s.player_counters_of(who, CounterKind::Poison)
}

fn combat_attack(g: &mut Game, attackers: &[Slot]) {
    loop {
        let d = g.decide();
        if d.kind == DecisionKind::Attacker {
            break;
        }
        g.choose(Choice(0));
    }
    for &slot in attackers {
        g.pick(Opt::Attack { slot, band: None });
        if g.current().kind == DecisionKind::AttackTarget {
            g.pick(Opt::Defender(None));
        }
    }
    if g.current().kind == DecisionKind::Attacker {
        g.pick(Opt::Done);
    }
    while g.s.turn().step() < TurnStep::EndOfCombat {
        let d = match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(_) => break,
        };
        match d.kind {
            DecisionKind::Blocker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
}

#[test]
fn cant_get_poison_counters_blocks_infect_and_keeps_existing_poison() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.s.add_player_counters(g.them, CounterKind::Poison, 2)
        .unwrap();
    g.give(g.them, NO_POISON.name, Zone::Battlefield);
    let attacker = g.give(g.me, INFECT_LIFELINK.name, Zone::Battlefield);
    let my_life_before = g.s.player(g.me).life();

    combat_attack(&mut g, &[attacker]);

    // Existing poison counters remain, infect damage gives 0 new poison and 0 life loss,
    // and lifelink still gains life for the attacker's controller.
    assert_eq!(poison(&g, g.them), 2);
    assert_eq!(g.s.player(g.them).life(), 20);
    assert_eq!(g.s.player(g.me).life(), my_life_before + 2);
}

#[test]
fn damage_as_infect_handles_simultaneous_damage_and_zero_life() {
    // A game with only UNLIFE and BEAR enables PlayerCounters and GatherDamage; one without does not.
    static UNLIFE_ONLY: CardTable = CardTable::new(&[&LAND, &UNLIFE, &BEAR]);
    const UNLIFE_DECK: &Decklist = &[(40, "Test Land"), (4, "Test Unlife"), (4, "Test Bear")];
    const PLAIN_DECK: &Decklist = &[(40, "Test Land"), (4, "Test Bear")];
    let g_cap = Game::with(&UNLIFE_ONLY, UNLIFE_DECK, Profile::EXACT);
    assert!(g_cap.t.can(Capability::PlayerCounters));
    assert!(g_cap.t.can(Capability::GatherDamage));
    let g_plain = Game::with(&UNLIFE_ONLY, PLAIN_DECK, Profile::EXACT);
    assert!(!g_plain.t.can(Capability::PlayerCounters));
    assert!(!g_plain.t.can(Capability::GatherDamage));

    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, UNLIFE.name, Zone::Battlefield);
    g.s.board().set_life(g.them, 3);
    let a1 = g.give(g.me, BEAR.name, Zone::Battlefield);
    let a2 = g.give(g.me, BEAR.name, Zone::Battlefield);

    // At 3 life, two 2/2s deal 4 simultaneous combat damage -> life goes to -1, 0 poison (CR 510.2).
    combat_attack(&mut g, &[a1, a2]);
    assert_eq!(g.s.player(g.them).life(), -1);
    assert_eq!(poison(&g, g.them), 0);

    // Now at -1 life, noncombat damage is dealt as infect -> life stays -1, 2 poison counters.
    let source = g.s.object_ref(a1);
    let mut deal = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    assert_eq!(
        damage::deal(&mut deal, source, Recipient::Player(g.them), 2, false).unwrap(),
        2
    );
    assert_eq!(g.s.player(g.them).life(), -1);
    assert_eq!(poison(&g, g.them), 2);

    // With "you can't get poison counters" also on the battlefield at -1 life, damage gives 0 life loss and 0 poison.
    g.give(g.them, NO_POISON.name, Zone::Battlefield);
    g.decide();
    let mut deal = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    assert_eq!(
        damage::deal(&mut deal, source, Recipient::Player(g.them), 2, false).unwrap(),
        2
    );
    assert_eq!(g.s.player(g.them).life(), -1);
    assert_eq!(poison(&g, g.them), 2);
}

/// The player who controlled a creature as it left gives the poison counters of the damage it deals
/// from its last known information, and not its owner (see CR 120.3b, see CR 608.2h).
#[test]
fn a_stolen_creature_that_died_gives_its_controllers_poison() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, UNLIFE.name, Zone::Battlefield);
    g.give(g.me, COUNTER_WATCHER.name, Zone::Battlefield);
    let stinger = g.give(g.them, STINGER.name, Zone::Battlefield);
    g.s.board().set_controller(stinger, g.me);
    g.s.board().set_life(g.them, 0);
    g.current();
    let permanent = g.s.permanent_at(stinger).unwrap();
    let _ = g.s.mark_damage(permanent.into(), permanent, 1, false);
    g.decide();
    assert_eq!(g.s.object(stinger).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(poison(&g, g.them), 1);
    assert_eq!(g.s.player(g.them).life(), 0);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

#[test]
fn exiled_toughness_adds_creature_pt_and_ignores_noncreature_cards() {
    let cast_and_exile = |victim_name: &str| {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let victim = g.give(g.them, victim_name, Zone::Battlefield);
        let ingester = g.give(g.me, INGESTER.name, Zone::Hand);
        g.pick(Opt::Cast {
            slot: ingester,
            face: FaceIx::FRONT,
            costs: Castings::NONE,
        });
        g.pass_both();
        // ETB trigger asks for target permanent to exile.
        if g.current().kind == DecisionKind::Target {
            g.pick_object(victim);
        }
        g.pass_both();
        g.decide();
        (g, ingester)
    };

    let (g, ingester) = cast_and_exile(BIG_CREATURE.name);
    assert_eq!(g.s.power(&g.t, ingester), 3 + 4);
    assert_eq!(g.s.toughness(&g.t, ingester), 3 + 7);

    // A noncreature card with printed P/T (such as a Vehicle) gives no bonus in exile.
    let (g2, ingester2) = cast_and_exile(VEHICLE.name);
    assert_eq!(g2.s.power(&g2.t, ingester2), 3);
    assert_eq!(g2.s.toughness(&g2.t, ingester2), 3);
}

#[test]
fn spend_only_mana_from_creatures_requires_creature_mana() {
    let cast_opt = |spell: Slot| Opt::Cast {
        slot: spell,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    let can_cast = |g: &mut Game, spell: Slot| {
        let d = g.decide();
        index_of(&d, cast_opt(spell)).is_some()
    };

    // Lands cannot cast it.
    let mut g_lands = Game::with(&CARDS, DECK, Profile::EXACT);
    g_lands.give(g_lands.me, MANA_LAND.name, Zone::Battlefield);
    g_lands.give(g_lands.me, MANA_LAND.name, Zone::Battlefield);
    let spell_lands = g_lands.give(g_lands.me, CREATURE_ONLY_SPELL.name, Zone::Hand);
    assert!(!can_cast(&mut g_lands, spell_lands));

    // One land + one creature still cannot cast {2}.
    let mut g_mixed = Game::with(&CARDS, DECK, Profile::EXACT);
    g_mixed.give(g_mixed.me, MANA_LAND.name, Zone::Battlefield);
    g_mixed.give(g_mixed.me, MANA_ELF.name, Zone::Battlefield);
    let spell_mixed = g_mixed.give(g_mixed.me, CREATURE_ONLY_SPELL.name, Zone::Hand);
    assert!(!can_cast(&mut g_mixed, spell_mixed));

    // Two mana creatures can cast it.
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, MANA_ELF.name, Zone::Battlefield);
    g.give(g.me, MANA_ELF.name, Zone::Battlefield);
    let spell = g.give(g.me, CREATURE_ONLY_SPELL.name, Zone::Hand);
    assert!(can_cast(&mut g, spell));
    g.pick(cast_opt(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);

    // Floating mana from creatures sacrificed to their own mana abilities can also cast it.
    let human = Profile {
        taps_mana: PlayerSet::EVERYONE,
        ..Profile::EXACT
    };
    let mut g2 = Game::with(&CARDS, DECK, human);
    let s1 = g2.give(g2.me, SAC_MANA_CREATURE.name, Zone::Battlefield);
    let s2 = g2.give(g2.me, SAC_MANA_CREATURE.name, Zone::Battlefield);
    let spell2 = g2.give(g2.me, CREATURE_ONLY_SPELL.name, Zone::Hand);
    assert!(can_cast(&mut g2, spell2));
    for slot in [s1, s2] {
        g2.pick(Opt::Mana {
            slot,
            color: ManaColor::Green,
        });
    }
    assert!(can_cast(&mut g2, spell2));
}

/// The mana that a creature made is what pays, even with a land's mana of the same color floating
/// beside it, so what is left pays for no second such spell.
#[test]
fn creature_mana_is_spent_first_and_only_once() {
    let human = Profile {
        taps_mana: PlayerSet::EVERYONE,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, DECK, human);
    let makers = [(MANA_ELF.name, 2), (MANA_LAND.name, 2)];
    let spells = [0; 2].map(|_: u8| g.give(g.me, CREATURE_ONLY_SPELL.name, Zone::Hand));
    let mut slots = Vec::new();
    for (name, count) in makers {
        for _ in 0..count {
            slots.push(g.give(g.me, name, Zone::Battlefield));
        }
    }
    for slot in slots {
        g.pick(Opt::Mana {
            slot,
            color: ManaColor::Green,
        });
    }
    let cast = |slot| Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    // Two of one card in a hand are offered as one.
    let d = g.decide();
    let [first, second] = match index_of(&d, cast(spells[0])) {
        Some(_) => spells,
        None => [spells[1], spells[0]],
    };
    g.pick(cast(first));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Green], 2);
    g.pass_both();
    assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
    assert!(index_of(&g.current(), cast(second)).is_none());
}

/// "Spend only mana produced by basic lands to cast this spell" (CR 106.6, 205.4a).
#[test]
fn spend_only_mana_from_basic_lands_requires_basic_land_mana() {
    let cast_opt = |spell: Slot| Opt::Cast {
        slot: spell,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    let can_cast = |g: &mut Game, spell: Slot| {
        let d = g.decide();
        index_of(&d, cast_opt(spell)).is_some()
    };

    // Nonbasic lands cannot cast it.
    let mut g_nonbasic = Game::with(&CARDS, DECK, Profile::EXACT);
    g_nonbasic.give(g_nonbasic.me, MANA_LAND.name, Zone::Battlefield);
    g_nonbasic.give(g_nonbasic.me, MANA_LAND.name, Zone::Battlefield);
    let spell = g_nonbasic.give(g_nonbasic.me, BASIC_LAND_ONLY_SPELL.name, Zone::Hand);
    assert!(!can_cast(&mut g_nonbasic, spell));

    // One basic land + one nonbasic land cannot cast {2}.
    let mut g_mixed = Game::with(&CARDS, DECK, Profile::EXACT);
    g_mixed.give(g_mixed.me, BASIC_MANA_LAND.name, Zone::Battlefield);
    g_mixed.give(g_mixed.me, MANA_LAND.name, Zone::Battlefield);
    let spell = g_mixed.give(g_mixed.me, BASIC_LAND_ONLY_SPELL.name, Zone::Hand);
    assert!(!can_cast(&mut g_mixed, spell));

    // Mana creatures cannot cast it.
    let mut g_creatures = Game::with(&CARDS, DECK, Profile::EXACT);
    g_creatures.give(g_creatures.me, MANA_ELF.name, Zone::Battlefield);
    g_creatures.give(g_creatures.me, MANA_ELF.name, Zone::Battlefield);
    let spell = g_creatures.give(g_creatures.me, BASIC_LAND_ONLY_SPELL.name, Zone::Hand);
    assert!(!can_cast(&mut g_creatures, spell));

    // Two basic lands can cast it.
    let mut g_basic = Game::with(&CARDS, DECK, Profile::EXACT);
    g_basic.give(g_basic.me, BASIC_MANA_LAND.name, Zone::Battlefield);
    g_basic.give(g_basic.me, BASIC_MANA_LAND.name, Zone::Battlefield);
    let spell = g_basic.give(g_basic.me, BASIC_LAND_ONLY_SPELL.name, Zone::Hand);
    assert!(can_cast(&mut g_basic, spell));
    g_basic.pick(cast_opt(spell));
    while g_basic.current().kind != DecisionKind::Priority {
        g_basic.choose(Choice(0));
    }
    g_basic.pass_both();
    assert_eq!(g_basic.s.object(spell).zone(), Zone::Battlefield);
}
