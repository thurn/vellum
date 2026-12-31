//! What the ability stickers of Unfinity's sheets ask of a spell's cost, of a creature's type line, of
//! its power and toughness, and of the source that protection keeps away. Each ability is the text of
//! one printed slot, on a test creature that has it as its own.
//!
//! Implements: none. The sticker that gives the ability is `effects::stickers`' to test.

use vellum_card::mana::mana;
use vellum_card::prelude::*;
use vellum_card::{ObjectAbility, SharedQuality, SpellCost, StickerId, SubtypeWords};

use super::LAND;
use super::Other as _;
use super::attack_keywords;
use super::cast::{Game, cast, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const YOURS: Filter = Filter::Whose(&Players::You);
static ANY_CREATURE: [TargetSpec; 1] = [TargetSpec::one(TargetKind::Permanent, CREATURE)];

/// Sheet 5: "Whenever you cast a spell, this creature gets +X/+X until end of turn, where X is the
/// amount of generic mana in that spell's mana cost."
static GENERIC: Amount = Amount::GenericInCost(Objects::TriggeredOn);
static SHEET_5: [Ability; 1] = [
    Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&modify(
        this(),
        &[Modification::plus_pt_by(&GENERIC, &GENERIC)],
        Duration::EndOfTurn,
    )),
];

/// Sheet 38: "Whenever this creature attacks, if it's not a Brushwagg, it gets +X/+0 until end of
/// turn, where X is the number of supertypes, card types, and subtypes it has."
static TYPE_WORDS: Amount = Amount::TypeWordCount(Objects::This);
static SHEET_38: [Ability; 1] = [whenever_attacks(&modify(
    this(),
    &[Modification::plus_pt_by(&TYPE_WORDS, &Amount::Fixed(0))],
    Duration::EndOfTurn,
))
.only_if(&Condition::Is(
    Objects::This,
    Filter::Not(&Filter::Subtype(Subtype::Brushwagg)),
))];

/// Sheet 39: "Whenever this creature attacks, tap each creature an opponent controls with the same
/// power and/or same toughness as this creature."
/// It also has "Sacrifice this creature: You gain 1 life. Activate only if it's attacking", to leave
/// with its ability waiting.
static SAME_SIZE: &[SharedQuality] = &[SharedQuality::Power, SharedQuality::Toughness];
static SHEET_39: [Ability; 2] = [
    Ability::activated(Cost::of(ManaCost::NONE, &SACRIFICE))
        .effect(&gain_life(you(), 1))
        .only_if(&Condition::Is(Objects::This, Filter::Attacking)),
    whenever_attacks(&Effect::Tap(permanents(Filter::All(&[
        CREATURE,
        Filter::Whose(&Players::EachOpponent),
        Filter::SharesOneOf(&SAME_SIZE, &Objects::This),
    ])))),
];

/// Three or more artifacts under your control.
const METALCRAFT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        YOURS,
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

macro_rules! protection {
    ($condition:expr, $from:expr) => {
        [Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: $condition,
            modifications: &[Modification::AddProtection(Protection::From(&$from))],
        })]
    };
}
/// Sheet 27: "Protection from odd mana values", and sheet 42: "Protection from even mana values".
static SHEET_27: [Ability; 1] = protection!(None, mana_value_odd());
static SHEET_42: [Ability; 1] = protection!(None, mana_value_even());
/// Sheet 40: "Metalcraft — This permanent has protection from noncreature permanents as long as you
/// control three or more artifacts."
static SHEET_40: [Ability; 1] = protection!(
    Some(METALCRAFT),
    Filter::All(&[Filter::InZone(Zone::Battlefield), Filter::Not(&CREATURE)])
);
/// Sheet 41: "Protection from creatures with two or more creature types".
static SHEET_41: [Ability; 1] = protection!(
    None,
    Filter::All(&[CREATURE, Filter::CreatureTypeCountAtLeast(2)])
);

