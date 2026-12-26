//! {S} beside colored symbols, {S} in a mana cost, snow mana spent as though it were mana of any color,
//! and snow mana of a spell's own colors. See [CR 107.4h]: "the snow mana symbol {S} represents a cost
//! that can be paid with one mana of any type produced by a snow source", and [CR 609.4b]: "this
//! affects only how the player may pay a cost."
//!
//! Each payment is also checked by counting as the game goes on (`vellum_rules`' `reference::snow`).
//!
//! [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, CardDef, Colors, Condition, Cost, CostPart, Effect, Face, Filter, Governed, Keywords,
    ManaColor, ManaSet, Players, RuleChange, Supertypes, Term, Trigger, Types, When, card, mana,
};

use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::casting::castable_from_exile;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Payment, PlayerSet, Profile};

const ONE: Effect = gain_life(you(), 1);
const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
};

const fn creature(cost: &'static str, colors: Colors) -> Face {
    Face {
        cost: mana(cost),
        colors,
        ..CREATURE
    }
}

const fn land(supertypes: Supertypes, makes: &'static [Ability]) -> Face {
    Face::EMPTY
        .types(Types::LAND)
        .supertypes(supertypes)
        .abilities(makes)
}

static GOLEM: CardDef = card("Test Golem", &[creature("{S}", Colors::NONE)]);
static MIXED: CardDef = card("Test Mixed", &[creature("{U}{S}", Colors::BLUE)]);
static GENERIC: CardDef = card("Test Generic", &[creature("{1}{S}", Colors::NONE)]);
static GREEN: CardDef = card("Test Green", &[creature("{1}{G}", Colors::GREEN)]);
static DOUBLE: CardDef = card("Test Double", &[creature("{G}{G}", Colors::GREEN)]);
/// "If {S} was spent to cast this spell, you gain 1 life."
static STRIDER: CardDef = card(
    "Test Strider",
    &[Face::EMPTY
        .cost(mana("{1}{G}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::If {
            condition: Condition::SpentSnowMana,
            then: &ONE,
            otherwise: None,
        })])],
);
static HYBRID: CardDef = card("Test Hybrid", &[creature("{G}{W/B}", Colors::NONE)]);
static TWO_OR_RED: CardDef = card("Test Two Or Red", &[creature("{G}{2/R}", Colors::NONE)]);
static PLAIN: CardDef = card("Test Plain", &[creature("{2}", Colors::NONE)]);
static COLORLESS: CardDef = card("Test Colorless", &[creature("{C}{G}", Colors::GREEN)]);
static CONVOKER: CardDef = card(
    "Test Convoker",
    &[Face {
        keywords: Keywords::CONVOKE,
        ..creature("{G}{R}", Colors::GREEN)
    }],
);

/// "You may cast spells from among cards in exile your opponents own, and you may spend mana from
/// snow sources as though it were mana of any color to cast those spells."
static DRAUGR: CardDef = card(
    "Test Draugr",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromExile {
                cards: Filter::Owned(&Players::EachOpponent),
                snow_as_any_color: true,
            },
            when: When::AsUsual,
        })])],
);

/// "Whenever you cast a creature spell, if {S} of any of that spell's colors was spent to cast it, you
/// gain 1 life."
static OUTRIDER: CardDef = card(
    "Test Outrider",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .only_if(&Condition::SpentSnowManaOfSpellsColor)
        .effect(&ONE)])],
);

const NO: Supertypes = Supertypes::NONE;
const SNOW: Supertypes = Supertypes::SNOW;
const BLUE: &[Ability] = &[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))];
const GREEN_MANA: &[Ability] = &[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))];
const COLORLESS_MANA: &[Ability] = &[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))];
const EITHER: &[Ability] = &[Ability::tap_for_mana(ManaSet {
    colors: 0b1_0010,
    amount: 1,
})];
static ISLAND: CardDef = card("Test Island", &[land(NO, BLUE)]);
static SNOW_ISLAND: CardDef = card("Test Snow Island", &[land(SNOW, BLUE)]);
static FOREST: CardDef = card("Test Forest", &[land(NO, GREEN_MANA)]);
static SNOW_FOREST: CardDef = card("Test Snow Forest", &[land(SNOW, GREEN_MANA)]);
static WASTES: CardDef = card("Test Wastes", &[land(NO, COLORLESS_MANA)]);
static SNOW_WASTES: CardDef = card("Test Snow Wastes", &[land(SNOW, COLORLESS_MANA)]);
/// Each makes {U} or {G}.
static DUAL: CardDef = card("Test Dual", &[land(NO, EITHER)]);
static SNOW_DUAL: CardDef = card("Test Snow Dual", &[land(SNOW, EITHER)]);
/// "{T}: Add {C}{C}."
static SNOW_RING: CardDef = card(
    "Test Snow Ring",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .supertypes(SNOW)
        .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])],
);
/// "{1}, {T}: Add {R}{G}."
static SIGNET: CardDef = card(
    "Test Signet",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[Term::one(ManaColor::Red), Term::one(ManaColor::Green)],
        )])],
);

