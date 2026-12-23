//! Generated boards mixing granted `{T}` mana with self-sacrificing mana abilities whose costs
//! do and do not include `{T}`, verified against `reference_sequences`.

use super::super::LAND;
use super::super::cast::ISLAND;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{
    Ability, CardDef, Cost, CostAction, CostPart, Face, ManaColor, ManaCost, ManaSet, Types,
};
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::rng::SplitMix64;
use crate::facade::state::{ManaPool, Zone};
use crate::facade::{CardTable, Profile};
use vellum_card::definition::Shape;
use vellum_card::prelude::{creature_you_control, permanents};
use vellum_card::{Amount, Filter, LayerSpec, Modification, Objects, Players};

/// "Creatures you control have '{T}: Add one mana of any color.'"
static GRANT_RITE_ABILITIES: [Ability; 1] = [Ability::static_ability(&LayerSpec {
    affected: permanents(creature_you_control()),
    condition: None,
    modifications: &[Modification::grant(0)],
})];

static GRANT_RITE: CardDef = CardDef {
    name: "Test Grant Rite",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &GRANT_RITE_ABILITIES,
        grants: &[Ability::tap_for_mana(ManaSet::any_color(1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Creature with "Sacrifice this creature: Add {C}." (does not tap).
static FREE_SAC_COLORLESS: CardDef = CardDef {
    name: "Test Free Sac Spawn",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::This(CostAction::Sacrifice)]),
            ManaSet::one(ManaColor::Colorless),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Creature with "Sacrifice this creature: Add {R}." (colored, does not tap).
static FREE_SAC_RED: CardDef = CardDef {
    name: "Test Free Sac Red",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::This(CostAction::Sacrifice)]),
            ManaSet::one(ManaColor::Red),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Creature with "{T}, Sacrifice this creature: Add {G}{G}." (taps and sacrifices).
static TAP_SAC_GREEN: CardDef = CardDef {
    name: "Test Tap Sac Green",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::This(CostAction::Sacrifice)]),
            ManaSet {
                colors: 1 << ManaColor::Green.index(),
                amount: 2,
            },
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Creature with "{T}, Sacrifice this creature: Add one mana of any color." (taps and sacrifices).
static TAP_SAC_ANY: CardDef = CardDef {
    name: "Test Tap Sac Any",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::This(CostAction::Sacrifice)]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Creature with both its own "{T}: Add {U}." and "Sacrifice this creature: Add {C}."
static OWN_TAP_AND_FREE_SAC: CardDef = CardDef {
    name: "Test Own Tap Free Sac",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
            Ability::mana(
                Cost::of_parts(&[CostPart::This(CostAction::Sacrifice)]),
                ManaSet::one(ManaColor::Colorless),
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Creature with both its own "{T}: Add {W}." and "{T}, Sacrifice this creature: Add {W}{W}."
static OWN_TAP_AND_TAP_SAC: CardDef = CardDef {
    name: "Test Own Tap And Tap Sac",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
            Ability::mana(
                Cost::of_parts(&[CostPart::TAP, CostPart::This(CostAction::Sacrifice)]),
                ManaSet {
                    colors: 1 << ManaColor::White.index(),
                    amount: 2,
                },
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Artifact with "{1}, {T}: Add {W}{U}." to exercise the sequence-search path alongside
/// granted tap and self-sacrifice sources.
static PRICED_SIGNET: CardDef = CardDef {
    name: "Test Granted Sac Signet",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::of(ManaCost::generic(1), &[CostPart::TAP]),
            &[
                vellum_card::Term::one(ManaColor::White),
                vellum_card::Term::one(ManaColor::Blue),
            ],
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Land with "{1}, {T}: Add {G} for each creature you control.", whose mana a sacrificed
/// creature no longer counts toward.
static PRICED_CRADLE: CardDef = CardDef {
    name: "Test Granted Cradle",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[Ability::mana_of(
            Cost::of(ManaCost::generic(1), &[CostPart::TAP]),
            &[vellum_card::Term::counted(
                ManaColor::Green,
                vellum_card::Amount::Count(&permanents(creature_you_control())),
            )],
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A land with "{T}: Add {R}." that has "{1}, {T}: Add {G} for each land you control.", as a
/// station symbol gives a Planet: a mana ability with a mana price and a counted product, which
/// only its own continuous effect gives. It counts lands, which no ability here sacrifices.
static STATIONED_CRADLE: CardDef = CardDef {
    name: "Test Stationed Cradle",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::grant(0)],
            }),
        ],
        grants: &[CRADLE_MANA],
        ..Face::EMPTY
    }],
    tokens: &[],
};

const LANDS: Filter = Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]);

const CRADLE_MANA: Ability = Ability::mana_of(
    Cost::of(ManaCost::generic(1), &[CostPart::TAP]),
    &[vellum_card::Term::counted(
        ManaColor::Green,
        Amount::Count(&permanents(LANDS)),
    )],
);

/// "Creatures you control have '{1}, {T}: Add {G} for each land you control.'"
static CREATURE_CRADLES: CardDef = CardDef {
    name: "Test Creature Cradles",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &GRANT_RITE_ABILITIES,
        grants: &[CRADLE_MANA],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// The mana solver uses a permanent once in a planned sequence, so a creature tapped for a
/// granted priced ability could not also be sacrificed for its own mana: a card that grants one
/// to other permanents is refused.
#[test]
fn a_table_refuses_a_priced_mana_ability_granted_to_others() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &CREATURE_CRADLES]);
    let deck = vec![(20, LAND.name), (1, CREATURE_CRADLES.name)];
    assert_eq!(
        crate::facade::GameTable::new(
            vellum_kernel::format::Format::CONSTRUCTED,
            &CARDS,
            [&deck, &deck],
        )
        .err(),
        Some(crate::facade::table::TableError::Granted {
            card: CREATURE_CRADLES.name
        })
    );
}