const fn body(cost: ManaCost, power: i8, toughness: i8, abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(cost)
        .types(Types::CREATURE)
        .power_toughness(power, toughness)
        .abilities(abilities)
}
const fn typed(face: &Face, subtypes: &[Subtype]) -> Face {
    Face {
        subtypes: SubtypeWords::new(Subtypes::of(subtypes)),
        ..*face
    }
}
macro_rules! bear {
    ($name:literal, $abilities:expr) => {
        card($name, &[body(mana("{2}"), 1, 9, $abilities)])
    };
}
static COUNTS_GENERIC: CardDef = bear!("Test Elf", &SHEET_5);
static FROM_ODD: CardDef = bear!("Test Squid", &SHEET_27);
static FROM_EVEN: CardDef = bear!("Test Angel", &SHEET_42);
static FROM_THINGS: CardDef = bear!("Test Ogre", &SHEET_40);
static FROM_TYPED: CardDef = bear!("Test Sliver", &SHEET_41);
static HUNTER: CardDef = card("Test Hunter", &[body(mana("{2}"), 3, 7, &SHEET_39)]);

/// A Legendary Artifact Creature — Human Soldier: five words.
static PANTS: CardDef = card(
    "Test Pants",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        supertypes: Supertypes::LEGENDARY,
        ..typed(
            &body(mana("{2}"), 1, 1, &SHEET_38),
            &[Subtype::Human, Subtype::Soldier],
        )
    }],
);
static BRUSHWAGG: CardDef = card(
    "Test Brushwagg",
    &[typed(
        &body(mana("{2}"), 1, 1, &SHEET_38),
        &[Subtype::Brushwagg],
    )],
);

/// "Creatures you control are [type] in addition to their other creature types."
macro_rules! adaptation {
    ($name:literal, $subtype:expr) => {
        card(
            $name,
            &[Face::EMPTY
                .types(Types::ENCHANTMENT)
                .abilities(&[Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[CREATURE, YOURS])),
                    condition: None,
                    modifications: &[Modification::AddSubtype($subtype)],
                })])],
        )
    };
}
/// "Creatures you control are lands and lose all other card types", as Imprisoned in the
/// Moon makes one.
static TO_LANDS: CardDef = card(
    "Test Moon",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[CREATURE, YOURS])),
            condition: None,
            modifications: &[Modification::SetTypes(Types::LAND)],
        })])],
);
static TO_WAGG: CardDef = adaptation!("Test Wagg Adaptation", Subtype::Brushwagg);
static TO_GOBLIN: CardDef = adaptation!("Test Goblin Adaptation", Subtype::Goblin);
static TO_HUMAN: CardDef = adaptation!("Test Human Adaptation", Subtype::Human);

static SIZE_4_5: CardDef = card("Test 4/5", &[body(mana("{2}"), 4, 5, &[])]);
static SIZE_2_1: CardDef = card("Test 2/1", &[body(mana("{2}"), 2, 1, &[])]);
static SIZE_4_1: CardDef = card("Test 4/1", &[body(mana("{2}"), 4, 1, &[])]);
static SIZE_1_4: CardDef = card("Test 1/4", &[body(mana("{2}"), 1, 4, &[])]);
static SIZE_3_9: CardDef = card("Test 3/9", &[body(mana("{2}"), 3, 9, &[])]);

const PING: Effect = Effect::DealDamage {
    to: Recipients::Permanents(target()),
    amount: Amount::Fixed(1),
};
static SACRIFICE: [CostPart; 1] = [CostPart::This(CostAction::Sacrifice)];
static EXILE: [CostPart; 1] = [CostPart::This(CostAction::Exile)];
/// "{0}: This deals 1 damage to target creature."
static PINGS: [Ability; 1] = [Ability::activated(Cost::NONE)
    .targeting(&ANY_CREATURE)
    .effect(&PING)];

