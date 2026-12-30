//! A cost that only mana from one subtype of permanent pays (`CastingOption::AlternativeFrom`), and
//! abilities that read the mana spent to activate them (`Condition::ActivationSpentFrom`,
//! `PaidAmount::ActivationColorsSpent`). See [CR 106.3]: "If mana is produced by an ability, the source
//! of that mana is the source of that ability".
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, Added, AlsoPays, Amount, CardDef, CastingOption, Castings, Colors, Comparison,
    Condition, Cost, CostPart, Effect, Face, FaceIx, Filter, Governed, Keywords, ManaChange,
    ManaColor, ManaRestriction, ManaSet, ObjectAbility, PaidAmount, Players, RuleChange, Subtype,
    Subtypes, Tapped, Types, When, ZoneSet, card, mana,
};

use super::cast::{Game, index_of};
use super::events::resolve_all;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Payment, PlayerSet, Profile};

/// {2}{R}{G}, or {R}{G} with mana from Treasures alone.
static RHOX: CardDef = card(
    "Test Rhox",
    &[Face::EMPTY
        .cost(mana("{2}{R}{G}"))
        .types(Types::ENCHANTMENT)
        .casting(&[CastingOption::AlternativeFrom {
            cost: mana("{R}{G}"),
            from: Subtype::Treasure,
        }])],
);

const ANY: ManaSet = ManaSet::any_color(1);
const TREASURE_FACE: Face = Face::EMPTY
    .types(Types::ARTIFACT)
    .subtypes(Subtypes::of(&[Subtype::Treasure]));

/// "{T}, Sacrifice this artifact: Add one mana of any color."
static TREASURE: CardDef = card(
    "Test Treasure",
    &[TREASURE_FACE.abilities(&[Ability::mana(
        Cost::of(mana("{0}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        ANY,
    )])],
);

static CASTS_ENCHANTMENTS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ENCHANTMENT),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

/// "{T}: Add one mana of any color. Spend this mana only to cast an enchantment spell."
static SHRINE: CardDef = card(
    "Test Shrine",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ANY).spent_only(&CASTS_ENCHANTMENTS)])],
);

/// "{T}: Add one mana of any color."
static LAND: CardDef = card(
    "Test Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ANY)])],
);

static RED: CardDef = card(
    "Test Red Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);

static ADDS_GREEN: ManaChange = ManaChange::Adds {
    tapped: Tapped::Your(Filter::Types(Types::ARTIFACT)),
    added: Added::Of(ManaSet::one(ManaColor::Green)),
    produced: None,
};

/// "Whenever you tap an artifact for mana, add an additional {G}."
static FLARE: CardDef = card(
    "Test Flare",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ADDS_GREEN)])],
);

/// "Enchantment spells you cast have convoke."
static CONVOKER: CardDef = card(
    "Test Convoker",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GrantPayment {
                spells: Filter::Types(Types::ENCHANTMENT),
                keyword: Keywords::CONVOKE,
            },
            when: When::AsUsual,
        })])],
);

/// A red 1/1 creature.
static GOBLIN: CardDef = card(
    "Test Goblin",
    &[Face {
        types: Types::CREATURE,
        colors: Colors::RED,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

const TEN: Effect = gain_life(you(), 10);
const ONE: Effect = gain_life(you(), 1);

/// "{R}{G}: You gain 1 life. If mana from a Treasure was spent to activate this ability, you gain 10
/// life instead."
static FIXER: CardDef = card(
    "Test Fixer",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::of(mana("{R}{G}"), &[])).effect(&Effect::If {
                condition: Condition::ActivationSpentFrom(Subtype::Treasure),
                then: &TEN,
                otherwise: Some(&ONE),
            }),
        ])],
);

/// "{3}: You gain 1 life. If exactly three colors of mana were spent to activate this ability, you
/// gain 10 life instead."
static PARAGON: CardDef = card(
    "Test Paragon",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::of(mana("{3}"), &[])).effect(&Effect::If {
                condition: Condition::Compare(
                    Amount::Paid(PaidAmount::ActivationColorsSpent),
                    Comparison::Equal,
                    Amount::Fixed(3),
                ),
                then: &TEN,
                otherwise: Some(&ONE),
            }),
        ])],
);