const CREATURES: [&str; 6] = [
    FREE_SAC_COLORLESS.name,
    FREE_SAC_RED.name,
    TAP_SAC_GREEN.name,
    TAP_SAC_ANY.name,
    OWN_TAP_AND_FREE_SAC.name,
    OWN_TAP_AND_TAP_SAC.name,
];

fn verify_plans(
    s: &crate::facade::State,
    t: &crate::facade::GameTable,
    p: vellum_card::Seat,
    cost: ManaCost,
    expected: bool,
    ctx: &str,
) {
    let funds = mana::Funds::of(s, t, p).unwrap();
    assert_eq!(
        funds.pays_for(s, t, cost, Bitboard::EMPTY, Paying::NOTHING),
        expected,
        "Funds::pays_for disagreed: {ctx}"
    );
    assert_eq!(
        mana::payable(s, t, p, cost, Bitboard::EMPTY, Paying::NOTHING).unwrap(),
        expected,
        "mana::payable disagreed: {ctx}"
    );
    for greedy in [false, true] {
        let plans = mana::plans(
            s,
            t,
            &mut Sink::off(),
            p,
            cost,
            Bitboard::EMPTY,
            greedy,
            Paying::NOTHING,
        )
        .unwrap();
        assert_eq!(
            !plans.is_empty(),
            expected,
            "mana::plans(greedy={greedy}) disagreed: {ctx}"
        );
        if greedy {
            assert!(plans.len() <= 1, "greedy returned >1 plan: {ctx}");
        }
        let mut seen_outcomes = Vec::new();
        for plan in plans.iter() {
            let mut paid_state = *s;
            mana::pay(
                &mut paid_state,
                t,
                &mut Sink::off(),
                p,
                cost,
                Bitboard::EMPTY,
                plan,
                Paying::NOTHING,
            )
            .unwrap();
            assert_eq!(
                paid_state.player(p).mana().amounts(),
                plan.left,
                "plan.left mismatch: {ctx}"
            );
            assert!(
                !seen_outcomes.contains(&plan.left),
                "duplicate outcome {:?}: {ctx}",
                plan.left
            );
            seen_outcomes.push(plan.left);
        }
    }
}