static ONE_TYPE: CardDef = card(
    "Test Goblin",
    &[typed(&body(mana("{3}"), 1, 9, &PINGS), &[Subtype::Goblin])],
);
/// A Goblin with "Sacrifice this creature: It deals 1 damage to each creature."
static BOMBER: CardDef = card(
    "Test Bomber",
    &[typed(
        &body(
            mana("{3}"),
            1,
            9,
            &[
                Ability::activated(Cost::of(ManaCost::NONE, &SACRIFICE)).effect(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(permanents(CREATURE)),
                        amount: Amount::Fixed(1),
                    },
                ),
            ],
        ),
        &[Subtype::Goblin],
    )],
);
static TWO_TYPES: CardDef = card(
    "Test Goblin Scout",
    &[typed(
        &body(mana("{4}"), 1, 9, &PINGS),
        &[Subtype::Goblin, Subtype::Scout],
    )],
);
static CHANGELING: CardDef = card(
    "Test Changeling",
    &[Face {
        subtypes: SubtypeWords::new(Subtypes::every(Types::CREATURE)),
        keywords: Keywords::CHANGELING,
        ..body(mana("{3}"), 1, 9, &PINGS)
    }],
);
/// An artifact with the ping, and one for "Sacrifice this artifact".
static RELIC: CardDef = card(
    "Test Relic",
    &[Face::EMPTY
        .cost(mana("{3}"))
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE)
                .targeting(&ANY_CREATURE)
                .effect(&PING),
            Ability::activated(Cost::of(ManaCost::NONE, &SACRIFICE))
                .targeting(&ANY_CREATURE)
                .effect(&PING),
        ])],
);
/// An artifact card with the ping for "Exile this card from your graveyard".
static BURIED: CardDef = card(
    "Test Buried",
    &[Face::EMPTY
        .cost(mana("{3}"))
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::of(ManaCost::NONE, &EXILE))
            .targeting(&ANY_CREATURE)
            .effect(&PING)
            .in_graveyard()])],
);
/// A kindred instant with two creature types, which is no creature.
static KINDRED: CardDef = card(
    "Test Kindred",
    &[typed(
        &Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::INSTANT.union(Types::KINDRED))
            .abilities(&[Ability::spell().targeting(&ANY_CREATURE).effect(&PING)]),
        &[Subtype::Goblin, Subtype::Scout],
    )],
);

macro_rules! sorcery {
    ($name:literal, $cost:literal) => {
        card(
            $name,
            &[Face::EMPTY
                .cost(mana($cost))
                .types(Types::SORCERY)
                .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
        )
    };
}
static BLAZE: CardDef = sorcery!("Test Blaze", "{X}{2}{W}");
static DOUBLED: CardDef = sorcery!("Test Doubled", "{X}{X}{1}");
static COLORED: CardDef = sorcery!("Test Colored", "{W}{W/U}");
static TWOBRID: CardDef = sorcery!("Test Twobrid", "{1}{2/W}");
/// "Counter target spell."
static STOP: CardDef = card(
    "Test Stop",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))])],
);
/// "Spells you cast cost {2} less to cast."
static LESS: CardDef = card(
    "Test Less",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &COUNTS_GENERIC,
    &FROM_ODD,
    &FROM_EVEN,
    &FROM_THINGS,
    &FROM_TYPED,
    &HUNTER,
    &PANTS,
    &BRUSHWAGG,
    &TO_LANDS,
    &TO_WAGG,
    &TO_GOBLIN,
    &TO_HUMAN,
    &SIZE_4_5,
    &SIZE_2_1,
    &SIZE_4_1,
    &SIZE_1_4,
    &SIZE_3_9,
    &ONE_TYPE,
    &BOMBER,
    &TWO_TYPES,
    &CHANGELING,
    &RELIC,
    &BURIED,
    &KINDRED,
    &BLAZE,
    &DOUBLED,
    &COLORED,
    &TWOBRID,
    &STOP,
    &LESS,
]);

fn game(deck: &Decklist) -> Game {
    Game::with(&CARDS, deck, Profile::EXACT)
}

fn size(g: &mut Game, slot: Slot) -> (i64, i64) {
    g.current();
    (
        i64::from(g.s.power(&g.t, slot)),
        i64::from(g.s.toughness(&g.t, slot)),
    )
}

