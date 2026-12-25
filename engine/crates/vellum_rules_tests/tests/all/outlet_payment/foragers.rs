//! Payments beside "{T}, Forage: Add two mana in any combination of colors", an outlet that
//! exiles cards from its controller's graveyard or sacrifices a Food. The cards and the Foods
//! can pay the rest of a cost too, so a spell or ability is offered exactly when its mana and
//! its other costs can both be paid, and every sequence of the options its payment offers ends
//! with it paid for.

use super::*;
use crate::facade::card::{CastingOption, Keywords, SubtypeWords};
use vellum_card::mana::Term;
use vellum_card::{Subtype, Subtypes};

/// "{T}, Forage: Add two mana in any combination of colors."
static VAULT: CardDef = CardDef {
    name: "Outlet Vault",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::FORAGE]),
            &[Term::each_of(0b1_1111, 2)],
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static FOOD: CardDef = CardDef {
    name: "Outlet Food",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Food])),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{2}, Forage: You gain 1 life."
static ACTIVATOR: CardDef = CardDef {
    name: "Outlet Seedmiser",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::activated(Cost::of(vellum_card::mana("{2}"), &[CostPart::FORAGE]))
                .effect(&GAIN),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{2}, Exile a card from your graveyard: You gain 1 life."
static EXILER: CardDef = CardDef {
    name: "Outlet Exiler",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::activated(Cost::of(
            vellum_card::mana("{2}"),
            &[CostPart::exile(1, Zone::Graveyard, Filter::Any)],
        ))
        .effect(&GAIN)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

const GAIN: vellum_card::Effect = vellum_card::prelude::gain_life(vellum_card::prelude::you(), 1);

const SORCERY: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// A spell with "As an additional cost to cast this spell, forage."
static FORAGING: CardDef = CardDef {
    name: "Outlet Foraging Spell",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{2}{U}"),
        additional_cost: &[CostPart::FORAGE],
        ..SORCERY
    }],
    tokens: &[],
};

/// A spell with "As an additional cost to cast this spell, exile two cards from your
/// graveyard."
static EXHUMING: CardDef = CardDef {
    name: "Outlet Exhuming Spell",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{3}"),
        additional_cost: &[CostPart::exile(2, Zone::Graveyard, Filter::Any)],
        ..SORCERY
    }],
    tokens: &[],
};

static DELVING: CardDef = CardDef {
    name: "Outlet Delving Spell",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{4}"),
        keywords: Keywords::DELVE,
        ..SORCERY
    }],
    tokens: &[],
};

static RECALLED: CardDef = CardDef {
    name: "Outlet Recalled Spell",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{7}{B}"),
        casting: &[CastingOption::Flashback {
            cost: vellum_card::mana("{3}"),
            parts: &[],
        }],
        ..SORCERY
    }],
    tokens: &[],
};

static FORAGE_CARDS: CardTable = CardTable::new(&[
    &LAND, &VAULT, &FOOD, &ACTIVATOR, &EXILER, &FORAGING, &EXHUMING, &DELVING, &RECALLED,
    &SPELL_2U, &SPELL_3,
]);

const DECK: &[(u8, &str)] = &[
    (20, "Test Land"),
    (4, "Outlet Vault"),
    (4, "Outlet Food"),
    (4, "Outlet Seedmiser"),
    (4, "Outlet Exiler"),
    (4, "Outlet Foraging Spell"),
    (4, "Outlet Exhuming Spell"),
    (4, "Outlet Delving Spell"),
    (4, "Outlet Recalled Spell"),
    (4, "Outlet Spell 2U"),
    (4, "Outlet Spell 3"),
];

/// What a payment on these boards takes: mana in all, whether some of it is blue, which only a
/// Vault makes, and the other parts of the cost.
#[derive(Clone, Copy)]
struct Price {
    mana: u32,
    blue: bool,
    /// The cards the cost itself exiles.
    exiles: u32,
    forages: bool,
    delves: bool,
}

const PRICE: Price = Price {
    mana: 3,
    blue: false,
    exiles: 0,
    forages: false,
    delves: false,
};

/// The player's sources: lands, Vaults that can tap, other cards in the graveyard, and Foods.
#[derive(Clone, Copy, Debug)]
struct Sources {
    lands: u32,
    vaults: u32,
    cards: u32,
    foods: u32,
}

/// Whether some number of Vaults foraging by each way pays `price` with what is left for its
/// other parts.
fn can_pay(price: Price, has: Sources) -> bool {
    let ways: &[(u32, u32)] = if price.forages {
        &[(3, 0), (0, 1)]
    } else {
        &[(0, 0)]
    };
    ways.iter().any(|&(cards, foods)| {
        let cards = cards + price.exiles;
        (0..=has.vaults).any(|exiling| {
            (0..=has.vaults - exiling).any(|eating| {
                let made = has.lands + 2 * (exiling + eating);
                let gone = cards + 3 * exiling;
                let left = has.cards.saturating_sub(gone);
                has.cards >= gone
                    && has.foods >= foods + eating
                    && (!price.blue || exiling + eating > 0)
                    && made + if price.delves { left } else { 0 } >= price.mana
            })
        })
    })
}