/// "{3}: You gain 1 life plus 1 life for each mana from Treasures spent to activate this ability."
static COUNTER: CardDef = card(
    "Test Counter",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::of(mana("{3}"), &[])).effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Plus(
                    1,
                    &Amount::Paid(PaidAmount::ActivationManaFrom(Subtype::Treasure)),
                ),
            }),
        ])],
);

static CARDS: CardTable = CardTable::new(&[
    &RHOX, &TREASURE, &SHRINE, &LAND, &RED, &FIXER, &PARAGON, &COUNTER,
]);
const DECK: &Decklist = &[
    (4, "Test Rhox"),
    (12, "Test Treasure"),
    (4, "Test Shrine"),
    (12, "Test Land"),
    (8, "Test Red Land"),
    (4, "Test Fixer"),
    (4, "Test Paragon"),
    (4, "Test Counter"),
];

static FLARING: CardTable = CardTable::new(&[&RHOX, &TREASURE, &LAND, &FLARE]);
const FLARING_DECK: &Decklist = &[
    (4, "Test Rhox"),
    (16, "Test Treasure"),
    (16, "Test Land"),
    (4, "Test Flare"),
];

static CONVOKING: CardTable = CardTable::new(&[&RHOX, &TREASURE, &LAND, &CONVOKER, &GOBLIN]);
const CONVOKING_DECK: &Decklist = &[
    (4, "Test Rhox"),
    (8, "Test Treasure"),
    (16, "Test Land"),
    (4, "Test Convoker"),
    (8, "Test Goblin"),
];

const HUMAN: Profile = Profile {
    taps_mana: PlayerSet::EVERYONE,
    ..Profile::EXACT
};
const GREEDY: Profile = Profile {
    payment: Payment::Greedy,
    ..Profile::EXACT
};
const PROFILES: [Profile; 3] = [Profile::EXACT, GREEDY, HUMAN];

fn with(cards: &'static CardTable, deck: &Decklist, profile: Profile, names: &[&str]) -> Game {
    let mut g = Game::with(cards, deck, profile);
    for name in names {
        g.give(g.me, name, Zone::Battlefield);
    }
    g
}

/// The cast of `slot` for its alternative cost.
fn from_treasures(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    index_of(&d, opt).is_some()
}

/// Answers every question of the cast or activation begun with `opt` with its first option.
fn takes(g: &mut Game, opt: Opt) {
    g.pick(opt);
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
}

fn count(g: &Game, name: &str, tapped: bool) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| {
            g.s.definition_name(&g.t, slot) == name && g.s.object(slot).is_tapped() == tapped
        })
        .count()
}

fn float(g: &mut Game, name: &str, color: ManaColor) {
    g.current();
    let slot = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.definition_name(&g.t, slot) == name && !g.s.object(slot).is_tapped())
        .expect("an untapped source");
    let permanent = g.s.permanent_at(slot).unwrap();
    crate::facade::mana::activate(&mut g.s, &g.t, &mut g.x.events, permanent, color).unwrap();
}

#[test]
fn only_treasures_pay_the_alternative_cost() {
    for profile in PROFILES {
        for (names, payable) in [
            (&[TREASURE.name, TREASURE.name][..], true),
            (
                &[TREASURE.name, TREASURE.name, LAND.name, SHRINE.name],
                true,
            ),
            (&[TREASURE.name, LAND.name, LAND.name, SHRINE.name], false),
            (&[SHRINE.name, SHRINE.name, LAND.name], false),
        ] {
            let mut g = with(&CARDS, DECK, profile, names);
            let spell = g.give(g.me, RHOX.name, Zone::Hand);
            let cast = from_treasures(spell);
            assert_eq!(offered(&mut g, cast), payable, "{profile:?} {names:?}");
            if payable {
                takes(&mut g, cast);
                assert_eq!(count(&g, TREASURE.name, false), 0);
                assert_eq!(count(&g, LAND.name, true), 0);
                assert_eq!(count(&g, SHRINE.name, true), 0);
                assert!(g.s.spell(g.s.object_ref(spell)).is_some());
            }
        }
    }
}

