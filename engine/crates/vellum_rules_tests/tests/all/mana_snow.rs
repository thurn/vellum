//! {S} in the cost of an activated ability, and the snow mana a spell reads. See [CR 107.4h]: "the
//! snow mana symbol {S} represents a cost that can be paid with one mana of any type produced by a
//! snow source".
//!
//! [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, Added, Amount, CardDef, Condition, Cost, CostPart, Effect, Face, Filter, Governed,
    ManaChange, ManaColor, ManaSet, ObjectAbility, PaidAmount, Players, RuleChange, Supertypes,
    Tapped, Term, Types, When, card, mana,
};

use super::cast::{Game, index_of};
use super::events::resolve_all;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Payment, PlayerSet, Profile};

const ONE: Effect = gain_life(you(), 1);
const BLUE: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Blue));

/// "{1}{S}: You gain 1 life."
static LODGE: CardDef = card(
    "Test Lodge",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::of(mana("{1}{S}"), &[])).effect(&ONE)])],
);

/// "{S}{S}{S}: You gain 1 life."
static KING: CardDef = card(
    "Test King",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::of(mana("{S}{S}{S}"), &[])).effect(&ONE)])],
);

/// "{1}{S}: You gain 1 life. This ability costs {3} less to activate."
static THRIFTY: CardDef = card(
    "Test Thrifty Lodge",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::of(mana("{1}{S}"), &[]))
            .costs_less_by(&Amount::Fixed(3))
            .effect(&ONE)])],
);

/// "You gain X life, where X is the amount of {S} spent to cast this spell."
static LORE: CardDef = card(
    "Test Lore",
    &[Face::EMPTY
        .cost(mana("{2}{U}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Paid(PaidAmount::SnowManaSpent),
        })])],
);

/// "If {S} was spent to cast this spell, you gain 1 life."
static STRIDER: CardDef = card(
    "Test Strider",
    &[Face::EMPTY
        .cost(mana("{1}{U}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::If {
            condition: Condition::SpentSnowMana,
            then: &ONE,
            otherwise: None,
        })])],
);

static SNOW: CardDef = card(
    "Test Snow Island",
    &[Face::EMPTY
        .types(Types::LAND)
        .supertypes(Supertypes::SNOW)
        .abilities(&[BLUE])],
);

static ISLAND: CardDef = card(
    "Test Island",
    &[Face::EMPTY.types(Types::LAND).abilities(&[BLUE])],
);

/// "{T}: Add {C}{C}."
static RING: CardDef = card(
    "Test Ring",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])],
);

/// "You may spend mana as though it were mana of any color to activate abilities of enchantments you
/// control."
static PRISM: CardDef = card(
    "Test Prism",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAsAnyColor(Filter::Types(Types::ENCHANTMENT)),
            when: When::AsUsual,
        })])],
);

static ADDS_BLUE: ManaChange = ManaChange::Adds {
    tapped: Tapped::Your(Filter::Types(Types::LAND)),
    added: Added::Of(ManaSet::one(ManaColor::Blue)),
    produced: None,
};

/// "Whenever you tap a land for mana, add an additional {U}."
static FLARE: CardDef = card(
    "Test Flare",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ADDS_BLUE)])],
);

/// "{1}, {T}: Add {W}{U}."
static SIGNET: CardDef = card(
    "Test Signet",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[Term::one(ManaColor::White), Term::one(ManaColor::Blue)],
        )])],
);

static CARDS: CardTable = CardTable::new(&[&LODGE, &KING, &THRIFTY, &RING, &SNOW, &ISLAND]);
const DECK: &Decklist = &[
    (4, "Test Lodge"),
    (4, "Test King"),
    (4, "Test Thrifty Lodge"),
    (4, "Test Ring"),
    (16, "Test Snow Island"),
    (8, "Test Island"),
];