static CARDS: CardTable = CardTable::new(&[
    &GOLEM,
    &MIXED,
    &GREEN,
    &DOUBLE,
    &STRIDER,
    &HYBRID,
    &TWO_OR_RED,
    &PLAIN,
    &COLORLESS,
    &CONVOKER,
    &DRAUGR,
    &OUTRIDER,
    &ISLAND,
    &SNOW_ISLAND,
    &FOREST,
    &SNOW_FOREST,
    &WASTES,
    &SNOW_WASTES,
    &DUAL,
    &SNOW_DUAL,
    &SNOW_RING,
]);
const DECK: &Decklist = &[
    (4, GOLEM.name),
    (4, MIXED.name),
    (4, GREEN.name),
    (4, DOUBLE.name),
    (4, STRIDER.name),
    (4, HYBRID.name),
    (4, TWO_OR_RED.name),
    (4, PLAIN.name),
    (4, COLORLESS.name),
    (4, CONVOKER.name),
    (4, DRAUGR.name),
    (4, OUTRIDER.name),
    (4, ISLAND.name),
    (4, SNOW_ISLAND.name),
    (4, FOREST.name),
    (4, SNOW_FOREST.name),
    (4, WASTES.name),
    (4, SNOW_WASTES.name),
    (4, DUAL.name),
    (4, SNOW_DUAL.name),
    (4, SNOW_RING.name),
];

/// A game with a source whose mana has a price, so that payments are searched for in sequence.
static PRICED: CardTable = CardTable::new(&[
    &GENERIC,
    &MIXED,
    &DOUBLE,
    &DRAUGR,
    &ISLAND,
    &SNOW_ISLAND,
    &FOREST,
    &SNOW_WASTES,
    &SIGNET,
]);
const PRICED_DECK: &Decklist = &[
    (4, GENERIC.name),
    (4, MIXED.name),
    (4, DOUBLE.name),
    (4, DRAUGR.name),
    (12, ISLAND.name),
    (12, SNOW_ISLAND.name),
    (12, FOREST.name),
    (4, SNOW_WASTES.name),
    (4, SIGNET.name),
];

const PROFILES: [Profile; 4] = [
    Profile::EXACT,
    Profile {
        payment: Payment::Greedy,
        ..Profile::EXACT
    },
    Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    },
    Profile {
        taps_mana: PlayerSet::EVERYONE,
        ..Profile::EXACT
    },
];

fn game(
    (cards, deck): (&'static CardTable, &Decklist),
    profile: Profile,
    permanents: &[&CardDef],
) -> Game {
    let mut g = Game::with(cards, deck, profile);
    g.main(g.me);
    for def in permanents {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    g
}

/// Casts the card in `slot` with the answer at place `answer` to each question, or the last there
/// is, and returns whether it could be cast.
fn casts(g: &mut Game, slot: crate::facade::Slot, answer: usize) -> bool {
    if !g.offers_cast(slot) {
        return false;
    }
    g.pick(cast(slot));
    while g.current().kind != DecisionKind::Priority {
        let last = g.current().len() - 1;
        g.choose(Choice::at(answer.min(last)));
    }
    true
}

fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

type Case<'a> = (&'a CardDef, &'a [&'a CardDef], bool);

/// Casts each spell with the permanents beside it, from its owner's hand or from exile under
/// [`DRAUGR`], and says that it can be cast and taps as many lands as it costs mana.
fn check(table: (&'static CardTable, &Decklist), exiled: bool, cases: &[Case<'_>]) {
    for profile in PROFILES {
        for &(spell, permanents, payable) in cases {
            for answer in [0, usize::MAX] {
                let mut g = game(table, profile, permanents);
                let slot = if exiled {
                    g.give(g.me, DRAUGR.name, Zone::Battlefield);
                    g.give(g.them, spell.name, Zone::Exile)
                } else {
                    g.give(g.me, spell.name, Zone::Hand)
                };
                let names: Vec<_> = permanents.iter().map(|def| def.name).collect();
                let what = format!("{profile:?} {} {names:?} {answer}", spell.name);
                assert_eq!(casts(&mut g, slot, answer), payable, "{what}");
                assert_eq!(g.s.stack().len(), usize::from(payable), "{what}");
            }
        }
    }
}