fn verify_manual(
    s: &crate::facade::State,
    t: &crate::facade::GameTable,
    p: vellum_card::Seat,
    cost: ManaCost,
    rng: &mut SplitMix64,
    ctx: &str,
) -> usize {
    let mut steps = 0;
    for trial in 0..3 {
        let mut ms = *s;
        let mut rem = cost;
        let mut guard = 0;
        while !rem.is_zero() {
            let opts =
                mana::manual_options(&ms, t, p, rem, Bitboard::EMPTY, Paying::NOTHING).unwrap();
            assert!(
                !opts.is_empty(),
                "manual_options empty with remaining {rem:?} (trial {trial}): {ctx}"
            );
            let pick_ix = match trial {
                0 => 0,
                1 => opts.len() - 1,
                _ => rng.below(opts.len() as u64) as usize,
            };
            let opt = opts.as_slice()[pick_ix];
            rem = mana::manual_pay(&mut ms, t, &mut Sink::off(), p, rem, opt, Paying::NOTHING)
                .unwrap()
                .0;
            steps += 1;
            guard += 1;
            assert!(guard < 40, "manual payment did not terminate: {ctx}");
        }
    }
    steps
}

#[allow(clippy::too_many_lines)]
/// `cradle` is the land that makes a counted amount of mana for a price.
fn run_generated_boards(with_priced_source: bool, cradle: &'static str, seed: u64) {
    static CARDS: CardTable = CardTable::new(&[
        &LAND,
        &ISLAND,
        &GRANT_RITE,
        &FREE_SAC_COLORLESS,
        &FREE_SAC_RED,
        &TAP_SAC_GREEN,
        &TAP_SAC_ANY,
        &OWN_TAP_AND_FREE_SAC,
        &OWN_TAP_AND_TAP_SAC,
        &PRICED_SIGNET,
        &PRICED_CRADLE,
        &STATIONED_CRADLE,
    ]);
    let mut deck = vec![
        (6, LAND.name),
        (6, ISLAND.name),
        (4, cradle),
        (2, GRANT_RITE.name),
        (6, FREE_SAC_COLORLESS.name),
        (6, FREE_SAC_RED.name),
        (6, TAP_SAC_GREEN.name),
        (6, TAP_SAC_ANY.name),
        (6, OWN_TAP_AND_FREE_SAC.name),
        (6, OWN_TAP_AND_TAP_SAC.name),
    ];
    if with_priced_source {
        deck.push((4, PRICED_SIGNET.name));
    }
    let t = crate::facade::GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        [&deck, &deck],
    )
    .unwrap();
    let mut rng = SplitMix64::new(seed);
    let mut payable_count = 0usize;
    let mut unpayable_count = 0usize;
    let mut manual_steps = 0usize;
    let mut rite_with_free_sac = 0usize;
    let mut rite_with_tap_sac = 0usize;
    let mut tapped_or_sick = 0usize;

    for board_ix in 0..150u64 {
        let mut s = crate::facade::State::new(&t, board_ix + 1, Profile::EXACT).unwrap();
        super::super::begin(&t, &mut s);
        let p = s.turn().starting_player();
        let mut placed = Vec::new();
        let has_rite = rng.below(10) < 7;
        if has_rite
            && let Some(&slot) = s
                .library(p)
                .iter()
                .find(|&&sl| s.definition_name(&t, sl) == GRANT_RITE.name)
        {
            s.board().place(slot, Zone::Battlefield).unwrap();
            placed.push(GRANT_RITE.name.to_string());
        }
        let n_creatures = rng.below(4) as usize + 1;
        let mut board_has_free_sac = false;
        let mut board_has_tap_sac = false;
        for _ in 0..n_creatures {
            let name = CREATURES[rng.below(CREATURES.len() as u64) as usize];
            let Some(&slot) = s
                .library(p)
                .iter()
                .find(|&&sl| s.definition_name(&t, sl) == name)
            else {
                continue;
            };
            s.board().place(slot, Zone::Battlefield).unwrap();
            let mut label = name.to_string();
            match rng.below(5) {
                0 => {
                    s.board().set_tapped(slot, true);
                    label.push_str(" (tapped)");
                    tapped_or_sick += 1;
                }
                1 => {
                    s.board().set_sick(slot, true);
                    label.push_str(" (sick)");
                    tapped_or_sick += 1;
                }
                _ => {}
            }
            if name == FREE_SAC_COLORLESS.name
                || name == FREE_SAC_RED.name
                || name == OWN_TAP_AND_FREE_SAC.name
            {
                board_has_free_sac = true;
            }
            if name == TAP_SAC_GREEN.name
                || name == TAP_SAC_ANY.name
                || name == OWN_TAP_AND_TAP_SAC.name
            {
                board_has_tap_sac = true;
            }
            placed.push(label);
        }
        if has_rite && board_has_free_sac {
            rite_with_free_sac += 1;
        }
        if has_rite && board_has_tap_sac {
            rite_with_tap_sac += 1;
        }
        if with_priced_source {
            let n_signets = rng.below(3) as usize;
            for _ in 0..n_signets {
                if let Some(&slot) = s
                    .library(p)
                    .iter()
                    .find(|&&sl| s.definition_name(&t, sl) == PRICED_SIGNET.name)
                {
                    s.board().place(slot, Zone::Battlefield).unwrap();
                    placed.push(PRICED_SIGNET.name.to_string());
                }
            }
        }
        let n_lands = rng.below(3) as usize;
        for _ in 0..n_lands {
            let name = [LAND.name, ISLAND.name, cradle][rng.below(3) as usize];
            if let Some(&slot) = s
                .library(p)
                .iter()
                .find(|&&sl| s.definition_name(&t, sl) == name)
            {
                s.board().place(slot, Zone::Battlefield).unwrap();
                placed.push(name.to_string());
            }
        }
        let mut pool = ManaPool::default();
        for color in [
            ManaColor::White,
            ManaColor::Blue,
            ManaColor::Red,
            ManaColor::Green,
            ManaColor::Colorless,
        ] {
            pool[color] = u8::from(rng.below(4) == 0);
        }
        s.board().set_mana(p, pool);
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

        let cost = ManaCost::new(
            rng.below(4) as u8,
            [
                rng.below(3) as u8,
                rng.below(2) as u8,
                0,
                rng.below(2) as u8,
                rng.below(3) as u8,
                rng.below(2) as u8,
            ],
        );
        let expected = crate::facade::reference::reference_sequences(&s, &t, p, cost)
            .expect("reference_sequences reads granted tap and self-sacrifice boards");
        let ctx = format!(
            "priced={with_priced_source} board {board_ix}: cost {cost:?}, pool {:?}, placed {placed:?}",
            pool.amounts()
        );
        verify_plans(&s, &t, p, cost, expected, &ctx);
        if expected {
            payable_count += 1;
            if !cost.is_zero() {
                manual_steps += verify_manual(&s, &t, p, cost, &mut rng, &ctx);
            }
        } else {
            unpayable_count += 1;
        }
    }
    assert!(payable_count > 30, "only {payable_count} payable boards");
    assert!(
        unpayable_count > 30,
        "only {unpayable_count} unpayable boards"
    );
    assert!(manual_steps > 100, "only {manual_steps} manual steps");
    assert!(
        rite_with_free_sac > 30,
        "only {rite_with_free_sac} Rite + non-tapping sacrifice boards"
    );
    assert!(
        rite_with_tap_sac > 30,
        "only {rite_with_tap_sac} Rite + tapping sacrifice boards"
    );
    assert!(
        tapped_or_sick > 30,
        "only {tapped_or_sick} tapped or sick creatures"
    );
}