static SPELLS: CardTable = CardTable::new(&[&LORE, &STRIDER, &SNOW, &ISLAND]);
const SPELL_DECK: &Decklist = &[
    (4, "Test Lore"),
    (4, "Test Strider"),
    (16, "Test Snow Island"),
    (16, "Test Island"),
];

static PRISMATIC: CardTable = CardTable::new(&[&LODGE, &PRISM, &SNOW, &ISLAND]);
const PRISMATIC_DECK: &Decklist = &[
    (4, "Test Lodge"),
    (4, "Test Prism"),
    (16, "Test Snow Island"),
    (16, "Test Island"),
];

static FLARING: CardTable = CardTable::new(&[&LODGE, &KING, &FLARE, &SNOW, &ISLAND]);
const FLARING_DECK: &Decklist = &[
    (4, "Test Lodge"),
    (4, "Test King"),
    (4, "Test Flare"),
    (16, "Test Snow Island"),
    (12, "Test Island"),
];

static PRICED: CardTable = CardTable::new(&[&LODGE, &KING, &SIGNET, &SNOW, &ISLAND]);
const PRICED_DECK: &Decklist = &[
    (4, "Test Lodge"),
    (4, "Test King"),
    (4, "Test Signet"),
    (16, "Test Snow Island"),
    (12, "Test Island"),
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

fn with(
    (cards, deck): (&'static CardTable, &Decklist),
    profile: Profile,
    source: &CardDef,
    names: &[&str],
) -> Game {
    let mut g = Game::with(cards, deck, profile);
    for name in [source.name].iter().chain(names) {
        g.give(g.me, name, Zone::Battlefield);
    }
    g
}

fn ability(g: &Game, source: &CardDef) -> Opt {
    let slot = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.definition_name(&g.t, slot) == source.name)
        .unwrap();
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

/// Whether the ability of `source` can be activated. If it can, activates it with the answer at
/// place `answer` to each question, or the last there is, and leaves it on the stack.
fn activates(g: &mut Game, source: &CardDef, answer: usize) -> bool {
    let opt = ability(g, source);
    let d = g.current();
    if index_of(&d, opt).is_none() {
        return false;
    }
    let begun = g.s.stack().len();
    g.pick(opt);
    while g.current().kind != DecisionKind::Priority {
        let last = g.current().len() - 1;
        g.choose(crate::facade::Choice::at(answer.min(last)));
    }
    assert_eq!(g.s.stack().len(), begun + 1);
    true
}

fn tapped(g: &Game, name: &str) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == name && g.s.object(slot).is_tapped())
        .count()
}

fn float(g: &mut Game, name: &str) {
    g.current();
    let slot = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.definition_name(&g.t, slot) == name && !g.s.object(slot).is_tapped())
        .expect("an untapped source");
    let permanent = g.s.permanent_at(slot).unwrap();
    let blue = ManaColor::Blue;
    crate::facade::mana::activate(&mut g.s, &g.t, &mut g.x.events, permanent, blue).unwrap();
}

#[test]
fn only_mana_of_snow_sources_pays_snow_symbols() {
    let (snow, island) = (SNOW.name, ISLAND.name);
    let cases: [(&CardDef, &[&str], bool); 9] = [
        (&LODGE, &[snow, island], true),
        (&LODGE, &[snow, snow], true),
        (&LODGE, &[snow, island, island], true),
        (&LODGE, &[island, island, island], false),
        (&LODGE, &[snow], false),
        (&KING, &[snow, snow, snow], true),
        (&KING, &[snow, snow, snow, island], true),
        (&KING, &[snow, snow, island, island], false),
        (&LODGE, &[], false),
    ];
    for profile in PROFILES {
        for (source, names, payable) in cases {
            for answer in [0, usize::MAX] {
                let mut g = with((&CARDS, DECK), profile, source, names);
                let paid = activates(&mut g, source, answer);
                assert_eq!(paid, payable, "{profile:?} {} {names:?}", source.name);
                if payable {
                    let all = tapped(&g, snow) + tapped(&g, island);
                    let total = if std::ptr::eq(source, &raw const KING) {
                        3
                    } else {
                        2
                    };
                    assert_eq!(all, total, "{profile:?} {names:?}");
                    assert!(tapped(&g, snow) >= total - 1);
                }
            }
        }
    }
}