#[test]
fn a_mana_cost_has_snow_symbols() {
    check(
        (&CARDS, DECK),
        false,
        &[
            (&GOLEM, &[&SNOW_ISLAND], true),
            (&GOLEM, &[&ISLAND, &SNOW_WASTES], true),
            (&GOLEM, &[&ISLAND, &FOREST], false),
            (&GOLEM, &[&SNOW_RING], true),
        ],
    );
}

/// One blue mana from a snow source pays {U} or {S}, not both.
#[test]
fn a_snow_symbol_and_a_colored_one_take_two_mana() {
    check(
        (&CARDS, DECK),
        false,
        &[
            (&MIXED, &[&SNOW_ISLAND], false),
            (&MIXED, &[&SNOW_ISLAND, &FOREST], false),
            (&MIXED, &[&SNOW_ISLAND, &WASTES, &FOREST], false),
            (&MIXED, &[&SNOW_ISLAND, &ISLAND], true),
            (&MIXED, &[&SNOW_ISLAND, &SNOW_WASTES], true),
            (&MIXED, &[&ISLAND, &SNOW_WASTES], true),
            (&MIXED, &[&SNOW_ISLAND, &DUAL], true),
            (&MIXED, &[&SNOW_DUAL, &DUAL], true),
            (&MIXED, &[&SNOW_DUAL, &WASTES], false),
            (&MIXED, &[&ISLAND, &DUAL], false),
            (&MIXED, &[&SNOW_RING, &ISLAND], true),
            (&MIXED, &[&SNOW_RING, &WASTES], false),
        ],
    );
}

/// Mana of any type from a snow source pays a colored symbol, and other mana only its own. {C} still
/// asks for colorless mana (see CR 107.4c).
#[test]
fn snow_mana_pays_symbols_of_any_color_of_a_spell_from_exile() {
    check(
        (&CARDS, DECK),
        true,
        &[
            (&DOUBLE, &[&SNOW_ISLAND, &SNOW_WASTES], true),
            (&DOUBLE, &[&SNOW_ISLAND, &FOREST], true),
            (&DOUBLE, &[&SNOW_ISLAND, &DUAL], true),
            (&DOUBLE, &[&SNOW_ISLAND, &ISLAND], false),
            (&DOUBLE, &[&FOREST, &DUAL], true),
            (&DOUBLE, &[&ISLAND, &WASTES], false),
            (&DOUBLE, &[&SNOW_RING], true),
            (&COLORLESS, &[&SNOW_ISLAND, &SNOW_ISLAND], false),
            (&COLORLESS, &[&SNOW_ISLAND, &WASTES], true),
            (&COLORLESS, &[&SNOW_WASTES, &ISLAND], false),
            (&COLORLESS, &[&SNOW_RING], true),
            (&HYBRID, &[&SNOW_ISLAND, &SNOW_ISLAND], true),
            (&HYBRID, &[&SNOW_ISLAND, &ISLAND], false),
            (&HYBRID, &[&SNOW_ISLAND, &ISLAND, &FOREST], true),
            (&HYBRID, &[&ISLAND, &ISLAND, &FOREST], false),
            (&TWO_OR_RED, &[&SNOW_ISLAND, &SNOW_ISLAND], true),
            (&TWO_OR_RED, &[&SNOW_ISLAND, &ISLAND], false),
            (&TWO_OR_RED, &[&SNOW_ISLAND, &ISLAND, &ISLAND], true),
            (&TWO_OR_RED, &[&ISLAND, &ISLAND, &FOREST], true),
            (&MIXED, &[&SNOW_WASTES, &SNOW_WASTES], true),
            (&MIXED, &[&SNOW_WASTES, &WASTES], false),
        ],
    );
    // The same spells from a hand, where nothing says so of snow mana.
    check(
        (&CARDS, DECK),
        false,
        &[
            (&DOUBLE, &[&SNOW_ISLAND, &SNOW_WASTES], false),
            (&DOUBLE, &[&SNOW_FOREST, &FOREST], true),
        ],
    );
}

