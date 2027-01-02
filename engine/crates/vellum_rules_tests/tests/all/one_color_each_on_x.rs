//! "Kicker {X}. Spend only colored mana on X. No more than one mana of each color may be spent this
//! way." ([`CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X`]): which X the mana allows, and that what pays for it
//! is one mana of each of so many colors (see CR 107.3, CR 601.2h).

use vellum_card::prelude::*;

use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Payment, Profile};

/// {2}, with a kicker of {X}, that enters with X counters if it was kicked.
static GOLEM: CardDef = card(
    "Test Golem",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        cost: mana("{2}"),
        has_mana_cost: true,
        power: Some(1),
        toughness: Some(2),
        abilities: &[Ability::replacing(
            &const { Replacement::enters_with_counters(CounterKind::PlusOne, &Amount::X) },
        )
        .only_if(&Condition::Paid(CastingKind::Kicker))],
        casting: &[CastingOption::Kicker {
            cost: ManaCost::X,
            min_x: 0,
            parts: &[CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X],
        }],
        ..Face::EMPTY
    }],
);

const fn land(ability: &'static Ability) -> Face {
    Face::EMPTY
        .types(Types::LAND)
        .abilities(std::slice::from_ref(ability))
}

static WHITE_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::White));
static BLUE_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Blue));
static BLACK_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Black));
static RED_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Red));
static GREEN_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Green));
static NO_COLOR: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless));
static ANY: Ability = Ability::tap_for_mana(ManaSet::any_color(1));

static WHITE: CardDef = card("Test White Land", &[land(&WHITE_MANA)]);
static BLUE: CardDef = card("Test Blue Land", &[land(&BLUE_MANA)]);
static BLACK: CardDef = card("Test Black Land", &[land(&BLACK_MANA)]);
static RED: CardDef = card("Test Red Land", &[land(&RED_MANA)]);
static GREEN: CardDef = card("Test Green Land", &[land(&GREEN_MANA)]);
static WASTE: CardDef = card("Test Colorless Land", &[land(&NO_COLOR)]);
static RAINBOW: CardDef = card("Test Rainbow Land", &[land(&ANY)]);
/// "You may spend mana as though it were mana of any color."
static LATTICE: CardDef = card(
    "Test Lattice",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAsAnyColorForAnything,
            when: When::AsUsual,
        })])],
);
/// "Artifact spells you cast cost {1} less to cast."
static FOUNDRY: CardDef = card(
    "Test Foundry",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ARTIFACT),
            SpellCost::Less(1),
        ))])],
);