/// The generic part takes the land that is not snow, so that a snow one is left for another {S}.
#[test]
fn a_payment_spares_the_snow_lands_it_does_not_need() {
    for profile in [PROFILES[0], PROFILES[1], PROFILES[3]] {
        let lands = [SNOW.name, SNOW.name, ISLAND.name, ISLAND.name];
        let mut g = with((&CARDS, DECK), profile, &LODGE, &lands);
        for activated in 1..=2 {
            assert!(activates(&mut g, &LODGE, 0));
            assert_eq!(tapped(&g, SNOW.name), activated, "{profile:?}");
        }
    }
}

/// See CR 107.4h: "Effects that reduce the amount of generic mana you pay don't affect {S} costs."
#[test]
fn a_cost_reduction_leaves_the_snow_symbol() {
    for profile in PROFILES {
        let mut g = with((&CARDS, DECK), profile, &THRIFTY, &[ISLAND.name; 3]);
        assert!(!activates(&mut g, &THRIFTY, 0));
        let mut g = with((&CARDS, DECK), profile, &THRIFTY, &[SNOW.name, ISLAND.name]);
        assert!(activates(&mut g, &THRIFTY, 0));
        assert_eq!((tapped(&g, SNOW.name), tapped(&g, ISLAND.name)), (1, 0));
    }
}

/// Floating mana remembers that a snow land made it, and is told from other mana of its color.
#[test]
fn floating_snow_mana_pays_snow_symbols() {
    for profile in PROFILES {
        let lands = [SNOW.name, ISLAND.name, ISLAND.name];
        let mut g = with((&CARDS, DECK), profile, &LODGE, &lands);
        float(&mut g, ISLAND.name);
        float(&mut g, SNOW.name);
        assert_eq!(g.s.player(g.me).snow_mana(&g.t), 1);
        assert!(activates(&mut g, &LODGE, 0), "{profile:?}");
        let me = g.s.player(g.me);
        assert_eq!((me.unspent_mana(), me.snow_mana(&g.t)), (0, 0));

        let mut g = with((&CARDS, DECK), profile, &LODGE, &[ISLAND.name; 3]);
        float(&mut g, ISLAND.name);
        float(&mut g, ISLAND.name);
        assert_eq!(g.s.player(g.me).snow_mana(&g.t), 0);
        assert!(!activates(&mut g, &LODGE, 0));
    }
}

/// A payment spends no more floating snow mana than the {S} takes, where other mana of the color pays
/// the generic part.
#[test]
fn floating_snow_mana_is_kept_for_the_next_snow_symbol() {
    for profile in PROFILES {
        let lands = [SNOW.name, SNOW.name, ISLAND.name, ISLAND.name];
        let mut g = with((&CARDS, DECK), profile, &LODGE, &lands);
        for name in lands {
            float(&mut g, name);
        }
        for left in [1, 0] {
            assert!(activates(&mut g, &LODGE, 0), "{profile:?}");
            assert_eq!(g.s.player(g.me).snow_mana(&g.t), left, "{profile:?}");
        }
    }
}

/// An effect that lets mana be spent as though it were mana of any color does not make it snow mana.
#[test]
fn mana_spent_as_any_color_is_no_snow_mana() {
    for profile in PROFILES {
        for (names, payable) in [
            (&[PRISM.name, ISLAND.name, ISLAND.name][..], false),
            (&[PRISM.name, SNOW.name, ISLAND.name], true),
        ] {
            let mut g = with((&PRISMATIC, PRISMATIC_DECK), profile, &LODGE, names);
            assert_eq!(
                activates(&mut g, &LODGE, 0),
                payable,
                "{profile:?} {names:?}"
            );
        }
    }
}