/// Generated combinations of granted `{T}` mana with tapping and non-tapping self-sacrifice
/// mana abilities agree with `reference_sequences` across payability, legal plans and manual
/// payment, both on the plain class-accounting path and with priced sources in the deck.
#[test]
fn granted_tap_and_self_sacrifice_agree_with_reference_sequences() {
    run_generated_boards(false, PRICED_CRADLE.name, 0x6A47_5AC1);
    run_generated_boards(true, PRICED_CRADLE.name, 0x6A47_5AC2);
    run_generated_boards(true, STATIONED_CRADLE.name, 0x6A47_5AC3);
}

/// A land that counts creatures makes nothing once the only creature is sacrificed to pay its
/// price, so no payment of {1}{G} exists. With a second creature the sacrifice pays both.
#[test]
fn a_creature_sacrificed_for_the_price_is_not_counted() {
    static CARDS: CardTable = CardTable::new(&[&GRANT_RITE, &OWN_TAP_AND_TAP_SAC, &PRICED_CRADLE]);
    let deck = [
        (20, PRICED_CRADLE.name),
        (20, GRANT_RITE.name),
        (20, OWN_TAP_AND_TAP_SAC.name),
    ];
    let t = crate::facade::GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        [&deck, &deck],
    )
    .unwrap();
    let cost = ManaCost::new(1, [0, 0, 0, 0, 1, 0]);
    for (creatures, expected) in [(1, false), (2, true)] {
        let mut s = crate::facade::State::new(&t, 1, Profile::EXACT).unwrap();
        super::super::begin(&t, &mut s);
        let p = s.turn().starting_player();
        for (name, count) in [
            (GRANT_RITE.name, 1),
            (PRICED_CRADLE.name, 1),
            (OWN_TAP_AND_TAP_SAC.name, creatures),
        ] {
            let slots: Vec<_> = s
                .library(p)
                .iter()
                .copied()
                .filter(|&sl| s.definition_name(&t, sl) == name)
                .take(count)
                .collect();
            assert_eq!(slots.len(), count);
            for slot in slots {
                s.board().place(slot, Zone::Battlefield).unwrap();
            }
        }
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        assert_eq!(
            crate::facade::reference::reference_sequences(&s, &t, p, cost),
            Some(expected)
        );
        verify_plans(&s, &t, p, cost, expected, &format!("{creatures} creatures"));
    }
}