/// The power and toughness of the sheet 5 creature, printed 1/9, once its trigger on `spell`, cast
/// for `x` with `lands` lands, has resolved. The spell costs {2} less if `less`.
fn after_casting(spell: &CardDef, lands: usize, x: Option<u8>, less: bool) -> (i64, i64) {
    let mut g = game(&[
        (12, LAND.name),
        (1, COUNTS_GENERIC.name),
        (1, LESS.name),
        (2, spell.name),
    ]);
    let me = g.me;
    let elf = g.give(me, COUNTS_GENERIC.name, Zone::Battlefield);
    if less {
        g.give(me, LESS.name, Zone::Battlefield);
    }
    for _ in 0..lands {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let card = g.give(me, spell.name, Zone::Hand);
    g.pick(cast(card));
    if let Some(x) = x
        && g.current().kind == DecisionKind::X
    {
        g.pick(Opt::Number(x));
    }
    assert_eq!(g.s.stack().len(), 2, "the spell and the trigger");
    g.pass_both();
    size(&mut g, elf)
}

/// CR 107.4b: "Numerical symbols (such as {1}) and variable symbols (such as {X}) represent generic
/// mana in costs." A reduction lowers what is paid, and the mana cost stays what it was (CR 202.1).
#[test]
fn generic_mana_counts_the_announced_x_whatever_the_spell_was_paid_for() {
    assert_eq!(after_casting(&BLAZE, 6, Some(3), false), (6, 14));
    // Four lands pay for X of 3 with {2} off.
    assert_eq!(after_casting(&BLAZE, 4, Some(3), true), (6, 14));
    // Each {X} is the number announced.
    assert_eq!(after_casting(&DOUBLED, 5, Some(2), false), (6, 14));
}

/// CR 107.4e: a hybrid symbol is a colored one, and {2/W} is one symbol.
#[test]
fn colored_and_hybrid_symbols_are_no_generic_mana() {
    assert_eq!(after_casting(&COLORED, 2, None, false), (1, 9));
    assert_eq!(after_casting(&TWOBRID, 2, None, false), (2, 10));
}

/// CR 608.2h: a spell that was countered first is read as it last was, with its X.
#[test]
fn a_countered_spells_generic_mana_still_counts() {
    let mut g = game(&[
        (12, LAND.name),
        (1, COUNTS_GENERIC.name),
        (1, BLAZE.name),
        (1, STOP.name),
    ]);
    let (me, them) = (g.me, g.them);
    let elf = g.give(me, COUNTS_GENERIC.name, Zone::Battlefield);
    for _ in 0..4 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let blaze = g.give(me, BLAZE.name, Zone::Hand);
    let stop = g.give(them, STOP.name, Zone::Hand);
    g.pick(cast(blaze));
    if g.current().kind == DecisionKind::X {
        g.pick(Opt::Number(1));
    }
    g.choose(Choice(0));
    g.pick(cast(stop));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(blaze);
    }
    g.pass_both();
    assert_eq!(g.s.object(blaze).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(size(&mut g, elf), (4, 12));
}

const COMBAT_DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Pants"),
    (2, "Test Brushwagg"),
    (1, "Test Moon"),
    (2, "Test Wagg Adaptation"),
    (2, "Test Goblin Adaptation"),
    (2, "Test Human Adaptation"),
    (2, "Test Hunter"),
    (2, "Test 4/5"),
    (2, "Test 2/1"),
    (2, "Test 4/1"),
    (2, "Test 1/4"),
    (2, "Test 3/9"),
];

#[test]
fn an_attacker_gets_power_for_each_word_of_its_type_line() {
    let mut g = attack_keywords::Game::of(&CARDS, COMBAT_DECK);
    let me = g.me;
    let pants = g.put(me, PANTS.name);
    assert_eq!(g.attack(&[pants]), 1);
    g.resolve(None);
    assert_eq!(g.pt(pants), (6, 1));
}

/// The count is of the types after the layers, each once: it is a Human already.
#[test]
fn a_type_that_an_effect_adds_counts_once() {
    let mut g = attack_keywords::Game::of(&CARDS, COMBAT_DECK);
    let me = g.me;
    let pants = g.put(me, PANTS.name);
    g.put(me, TO_GOBLIN.name);
    g.put(me, TO_HUMAN.name);
    assert_eq!(g.attack(&[pants]), 1);
    g.resolve(None);
    assert_eq!(g.pt(pants), (7, 1));
}