/// The spell's own mana cost is paid with any mana.
#[test]
fn any_mana_pays_the_mana_cost() {
    let mut g = with(&CARDS, DECK, Profile::EXACT, &[LAND.name; 4]);
    let spell = g.give(g.me, RHOX.name, Zone::Hand);
    assert!(g.offers_cast(spell));
    assert!(!offered(&mut g, from_treasures(spell)));
    takes(&mut g, super::cast::cast(spell));
    assert_eq!(count(&g, LAND.name, true), 4);
}

/// Mana already in the pool pays if a Treasure made it, and is told from other mana of its color.
#[test]
fn floating_mana_pays_where_a_treasure_made_it() {
    for profile in PROFILES {
        let mut g = with(
            &CARDS,
            DECK,
            profile,
            &[TREASURE.name, TREASURE.name, LAND.name, LAND.name],
        );
        let spell = g.give(g.me, RHOX.name, Zone::Hand);
        float(&mut g, LAND.name, ManaColor::Red);
        float(&mut g, LAND.name, ManaColor::Green);
        float(&mut g, TREASURE.name, ManaColor::Red);
        assert!(offered(&mut g, from_treasures(spell)));
        takes(&mut g, from_treasures(spell));
        let mana = g.s.player(g.me).mana();
        assert_eq!((mana[ManaColor::Red], mana[ManaColor::Green]), (1, 1));
        assert!(g.s.player(g.me).marked_mana().is_empty());
    }
    let mut g = with(&CARDS, DECK, Profile::EXACT, &[TREASURE.name, LAND.name]);
    let spell = g.give(g.me, RHOX.name, Zone::Hand);
    float(&mut g, LAND.name, ManaColor::Red);
    float(&mut g, TREASURE.name, ManaColor::Red);
    assert!(!offered(&mut g, from_treasures(spell)));
}

/// Mana that another effect adds as a Treasure is tapped is not the Treasure's (see CR 605.1b).
#[test]
fn mana_added_beside_a_treasures_does_not_pay() {
    for profile in PROFILES {
        for (treasures, payable) in [(1, false), (2, true)] {
            let mut g = with(&FLARING, FLARING_DECK, profile, &[FLARE.name]);
            for _ in 0..treasures {
                g.give(g.me, TREASURE.name, Zone::Battlefield);
            }
            let spell = g.give(g.me, RHOX.name, Zone::Hand);
            let cast = from_treasures(spell);
            assert_eq!(offered(&mut g, cast), payable, "{profile:?} {treasures}");
            if payable {
                takes(&mut g, cast);
                assert_eq!(count(&g, TREASURE.name, false), 0);
                assert_eq!(g.s.player(g.me).mana()[ManaColor::Green], 2);
            }
        }
    }
}

/// A creature tapped for convoke pays in place of mana, and what mana is left must still come from
/// Treasures (see CR 702.51a).
#[test]
fn convoke_pays_beside_treasures_and_not_beside_lands() {
    for profile in PROFILES {
        for (names, payable) in [
            (&[LAND.name, LAND.name][..], false),
            (&[GOBLIN.name, LAND.name], false),
            (&[GOBLIN.name, TREASURE.name, LAND.name], true),
        ] {
            let mut g = with(&CONVOKING, CONVOKING_DECK, profile, &[CONVOKER.name]);
            for name in names {
                g.give(g.me, name, Zone::Battlefield);
            }
            let spell = g.give(g.me, RHOX.name, Zone::Hand);
            let cast = from_treasures(spell);
            assert_eq!(offered(&mut g, cast), payable, "{profile:?} {names:?}");
            if payable {
                takes(&mut g, cast);
                assert_eq!(count(&g, GOBLIN.name, true), 1);
                assert_eq!(count(&g, TREASURE.name, false), 0);
                assert_eq!(count(&g, LAND.name, true), 0);
            }
        }
    }
}