/// "{1}, {T}: Add {G} for each creature you control." counts the creatures left when it is
/// activated: one sacrificed for the {R} that pays its price is not among them. Four
/// creatures, the {C} in the pool and one that can tap make five mana, never six.
#[test]
fn a_sacrifice_for_the_price_leaves_one_fewer_to_count() {
    static CARDS: CardTable =
        CardTable::new(&[&GRANT_RITE, &FREE_SAC_RED, &TAP_SAC_ANY, &PRICED_CRADLE]);
    let deck = [
        (15, GRANT_RITE.name),
        (15, FREE_SAC_RED.name),
        (15, TAP_SAC_ANY.name),
        (15, PRICED_CRADLE.name),
    ];
    let t = crate::facade::GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        [&deck, &deck],
    )
    .unwrap();
    let mut s = crate::facade::State::new(&t, 1, Profile::EXACT).unwrap();
    super::super::begin(&t, &mut s);
    let p = s.turn().starting_player();
    let mut tapped = 0;
    for name in [
        GRANT_RITE.name,
        FREE_SAC_RED.name,
        TAP_SAC_ANY.name,
        TAP_SAC_ANY.name,
        TAP_SAC_ANY.name,
        PRICED_CRADLE.name,
    ] {
        let slot = *(s.library(p).iter())
            .find(|&&sl| !s.object(sl).on_battlefield() && s.definition_name(&t, sl) == name)
            .expect("the card is in the library");
        s.board().place(slot, Zone::Battlefield).unwrap();
        // All but one creature are tapped.
        if name == FREE_SAC_RED.name || (name == TAP_SAC_ANY.name && tapped < 2) {
            s.board().set_tapped(slot, true);
            tapped += usize::from(name == TAP_SAC_ANY.name);
        }
    }
    let mut pool = ManaPool::default();
    pool[ManaColor::Colorless] = 1;
    s.board().set_mana(p, pool);
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    for (generic, payable) in [(2, true), (3, false)] {
        let cost = ManaCost::new(generic, [0, 1, 0, 0, 1, 1]);
        assert_eq!(
            mana::payable(&s, &t, p, cost, Bitboard::EMPTY, Paying::NOTHING).unwrap(),
            payable,
            "payable, generic {generic}"
        );
        assert_eq!(
            crate::facade::reference::reference_sequences(&s, &t, p, cost),
            Some(payable),
            "reference, generic {generic}"
        );
    }
}