#[test]
fn a_priced_source_pays_beside_snow_mana() {
    let cases: [Case<'_>; 5] = [
        (&DOUBLE, &[&SNOW_ISLAND, &SIGNET, &ISLAND], true),
        (&DOUBLE, &[&SIGNET, &ISLAND], false),
        (&DOUBLE, &[&SNOW_ISLAND, &SNOW_WASTES], true),
        (&DOUBLE, &[&SNOW_ISLAND, &SIGNET], false),
        (&DOUBLE, &[&FOREST, &SIGNET, &ISLAND], true),
    ];
    check((&PRICED, PRICED_DECK), true, &cases);
    check(
        (&PRICED, PRICED_DECK),
        false,
        &[
            (&GENERIC, &[&SNOW_WASTES, &SIGNET, &ISLAND], true),
            (&GENERIC, &[&ISLAND, &SIGNET, &ISLAND], false),
            (&MIXED, &[&SNOW_ISLAND, &SIGNET], false),
            (&MIXED, &[&SNOW_ISLAND, &SIGNET, &ISLAND], true),
            (&MIXED, &[&SNOW_WASTES, &SIGNET, &ISLAND], true),
            (&MIXED, &[&SNOW_WASTES, &SIGNET, &FOREST], false),
        ],
    );
}

/// A creature tapped for convoke pays a symbol of its color, and snow mana the other.
#[test]
fn snow_mana_pays_beside_creatures_tapped_for_convoke() {
    for (creature, source, payable) in [
        (&GREEN, &SNOW_ISLAND, true),
        (&GREEN, &ISLAND, false),
        (&PLAIN, &SNOW_ISLAND, false),
    ] {
        let mut g = game((&CARDS, DECK), Profile::EXACT, &[&DRAUGR, creature, source]);
        let slot = g.give(g.them, CONVOKER.name, Zone::Exile);
        assert_eq!(
            g.offers_cast(slot),
            payable,
            "{} {}",
            creature.name,
            source.name
        );
        if payable {
            assert!(casts(&mut g, slot, 0));
            assert_eq!((g.s.stack().len(), tapped(&g)), (1, 2));
        }
    }
}

/// The permission is for spells: a land card in exile is not played under it.
#[test]
fn a_land_card_is_not_cast_from_exile() {
    let mut g = game((&CARDS, DECK), Profile::EXACT, &[&DRAUGR]);
    let land = g.give(g.them, FOREST.name, Zone::Exile);
    let spell = g.give(g.them, GREEN.name, Zone::Exile);
    let mine = g.give(g.me, GREEN.name, Zone::Exile);
    g.current();
    let shown = castable_from_exile(&g.s, &g.t, g.me);
    assert!(shown.contains(spell) && !shown.contains(land) && !shown.contains(mine));
}

/// A spell that counts the snow mana spent on it is paid with snow mana first where that mana also pays
/// its colored symbols.
#[test]
fn a_spell_from_exile_still_counts_its_snow_mana() {
    for profile in [PROFILES[0], PROFILES[1], PROFILES[3]] {
        let lands = [&FOREST, &FOREST, &SNOW_ISLAND, &SNOW_ISLAND];
        let mut g = game((&CARDS, DECK), profile, &lands);
        g.give(g.me, DRAUGR.name, Zone::Battlefield);
        let slot = g.give(g.them, STRIDER.name, Zone::Exile);
        let before = g.s.player(g.me).life();
        assert!(casts(&mut g, slot, 0));
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert_eq!(g.s.player(g.me).life(), before + 1, "{profile:?}");
    }
}

/// The payment spends snow mana of the spell's colors where it can.
#[test]
fn an_ability_counts_snow_mana_of_the_spells_colors() {
    let cases: [(&CardDef, &[&CardDef], i64); 9] = [
        (&GREEN, &[&SNOW_FOREST, &FOREST], 1),
        (&GREEN, &[&FOREST, &FOREST, &SNOW_ISLAND, &SNOW_FOREST], 1),
        (&GREEN, &[&SNOW_ISLAND, &FOREST], 0),
        (&GREEN, &[&FOREST, &ISLAND], 0),
        (&GREEN, &[&SNOW_DUAL, &FOREST], 1),
        (&GREEN, &[&SNOW_RING, &FOREST], 0),
        (&PLAIN, &[&SNOW_FOREST, &SNOW_FOREST], 0),
        (&MIXED, &[&SNOW_WASTES, &ISLAND], 0),
        (&MIXED, &[&SNOW_ISLAND, &ISLAND], 1),
    ];
    for profile in [PROFILES[0], PROFILES[1], PROFILES[3]] {
        for (spell, permanents, gained) in cases {
            let mut g = game((&CARDS, DECK), profile, permanents);
            g.give(g.me, OUTRIDER.name, Zone::Battlefield);
            let slot = g.give(g.me, spell.name, Zone::Hand);
            let before = g.s.player(g.me).life();
            assert!(casts(&mut g, slot, 0));
            resolve_all(&g.t, &mut g.s, &mut g.x);
            let names: Vec<_> = permanents.iter().map(|def| def.name).collect();
            assert_eq!(
                i64::from(g.s.player(g.me).life() - before),
                gained,
                "{profile:?} {} {names:?}",
                spell.name
            );
        }
    }
}