/// Two mana from a source that is not snow pay the generic part alone, and the snow land is no waste
/// beside them.
#[test]
fn a_source_of_two_mana_pays_beside_a_snow_land() {
    let (snow, ring) = (SNOW.name, RING.name);
    for profile in PROFILES {
        for (source, names, payable) in [
            (&LODGE, &[ring, snow][..], true),
            (&LODGE, &[ring], false),
            (&LODGE, &[ring, ISLAND.name], false),
            (&KING, &[ring, snow, snow], false),
            (&KING, &[ring, snow, snow, snow], true),
        ] {
            let mut g = with((&CARDS, DECK), profile, source, names);
            let paid = activates(&mut g, source, 0);
            assert_eq!(paid, payable, "{profile:?} {} {names:?}", source.name);
        }
    }
}

/// Mana that another effect adds as a snow land is tapped is not from the land (see CR 605.1b).
#[test]
fn mana_added_beside_a_snow_lands_pays_no_snow_symbol() {
    let (snow, island) = (SNOW.name, ISLAND.name);
    for profile in PROFILES {
        for (source, names, payable) in [
            (&LODGE, &[FLARE.name, snow][..], true),
            (&LODGE, &[FLARE.name, island, island], false),
            (&KING, &[FLARE.name, snow, snow], false),
            (&KING, &[FLARE.name, snow, snow, snow], true),
        ] {
            let mut g = with((&FLARING, FLARING_DECK), profile, source, names);
            let paid = activates(&mut g, source, 0);
            assert_eq!(paid, payable, "{profile:?} {} {names:?}", source.name);
        }
    }
}

/// A Signet that is not snow makes no snow mana, even from the mana of a snow land.
#[test]
fn a_priced_source_pays_beside_a_snow_land() {
    let (snow, island) = (SNOW.name, ISLAND.name);
    for profile in PROFILES {
        for (source, names, payable) in [
            (&LODGE, &[SIGNET.name, snow][..], false),
            (&LODGE, &[SIGNET.name, snow, island], true),
            (&LODGE, &[SIGNET.name, island, island], false),
            (&KING, &[SIGNET.name, snow, snow, snow], true),
            (&KING, &[SIGNET.name, snow, snow, island], false),
        ] {
            let mut g = with((&PRICED, PRICED_DECK), profile, source, names);
            let paid = activates(&mut g, source, 0);
            assert_eq!(paid, payable, "{profile:?} {} {names:?}", source.name);
        }
    }
}

/// A spell that reads the {S} spent to cast it is paid with as much snow mana as there is.
#[test]
fn a_spell_counts_the_snow_mana_spent_on_it() {
    let (snow, island) = (SNOW.name, ISLAND.name);
    for profile in [PROFILES[0], PROFILES[1], PROFILES[3]] {
        for (spell, names, life) in [
            (&LORE, &[snow, snow, snow][..], 3),
            (&LORE, &[snow, island, island, island], 1),
            (&LORE, &[island, island, island], 0),
            (&STRIDER, &[island, island, snow], 1),
            (&STRIDER, &[island, island], 0),
        ] {
            let mut g = Game::with(&SPELLS, SPELL_DECK, profile);
            for name in names {
                g.give(g.me, name, Zone::Battlefield);
            }
            let slot = g.give(g.me, spell.name, Zone::Hand);
            let before = g.s.player(g.me).life();
            g.pick(super::cast::cast(slot));
            while g.current().kind != DecisionKind::Priority {
                g.choose(crate::facade::Choice(0));
            }
            resolve_all(&g.t, &mut g.s, &mut g.x);
            let gained = i64::from(g.s.player(g.me).life() - before);
            assert_eq!(gained, life, "{profile:?} {} {names:?}", spell.name);
        }
    }
}