/// CR 603.4: the condition is asked as the creature attacks and again as the ability resolves.
#[test]
fn a_brushwagg_gets_nothing_and_neither_does_one_that_became_a_brushwagg() {
    let mut g = attack_keywords::Game::of(&CARDS, COMBAT_DECK);
    let me = g.me;
    let wagg = g.put(me, BRUSHWAGG.name);
    let pants = g.put(me, PANTS.name);
    assert_eq!(g.attack(&[wagg, pants]), 1, "a Brushwagg doesn't trigger");
    g.put(me, TO_WAGG.name);
    g.resolve(None);
    assert_eq!((g.pt(wagg), g.pt(pants)), ((1, 1), (1, 1)));
}

/// What happens to the attacker once its ability has triggered.
#[derive(Clone, Copy)]
enum After {
    Stays,
    Leaves,
    BecomesALand,
}

/// Which of a 4/5, a 2/1, a 4/1, a 1/4 and a 3/9 of the opponent's and a 4/1 of the player's the
/// attack of the sheet 39 creature taps. It has its sheet's 4/1 sticker if `stickered`, and is
/// sacrificed, or made a land, with its ability waiting if `after` says so.
fn tapped_by_the_hunter(stickered: bool, after: After) -> [bool; 6] {
    let mut g = attack_keywords::Game::of(&CARDS, COMBAT_DECK);
    let me = g.me;
    let hunter = g.put(me, HUNTER.name);
    let them = me.other();
    let theirs = [&SIZE_4_5, &SIZE_2_1, &SIZE_4_1, &SIZE_1_4, &SIZE_3_9]
        .map(|creature| g.put(them, creature.name));
    let mine = g.put(me, SIZE_4_1.name);
    if stickered {
        g.s.give_sheet(me, SheetId::new(39)).unwrap();
        let (card, object) = (
            g.s.definition(hunter).record(&g.t).0,
            g.s.object_ref(hunter),
        );
        let sticker = StickerId { sheet: 0, slot: 8 };
        g.s.put_sticker(card, object, sticker, 0).unwrap();
    }
    assert_eq!(g.attack(&[hunter]), 1);
    match after {
        After::Stays => (),
        After::Leaves => {
            let d = g.decide();
            let sacrifice = Opt::Activate {
                slot: hunter,
                ability: ObjectAbility::own(0),
            };
            g.choose(&d, sacrifice);
            assert_eq!(g.s.object(hunter).zone(), Zone::Graveyard);
        }
        After::BecomesALand => {
            g.put(me, TO_LANDS.name);
        }
    }
    g.resolve(None);
    let [a, b, c, d, e] = theirs;
    [a, b, c, d, e, mine].map(|slot| g.s.object(slot).is_tapped())
}

/// The same power or the same toughness is enough, and a 1/4 has neither of a 4/1.
#[test]
fn an_attack_taps_opposing_creatures_of_the_same_power_or_toughness() {
    // Printed 3/7.
    assert_eq!(
        tapped_by_the_hunter(false, After::Stays),
        [false, false, false, false, true, false]
    );
    // 4/1 by the sticker, which sets both in layer 7b (CR 613.4b).
    let as_4_1 = [true, true, true, false, false, false];
    assert_eq!(tapped_by_the_hunter(true, After::Stays), as_4_1);
    // CR 608.2h: as it last was.
    assert_eq!(tapped_by_the_hunter(true, After::Leaves), as_4_1);
    // CR 208.3: a permanent that is no creature has no power or toughness.
    assert_eq!(tapped_by_the_hunter(true, After::BecomesALand), [false; 6]);
}

const PROTECTION_DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Squid"),
    (2, "Test Angel"),
    (2, "Test Ogre"),
    (2, "Test Sliver"),
    (2, "Test Goblin"),
    (1, "Test Bomber"),
    (2, "Test Goblin Scout"),
    (2, "Test Changeling"),
    (5, "Test Relic"),
    (2, "Test Buried"),
    (2, "Test Kindred"),
    (2, "Test Human Adaptation"),
];

/// Whether `blocker` may block `attacker`, attacking its controller's opponent.
fn may_block(g: &mut Game, attacker: Slot, blocker: Slot) -> bool {
    g.current();
    if !g.s.object(attacker).is_attacking() {
        g.s.declare_attacker(g.s.permanent_at(attacker).unwrap(), g.them);
    }
    crate::facade::combat::can_block(&g.s, &g.t, blocker, attacker)
}