/// How much life the first ability of the permanent named `source` gains.
fn gained(g: &mut Game, source: &str) -> i64 {
    let slot = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.definition_name(&g.t, slot) == source)
        .unwrap();
    let before = g.s.player(g.me).life();
    takes(
        g,
        Opt::Activate {
            slot,
            ability: ObjectAbility::own(0),
        },
    );
    resolve_all(&g.t, &mut g.s, &mut g.x);
    i64::from(g.s.player(g.me).life() - before)
}

#[test]
fn an_ability_reads_whether_a_treasures_mana_activated_it() {
    for profile in PROFILES {
        for (names, life) in [
            (&[RED.name, TREASURE.name][..], 10),
            (&[TREASURE.name, TREASURE.name], 10),
            (&[RED.name, LAND.name], 1),
        ] {
            let mut g = with(&CARDS, DECK, profile, names);
            g.give(g.me, FIXER.name, Zone::Battlefield);
            assert_eq!(gained(&mut g, FIXER.name), life, "{profile:?} {names:?}");
        }
        // The Treasure was sacrificed for mana before the activation began.
        let mut g = with(&CARDS, DECK, profile, &[RED.name, TREASURE.name, LAND.name]);
        g.give(g.me, FIXER.name, Zone::Battlefield);
        float(&mut g, TREASURE.name, ManaColor::Green);
        assert_eq!(gained(&mut g, FIXER.name), 10, "{profile:?}");
    }
}

/// Two activations are read apart, and neither is told from the other's mana.
#[test]
fn each_activation_reads_its_own_mana() {
    let mut g = with(
        &CARDS,
        DECK,
        Profile::EXACT,
        &[FIXER.name, RED.name, TREASURE.name],
    );
    assert_eq!(gained(&mut g, FIXER.name), 10);
    for name in [RED.name, LAND.name] {
        g.give(g.me, name, Zone::Battlefield);
    }
    assert_eq!(gained(&mut g, FIXER.name), 1);
}

#[test]
fn an_ability_counts_the_colors_that_activated_it() {
    for profile in PROFILES {
        // Any three colors are the most that {3} can count, and a payment takes the most.
        let mut g = with(&CARDS, DECK, profile, &[LAND.name; 3]);
        g.give(g.me, PARAGON.name, Zone::Battlefield);
        if profile.taps_mana.is_empty() {
            assert_eq!(gained(&mut g, PARAGON.name), 10, "{profile:?}");
        }
        for names in [
            [RED.name, RED.name, RED.name],
            [RED.name, RED.name, LAND.name],
        ] {
            let mut g = with(&CARDS, DECK, profile, &names);
            g.give(g.me, PARAGON.name, Zone::Battlefield);
            assert_eq!(gained(&mut g, PARAGON.name), 1, "{profile:?} {names:?}");
        }
    }
}

/// Each mana a Treasure made counts, one floating since before the activation too, and a second
/// activation counts its own mana alone.
#[test]
fn an_ability_counts_the_mana_treasures_made_for_it() {
    for profile in PROFILES {
        for (names, life) in [
            (&[LAND.name, LAND.name, LAND.name][..], 1),
            (&[TREASURE.name, LAND.name, LAND.name], 2),
            (&[TREASURE.name, TREASURE.name, LAND.name], 3),
            (&[TREASURE.name, TREASURE.name, TREASURE.name], 4),
        ] {
            let mut g = with(&CARDS, DECK, profile, names);
            g.give(g.me, COUNTER.name, Zone::Battlefield);
            assert_eq!(gained(&mut g, COUNTER.name), life, "{profile:?} {names:?}");
            for _ in 0..3 {
                g.give(g.me, LAND.name, Zone::Battlefield);
            }
            assert_eq!(gained(&mut g, COUNTER.name), 1, "{profile:?} {names:?}");
        }
        let mut g = with(
            &CARDS,
            DECK,
            profile,
            &[TREASURE.name, TREASURE.name, LAND.name],
        );
        g.give(g.me, COUNTER.name, Zone::Battlefield);
        float(&mut g, TREASURE.name, ManaColor::Green);
        assert_eq!(gained(&mut g, COUNTER.name), 3, "{profile:?}");
    }
}