/// "Artifact spells you cast have convoke."
static ENGINEER: CardDef = card(
    "Test Engineer",
    &[Face {
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GrantPayment {
                spells: Filter::Types(Types::ARTIFACT),
                keyword: Keywords::CONVOKE,
            },
            when: When::AsUsual,
        })],
        ..creature(Colors::NONE)
    }],
);
const fn creature(colors: Colors) -> Face {
    Face {
        types: Types::CREATURE,
        colors,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
}
static GOBLIN: CardDef = card("Test Red Creature", &[creature(Colors::RED)]);
static SOLDIER: CardDef = card("Test White Creature", &[creature(Colors::WHITE)]);

static CARDS: CardTable = CardTable::new(&[
    &ENGINEER, &GOBLIN, &SOLDIER, &GOLEM, &WHITE, &BLUE, &BLACK, &RED, &GREEN, &WASTE, &RAINBOW,
    &LATTICE, &FOUNDRY,
]);
const DECK: &Decklist = &[
    (4, GOLEM.name),
    (6, WHITE.name),
    (4, BLUE.name),
    (4, BLACK.name),
    (6, RED.name),
    (4, GREEN.name),
    (8, WASTE.name),
    (8, RAINBOW.name),
    (4, LATTICE.name),
    (4, FOUNDRY.name),
    (4, ENGINEER.name),
    (4, GOBLIN.name),
    (4, SOLDIER.name),
];

fn game(payment: Payment, permanents: &[&CardDef]) -> (Game, Slot) {
    let profile = Profile {
        payment,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, DECK, profile);
    for permanent in permanents {
        g.give(g.me, permanent.name, Zone::Battlefield);
    }
    let spell = g.give(g.me, GOLEM.name, Zone::Hand);
    (g, spell)
}

fn kicked(slot: Slot) -> Opt {
    Opt::cast(slot, FaceIx::FRONT, Castings::only(0))
}

/// Kicks the spell for the greatest X offered, and says how many counters it enters with.
fn greatest(permanents: &[&CardDef]) -> u64 {
    let (mut g, spell) = game(Payment::KeepMostPayable, permanents);
    g.pick(kicked(spell));
    let d = g.current();
    if d.kind == DecisionKind::X {
        let most = (0..=20).filter(|&n| index_of(&d, Opt::Number(n)).is_some());
        g.pick(Opt::Number(most.max().expect("some X")));
    }
    loop {
        let d = g.current();
        match d.kind {
            DecisionKind::PaymentPlan => g.choose(Choice(0)),
            // Creatures first, where convoke asks.
            DecisionKind::ManaPayment => {
                let mut options = d.candidates.options();
                let tap = options.find(|option| matches!(option, Opt::Object(_)));
                g.pick(tap.unwrap_or(Opt::Done));
            }
            _ => break,
        }
    }
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    g.s.counters_of(spell, CounterKind::PlusOne).into()
}

#[test]
fn x_is_as_many_colors_as_pay_beside_the_generic_mana() {
    for (lands, most) in [
        // Two of each color pay for {2} and two of X.
        (&[&WHITE, &WHITE, &RED, &RED][..], 2),
        (&[&WHITE, &WHITE, &WHITE, &WHITE, &WHITE], 1),
        // Colorless mana pays for {2} alone.
        (&[&WASTE, &WASTE, &WASTE, &WASTE], 0),
        (&[&WASTE, &WASTE, &BLUE, &GREEN, &BLACK], 3),
        (&[&BLUE, &GREEN], 0),
        // Five colors are the most, however much mana there is.
        (
            &[
                &RAINBOW, &RAINBOW, &RAINBOW, &RAINBOW, &RAINBOW, &RAINBOW, &RAINBOW, &RAINBOW,
            ],
            5,
        ),
    ] {
        let names: Vec<_> = lands.iter().map(|land| land.name).collect();
        assert_eq!(greatest(lands), most, "{names:?}");
    }
}

#[test]
fn a_reduction_comes_off_the_other_generic_mana() {
    assert_eq!(greatest(&[&FOUNDRY, &WASTE, &WHITE, &RED]), 2);
    // Two reductions pay for {2}, and none of the colorless mana for X.
    assert_eq!(greatest(&[&FOUNDRY, &FOUNDRY, &WASTE, &WHITE, &WHITE]), 1);
}

#[test]
fn creatures_tapped_for_convoke_pay_for_x_as_generic_mana() {
    // {X} is generic mana (CR 107.4b), so convoke lets any creature tap for it without spending
    // mana (CR 702.51a), including the colorless Engineer.
    for (creatures, most) in [
        (&[][..], 1),
        (&[&GOBLIN][..], 2),
        (&[&SOLDIER], 2),
        (&[&GOBLIN, &SOLDIER], 3),
    ] {
        let mut permanents = vec![&ENGINEER, &WASTE, &WASTE];
        permanents.extend(creatures);
        let names: Vec<_> = permanents.iter().map(|card| card.name).collect();
        assert_eq!(greatest(&permanents), most, "{names:?}");
    }
}

#[test]
fn mana_spent_as_though_it_were_of_any_color_pays_for_x() {
    assert_eq!(greatest(&[&LATTICE, &WHITE, &WHITE, &WHITE, &WASTE]), 2);
}

#[test]
fn a_payment_by_hand_may_choose_any_colors() {
    // X of 2 of white, blue and red, beside two colorless mana: each pair will do.
    for colors in [
        [ManaColor::White, ManaColor::Blue],
        [ManaColor::Red, ManaColor::White],
        [ManaColor::Blue, ManaColor::Red],
    ] {
        let lands = [&WASTE, &WASTE, &WHITE, &BLUE, &RED];
        let (mut g, spell) = game(Payment::Manual, &lands);
        g.pick(kicked(spell));
        g.pick(Opt::Number(2));
        let mut order = colors.to_vec();
        order.extend([ManaColor::Colorless; 2]);
        while g.current().kind == DecisionKind::ManaPayment {
            let color = order.remove(0);
            let d = g.current();
            let of =
                |option: &Opt| matches!(option, Opt::Mana { color: made, .. } if *made == color);
            let mana = d.candidates.options().find(of);
            g.pick(mana.unwrap_or_else(|| panic!("{color:?} in {d:?}")));
        }
        g.pass_both();
        let counters: u64 = g.s.counters_of(spell, CounterKind::PlusOne).into();
        assert_eq!(counters, 2, "{colors:?}");
        let left = [WHITE.name, BLUE.name, RED.name, WASTE.name].map(|name| {
            (g.s.battlefield().iter())
                .filter(|&&slot| g.s.definition_name(&g.t, slot) == name)
                .filter(|&&slot| !g.s.object(slot).is_tapped())
                .count()
        });
        assert_eq!(left.iter().sum::<usize>(), 1, "{colors:?} {left:?}");
        assert_eq!(left[3], 0, "{colors:?}");
    }
}