/// Announces ability `index` of `source` and says whether it may target `at`. It is aimed there if
/// it may, and otherwise at `other`.
fn aims(g: &mut Game, source: Slot, index: u8, at: Slot, other: Slot) -> bool {
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(index),
    });
    aim(g, at, other)
}

fn aim(g: &mut Game, at: Slot, other: Slot) -> bool {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target, "{d:?}");
    let offered = object_index(&d, at).is_some();
    g.pick_object(if offered { at } else { other });
    offered
}

fn damage(g: &Game, slot: Slot) -> i64 {
    i64::from(g.s.object(slot).damage())
}

/// Two more creatures that anything may target, so that a target is always asked for.
fn bystanders(g: &mut Game) -> Slot {
    let them = g.them;
    g.give(them, CHANGELING.name, Zone::Battlefield);
    g.give(them, ONE_TYPE.name, Zone::Battlefield)
}

/// Mana values 3 and 4 block and target the creature that has no protection from them.
#[test]
fn parity_of_a_mana_value_decides_blocks_and_targets() {
    for (protected, odd) in [(&FROM_ODD, true), (&FROM_EVEN, false)] {
        let mut g = game(PROTECTION_DECK);
        let (me, them) = (g.me, g.them);
        let creature = g.give(me, protected.name, Zone::Battlefield);
        let three = g.give(them, CHANGELING.name, Zone::Battlefield);
        let four = g.give(them, TWO_TYPES.name, Zone::Battlefield);
        assert_eq!(may_block(&mut g, creature, three), !odd);
        assert_eq!(may_block(&mut g, creature, four), odd);

        let mut g = game(PROTECTION_DECK);
        let me = g.me;
        let creature = g.give(me, protected.name, Zone::Battlefield);
        let other = bystanders(&mut g);
        let three = g.give(me, CHANGELING.name, Zone::Battlefield);
        let four = g.give(me, TWO_TYPES.name, Zone::Battlefield);
        assert_eq!(aims(&mut g, three, 0, creature, other), !odd);
        g.pass_both();
        assert_eq!(aims(&mut g, four, 0, creature, other), odd);
        g.pass_both();
        assert_eq!(damage(&g, creature), 1);
        // CR 202.3a: a mana value of 0 is even.
        let spell = g.give(me, KINDRED.name, Zone::Hand);
        g.pick(cast(spell));
        assert_eq!(aim(&mut g, creature, other), odd);
    }
}

/// CR 702.16a: a creature of two types, or of every type, is such a source. A creature of one type
/// is none until an effect gives it another, and a kindred instant is no creature.
#[test]
fn a_creature_with_two_creature_types_neither_blocks_nor_targets_it() {
    let mut g = game(PROTECTION_DECK);
    let (me, them) = (g.me, g.them);
    let creature = g.give(me, FROM_TYPED.name, Zone::Battlefield);
    let one = g.give(them, ONE_TYPE.name, Zone::Battlefield);
    let two = g.give(them, TWO_TYPES.name, Zone::Battlefield);
    let every = g.give(them, CHANGELING.name, Zone::Battlefield);
    assert!(may_block(&mut g, creature, one));
    assert!(!may_block(&mut g, creature, two));
    assert!(!may_block(&mut g, creature, every));
    // It is a Goblin Human now.
    g.give(them, TO_HUMAN.name, Zone::Battlefield);
    assert!(!may_block(&mut g, creature, one));

    let mut g = game(PROTECTION_DECK);
    let me = g.me;
    let creature = g.give(me, FROM_TYPED.name, Zone::Battlefield);
    let other = bystanders(&mut g);
    let one = g.give(me, ONE_TYPE.name, Zone::Battlefield);
    let two = g.give(me, TWO_TYPES.name, Zone::Battlefield);
    let spell = g.give(me, KINDRED.name, Zone::Hand);
    assert!(aims(&mut g, one, 0, creature, other));
    g.pass_both();
    assert!(!aims(&mut g, two, 0, creature, other));
    g.pass_both();
    g.pick(cast(spell));
    assert!(aim(&mut g, creature, other));
    g.pass_both();
    assert_eq!(damage(&g, creature), 2);
    // Aimed while it had one type: the target is illegal as the ability resolves (CR 608.2b).
    assert!(aims(&mut g, one, 0, creature, other));
    g.give(me, TO_HUMAN.name, Zone::Battlefield);
    g.pass_both();
    assert_eq!(damage(&g, creature), 2);
}