/// Plays every sequence of answers until the player has priority again. Each question has an
/// answer, and the cost is paid at the end: the engine asserts what it takes as it pays.
pub(super) fn every_sequence_ends(
    t: &GameTable,
    s: &State,
    ctx: &str,
    leaves: &mut usize,
    depth: usize,
) {
    assert!(depth < MAX_ANSWERS, "a payment that never ends: {ctx}");
    let mut s = *s;
    let mut x = Scratch::new();
    let crate::facade::Step::Decide(d) = crate::facade::next(&mut s, t, &mut x, &mut Replay) else {
        panic!(
            "the payment ended the game ({:?}): {ctx}",
            x.capacity_stall()
        );
    };
    if d.kind == DecisionKind::Priority {
        *leaves = leaves.saturating_sub(1);
        return;
    }
    assert!(!d.is_empty(), "a payment question with no answer: {ctx}");
    for i in 0..d.len() {
        if *leaves == 0 {
            return;
        }
        let mut next = s;
        let mut x = Scratch::new();
        crate::facade::apply(&mut next, t, &mut x, &mut Replay, Choice(i as u16));
        assert_eq!(x.capacity_stall(), None, "after {d:?}: {ctx}");
        every_sequence_ends(t, &next, ctx, leaves, depth + 1);
    }
}

/// The spells and abilities the boards are asked to pay for, where each is and what it takes.
static ASKS: [(&CardDef, Zone, Price); 8] = [
    (&SPELL_3, Zone::Hand, PRICE),
    (
        &SPELL_2U,
        Zone::Hand,
        Price {
            blue: true,
            ..PRICE
        },
    ),
    (
        &FORAGING,
        Zone::Hand,
        Price {
            blue: true,
            forages: true,
            ..PRICE
        },
    ),
    (&EXHUMING, Zone::Hand, Price { exiles: 2, ..PRICE }),
    (
        &DELVING,
        Zone::Hand,
        Price {
            mana: 4,
            delves: true,
            ..PRICE
        },
    ),
    (&RECALLED, Zone::Graveyard, PRICE),
    (
        &ACTIVATOR,
        Zone::Battlefield,
        Price {
            mana: 2,
            forages: true,
            ..PRICE
        },
    ),
    (
        &EXILER,
        Zone::Battlefield,
        Price {
            mana: 2,
            exiles: 1,
            ..PRICE
        },
    ),
];

#[test]
fn a_cost_and_a_vault_never_take_the_same_card_or_food_on_150_seeded_boards() {
    let t = GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &FORAGE_CARDS,
        [DECK, DECK],
    )
    .unwrap();
    let mut rng = SplitMix64::new(0x0F0D);
    let (mut paid, mut through_vaults) = (0, 0);
    for board in 0..150 {
        let mut s = State::new(&t, board + 1, Profile::EXACT).unwrap();
        super::super::begin(&t, &mut s);
        let p = s.turn().starting_player();
        let has = Sources {
            lands: rng.below(3) as u32,
            vaults: rng.below(3) as u32,
            cards: rng.below(8) as u32,
            foods: rng.below(3) as u32,
        };
        for (n, name, zone) in [
            (has.lands, LAND.name, Zone::Battlefield),
            (has.vaults, VAULT.name, Zone::Battlefield),
            (has.foods, FOOD.name, Zone::Battlefield),
            (has.cards, LAND.name, Zone::Graveyard),
        ] {
            for _ in 0..n {
                place(&t, &mut s, p, name, zone).unwrap();
            }
        }
        let (def, zone, price) = ASKS[(board % 8) as usize];
        let subject = place(&t, &mut s, p, def.name, zone).unwrap();
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        let expected = can_pay(price, has);
        let before = s;
        for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
            let ctx = format!("{payment:?}, board {board}: {} with {has:?}", def.name);
            let mut s = before;
            s.set_profile(Profile {
                payment,
                ..Profile::EXACT
            });
            let d = super::super::decide(&t, &mut s);
            let offer = (0..d.len()).find(|&i| {
                matches!(d.candidates.option(Choice(i as u16)),
                    Some(Opt::Cast { slot, .. } | Opt::Activate { slot, .. }) if slot == subject)
            });
            assert_eq!(offer.is_some(), expected, "{ctx}");
            let Some(i) = offer else { continue };
            paid += 1;
            through_vaults += u32::from(has.lands < price.mana);
            let mut x = Scratch::new();
            crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
            assert_eq!(x.capacity_stall(), None, "{ctx}");
            every_sequence_ends(&t, &s, &ctx, &mut 40, 0);
        }
    }
    assert!(paid > 60, "too few costs were paid: {paid}");
    assert!(
        through_vaults > 40,
        "too few costs needed a Vault: {through_vaults}"
    );
}