fn artifacts(g: &mut Game, player: Seat, count: usize) {
    for _ in 0..count {
        g.give(player, RELIC.name, Zone::Battlefield);
    }
}

/// The artifact whose abilities are offered: of several alike, only one is.
fn offered_relic(g: &mut Game) -> Slot {
    let d = g.current();
    (d.candidates.options())
        .find_map(|opt| match opt {
            Opt::Activate { slot, .. } if g.s.definition_name(&g.t, slot) == RELIC.name => {
                Some(slot)
            }
            _ => None,
        })
        .expect("an artifact with an ability")
}

/// CR 110.1: "A permanent is a card or token on the battlefield." A creature, a spell and a card in a
/// graveyard are no noncreature permanents.
#[test]
fn metalcraft_protects_from_noncreature_permanents_alone() {
    let mut g = game(PROTECTION_DECK);
    let me = g.me;
    let creature = g.give(me, FROM_THINGS.name, Zone::Battlefield);
    let other = bystanders(&mut g);
    let goblin = g.give(me, TWO_TYPES.name, Zone::Battlefield);
    artifacts(&mut g, me, 2);
    let relic = offered_relic(&mut g);
    assert!(aims(&mut g, relic, 0, creature, other), "two artifacts");
    g.pass_both();
    assert_eq!(damage(&g, creature), 1);
    artifacts(&mut g, me, 1);
    let relic = offered_relic(&mut g);
    assert!(!aims(&mut g, relic, 0, creature, other));
    g.pass_both();
    assert!(aims(&mut g, goblin, 0, creature, other));
    g.pass_both();
    let spell = g.give(me, KINDRED.name, Zone::Hand);
    g.pick(cast(spell));
    assert!(aim(&mut g, creature, other));
    g.pass_both();
    assert_eq!(damage(&g, creature), 3);
}

/// A source that left as its cost was paid is what it last was (CR 608.2h): a sacrificed artifact
/// was a permanent, and an artifact card exiled from a graveyard was none.
#[test]
fn a_source_that_left_was_a_permanent_only_if_it_was_on_the_battlefield() {
    for buried in [false, true] {
        let mut g = game(PROTECTION_DECK);
        let me = g.me;
        let creature = g.give(me, FROM_THINGS.name, Zone::Battlefield);
        let other = bystanders(&mut g);
        // Two artifacts while the ability is aimed.
        artifacts(&mut g, me, 2);
        let (source, index) = if buried {
            (g.give(me, BURIED.name, Zone::Graveyard), 0)
        } else {
            (offered_relic(&mut g), 1)
        };
        assert!(aims(&mut g, source, index, creature, other));
        assert_ne!(g.s.object(source).zone(), Zone::Battlefield);
        artifacts(&mut g, me, 2);
        g.pass_both();
        assert_eq!(damage(&g, creature), i64::from(buried));
    }
}

/// Damage from a sacrificed Goblin is from a creature of the types it last had: two while an effect
/// made it a Human as well, though the card in the graveyard has one.
#[test]
fn a_sacrificed_creature_had_the_types_it_last_had() {
    for human in [false, true] {
        let mut g = game(PROTECTION_DECK);
        let me = g.me;
        let creature = g.give(me, FROM_TYPED.name, Zone::Battlefield);
        let other = bystanders(&mut g);
        let bomber = g.give(me, BOMBER.name, Zone::Battlefield);
        if human {
            g.give(me, TO_HUMAN.name, Zone::Battlefield);
        }
        g.pick(Opt::Activate {
            slot: bomber,
            ability: ObjectAbility::own(0),
        });
        assert_eq!(g.s.object(bomber).zone(), Zone::Graveyard);
        g.pass_both();
        assert_eq!(damage(&g, other), 1);
        assert_eq!(damage(&g, creature), i64::from(!human));
    }
}
