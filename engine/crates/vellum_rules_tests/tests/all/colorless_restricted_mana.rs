//! Restricted mana that pays for colorless spells, abilities of colorless permanents, or any
//! cost containing `{C}` ([`AlsoPays::AbilitiesOrColorlessCost`]), and restricted mana that
//! pays only for spells with devoid ([CR 106.6], [CR 107.4c], [CR 601.2f], [CR 702.114a]).
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
//! [CR 107.4c]: https://yawgatog.com/resources/magic-rules/#R1074c
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 702.114a]: https://yawgatog.com/resources/magic-rules/#R702114a

use vellum_card::effect::build::{gain_life, lose_life, unless_pays, you};
use vellum_card::{
    AbilityIx, AlsoPays, Governed, ManaCost, ManaRestriction, ObjectAbility, Players, RuleChange,
    Trigger, When, ZoneSet, mana as mc,
};

use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Colors, Cost, CostPart, Face, Keywords, ManaColor, ManaSet, Types,
};
use crate::facade::decision::DecisionKind;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, Payment, Profile};

const COLORLESS: u8 = 1 << 5;

static DRONE_RESTRICTION: ManaRestriction = ManaRestriction {
    cast: Filter::Colorless,
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOrColorlessCost(&Filter::Colorless),
    rider: None,
};

static DEVOID_RESTRICTION: ManaRestriction = ManaRestriction {
    cast: Filter::Keywords(Keywords::DEVOID),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

/// `{T}: Add {C}. Spend this mana only to cast a colorless spell, activate an ability of a
/// colorless permanent, or pay a cost that contains {C}.`
static DRONE: CardDef = vellum_card::card(
    "Test Cultivator Drone",
    &[Face {
        types: Types::CREATURE,
        keywords: Keywords::DEVOID.union(Keywords::HASTE),
        colors: Colors::BLUE,
        cost: mc("{2}{U}"),
        has_mana_cost: true,
        power: Some(2),
        toughness: Some(3),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))
            .spent_only(&DRONE_RESTRICTION)],
        ..Face::EMPTY
    }],
);

/// `{T}: Add {C}. {T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast a
/// spell with devoid.`
static CROSSROADS: CardDef = vellum_card::card(
    "Test Corrupted Crossroads",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::mana(
                Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
                ManaSet::any_color(1),
            )
            .spent_only(&DEVOID_RESTRICTION),
        ],
        ..Face::EMPTY
    }],
);

/// `{1}{R}{C}` colored sorcery with `{C}` in its mana cost.
static COLORED_WITH_C: CardDef = vellum_card::card(
    "Test Colored With C",
    &[Face {
        types: Types::SORCERY,
        colors: Colors::RED,
        cost: mc("{1}{R}{C}"),
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

/// `{1}{R}` colored sorcery with no `{C}` in its mana cost.
static COLORED_PLAIN: CardDef = vellum_card::card(
    "Test Colored Plain",
    &[Face {
        types: Types::SORCERY,
        colors: Colors::RED,
        cost: mc("{1}{R}"),
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

/// `{1}` colorless artifact without devoid.
static PLAIN_ARTIFACT: CardDef = vellum_card::card(
    "Test Plain Artifact",
    &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::generic(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// `{U}` devoid sorcery.
static DEVOID_SPELL: CardDef = vellum_card::card(
    "Test Devoid Spell",
    &[Face {
        types: Types::SORCERY,
        keywords: Keywords::DEVOID,
        colors: Colors::BLUE,
        cost: mc("{U}"),
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

/// Colorless land with `{1}: You gain 1 life.` (no `{C}` in activation cost).
static COLORLESS_LAND_ACT: CardDef = vellum_card::card(
    "Test Colorless Land Act",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::activated(Cost::mana(ManaCost::generic(1))).effect(&gain_life(you(), 1))
        ],
        ..Face::EMPTY
    }],
);

/// Colored creature with `{1}{C}: You gain 1 life.` and `{1}: You gain 1 life.`.
static COLORED_PERMANENT_ACT: CardDef = vellum_card::card(
    "Test Colored Permanent Act",
    &[Face {
        types: Types::CREATURE,
        colors: Colors::RED,
        cost: mc("{R}"),
        has_mana_cost: true,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::activated(Cost::mana(mc("{1}{C}"))).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(ManaCost::generic(1))).effect(&gain_life(you(), 1)),
        ],
        ..Face::EMPTY
    }],
);

/// `{0}` artifact whose ETB asks: lose 3 life unless you pay `{1}{C}`.
static NONCASTING_C_TRIGGER: CardDef = vellum_card::card(
    "Test Noncasting C Trigger",
    &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::triggered(&Trigger::ENTERS).effect(&unless_pays(
            &lose_life(you(), 3),
            you(),
            mc("{1}{C}"),
        ))],
        ..Face::EMPTY
    }],
);

/// `{0}` artifact whose ETB asks: lose 3 life unless you pay `{2}`.
static NONCASTING_GENERIC_TRIGGER: CardDef = vellum_card::card(
    "Test Noncasting Generic Trigger",
    &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::triggered(&Trigger::ENTERS).effect(&unless_pays(
            &lose_life(you(), 3),
            you(),
            ManaCost::generic(2),
        ))],
        ..Face::EMPTY
    }],
);

static MOUNTAIN: CardDef = vellum_card::card(
    "Test Mountain",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))],
        ..Face::EMPTY
    }],
);

static WASTES: CardDef = vellum_card::card(
    "Test Wastes",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet {
            colors: COLORLESS,
            amount: 1,
        })],
        ..Face::EMPTY
    }],
);

/// "The top card of your library has plot. The plot cost is equal to its mana cost."
static RANGE: CardDef = vellum_card::card(
    "Test Range",
    &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RANGE_RULE)],
        ..Face::EMPTY
    }],
);
const RANGE_RULE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::PlotFromLibraryTop,
    when: When::AsUsual,
};

/// "You may spend mana as though it were mana of any color."
static PERMISSION: CardDef = vellum_card::card(
    "Test Permission",
    &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&PERMISSION_RULE)],
        ..Face::EMPTY
    }],
);
const PERMISSION_RULE: RuleChange = RuleChange {
    what: Governed::SpendAsAnyColorForAnything,
    ..RANGE_RULE
};

/// Colorless land with `{U}: You gain 1 life.`
static COLORLESS_LAND_BLUE_ACT: CardDef = vellum_card::card(
    "Test Colorless Land Blue Act",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::activated(Cost::mana(mc("{U}"))).effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &DRONE,
    &CROSSROADS,
    &COLORED_WITH_C,
    &COLORED_PLAIN,
    &PLAIN_ARTIFACT,
    &DEVOID_SPELL,
    &COLORLESS_LAND_ACT,
    &COLORED_PERMANENT_ACT,
    &NONCASTING_C_TRIGGER,
    &NONCASTING_GENERIC_TRIGGER,
    &MOUNTAIN,
    &WASTES,
    &RANGE,
    &PERMISSION,
    &COLORLESS_LAND_BLUE_ACT,
]);

const DECK: &Decklist = &[
    (4, "Test Cultivator Drone"),
    (4, "Test Corrupted Crossroads"),
    (4, "Test Colored With C"),
    (4, "Test Colored Plain"),
    (4, "Test Plain Artifact"),
    (4, "Test Devoid Spell"),
    (4, "Test Colorless Land Act"),
    (4, "Test Colored Permanent Act"),
    (4, "Test Noncasting C Trigger"),
    (4, "Test Noncasting Generic Trigger"),
    (4, "Test Mountain"),
    (4, "Test Wastes"),
    (4, "Test Range"),
    (4, "Test Permission"),
    (4, "Test Colorless Land Blue Act"),
];

fn activate(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(index)),
    }
}

fn game(payment: Payment) -> Game {
    let mut g = Game::with(
        &CARDS,
        DECK,
        Profile {
            payment,
            ..Profile::EXACT
        },
    );
    g.main(g.me);
    g
}

fn finish_payment(g: &mut Game) {
    loop {
        let d = g.current();
        if d.kind == DecisionKind::ManaPayment || d.kind == DecisionKind::PaymentPlan {
            g.choose(Choice::at(0));
        } else {
            break;
        }
    }
}

#[test]
fn drone_pays_colorless_spell_and_rejects_colored_plain() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, DRONE.name, Zone::Battlefield);
    g.give(g.me, MOUNTAIN.name, Zone::Battlefield);
    let art = g.give(g.me, PLAIN_ARTIFACT.name, Zone::Hand);
    let colored = g.give(g.me, COLORED_PLAIN.name, Zone::Hand);

    // Colored spell {1}{R} has no {C}; Drone cannot pay its generic {1}.
    assert!(!g.offers_cast(colored));
    // Colorless artifact {1} is a colorless spell; Drone pays it.
    assert!(g.offers_cast(art));
    g.pick(cast(art));
    finish_payment(&mut g);
    g.pass_both();
    assert_eq!(g.s.object(art).zone(), Zone::Battlefield);
}

#[test]
fn drone_pays_colored_spell_with_c_including_generic_auto_and_manual() {
    // Automatic payment, greedy rollout and manual spending: Mountain + 2 Drones pay {1}{R}{C}.
    for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
        let mut g = game(payment);
        g.give(g.me, DRONE.name, Zone::Battlefield);
        g.give(g.me, DRONE.name, Zone::Battlefield);
        g.give(g.me, MOUNTAIN.name, Zone::Battlefield);
        let spell = g.give(g.me, COLORED_WITH_C.name, Zone::Hand);

        assert!(g.offers_cast(spell), "payment={payment:?}");
        g.pick(cast(spell));
        finish_payment(&mut g);
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), 21, "payment={payment:?}");
    }
}

#[test]
fn drone_manual_spending_pays_generic_after_c_is_paid() {
    let mut g = game(Payment::Manual);
    let drone = g.give(g.me, DRONE.name, Zone::Battlefield);
    let wastes = g.give(g.me, WASTES.name, Zone::Battlefield);
    g.give(g.me, MOUNTAIN.name, Zone::Battlefield);
    let spell = g.give(g.me, COLORED_WITH_C.name, Zone::Hand);

    g.pick(cast(spell));
    assert_eq!(g.current().kind, DecisionKind::ManaPayment);
    // Pay {C} first using Wastes so remaining cost is {1}{R} (no {C} left in remaining).
    g.pick(Opt::Mana {
        slot: wastes,
        color: ManaColor::Colorless,
    });
    // Drone must STILL be offered for the remaining {1} generic because the complete cost has {C}.
    let d = g.current();
    let drone_opt = [
        Opt::Mana {
            slot: drone,
            color: ManaColor::Colorless,
        },
        activate(drone, 0),
    ]
    .into_iter()
    .find(|&opt| index_of(&d, opt).is_some())
    .unwrap_or_else(|| {
        panic!("Drone stays legal for generic portion after {{C}} is paid; decision={d:?}")
    });
    g.pick(drone_opt);
    finish_payment(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

#[test]
fn drone_pays_colorless_land_ability_and_colored_c_ability_only() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, DRONE.name, Zone::Battlefield);
    g.give(g.me, DRONE.name, Zone::Battlefield);
    let colorless_land = g.give(g.me, COLORLESS_LAND_ACT.name, Zone::Battlefield);
    let colored_perm = g.give(g.me, COLORED_PERMANENT_ACT.name, Zone::Battlefield);

    let d = g.current();
    // Colorless land's {1} ability is legal.
    assert!(index_of(&d, activate(colorless_land, 0)).is_some());
    // Colored permanent's {1}{C} ability (index 0) is legal with 2 Drones.
    assert!(index_of(&d, activate(colored_perm, 0)).is_some());
    // Colored permanent's {1} ability (index 1, no {C}) is NOT legal.
    assert!(index_of(&d, activate(colored_perm, 1)).is_none());

    g.pick(activate(colored_perm, 0));
    finish_payment(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

#[test]
fn drone_pays_noncasting_c_cost_and_rejects_noncasting_generic_cost() {
    // 2 Drones pay a noncasting {1}{C} trigger cost (both {1} and {C}).
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, DRONE.name, Zone::Battlefield);
    g.give(g.me, DRONE.name, Zone::Battlefield);
    let trig = g.give(g.me, NONCASTING_C_TRIGGER.name, Zone::Hand);

    g.pick(cast(trig));
    g.pass_both(); // spell resolves, ETB triggers
    g.pass_both(); // ETB resolves, asks yes/no to pay {1}{C}
    assert_eq!(g.current().kind, DecisionKind::YesNo);
    g.pick(Opt::Yes);
    finish_payment(&mut g);
    assert_eq!(g.s.player(g.me).life(), 20);

    // 2 Drones must NOT pay a noncasting {2} generic cost (absence of colored symbols != {C}).
    let mut g2 = game(Payment::KeepMostPayable);
    g2.give(g2.me, DRONE.name, Zone::Battlefield);
    g2.give(g2.me, DRONE.name, Zone::Battlefield);
    let trig2 = g2.give(g2.me, NONCASTING_GENERIC_TRIGGER.name, Zone::Hand);

    g2.pick(cast(trig2));
    g2.pass_both();
    g2.pass_both();
    // Cannot pay {2}, so not asked YesNo and loses 3 life.
    assert_ne!(g2.current().kind, DecisionKind::YesNo);
    assert_eq!(g2.s.player(g2.me).life(), 17);
}

#[test]
fn crossroads_pays_devoid_with_life_and_unrestricted_c_without_life() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, CROSSROADS.name, Zone::Battlefield);
    let devoid = g.give(g.me, DEVOID_SPELL.name, Zone::Hand);

    // Casting the devoid spell {U} pays 1 life via the five-color branch (-1 life, +1 from spell).
    assert!(g.offers_cast(devoid));
    g.pick(cast(devoid));
    finish_payment(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 20);

    // A second Crossroads casting a {1} artifact uses unrestricted {T}: Add {C} with 0 life paid.
    g.give(g.me, CROSSROADS.name, Zone::Battlefield);
    let art = g.give(g.me, PLAIN_ARTIFACT.name, Zone::Hand);
    assert!(g.offers_cast(art));
    g.pick(cast(art));
    finish_payment(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 20);
}

#[test]
fn crossroads_pool_with_restricted_and_unrestricted_mana() {
    // Float restricted {U} from Crossroads (paying 1 life) and unrestricted {C} from Wastes.
    // The unrestricted {C} pays for an artifact without devoid, leaving restricted {U} unspent;
    // then the remaining restricted {U} cannot pay for another artifact without devoid, but CAN
    // pay for a spell with devoid.
    let mut g = game(Payment::Manual);
    let land = g.give(g.me, CROSSROADS.name, Zone::Battlefield);
    let wastes = g.give(g.me, WASTES.name, Zone::Battlefield);
    let art1 = g.give(g.me, PLAIN_ARTIFACT.name, Zone::Hand);
    let art2 = g.give(g.me, PLAIN_ARTIFACT.name, Zone::Hand);
    let devoid = g.give(g.me, DEVOID_SPELL.name, Zone::Hand);

    // Float restricted {U} from Crossroads' second ability (index 1).
    let d = g.current();
    if index_of(
        &d,
        Opt::Mana {
            slot: land,
            color: ManaColor::Blue,
        },
    )
    .is_some()
    {
        g.pick(Opt::Mana {
            slot: land,
            color: ManaColor::Blue,
        });
    } else {
        g.pick(activate(land, 1));
        if g.current().kind != DecisionKind::Priority {
            g.pick(Opt::Number(1)); // Blue (W=0, U=1, B=2, R=3, G=4)
        }
    }
    assert_eq!(g.s.player(g.me).life(), 19);

    // Float unrestricted {C} from Wastes.
    g.pick(Opt::Mana {
        slot: wastes,
        color: ManaColor::Colorless,
    });

    // Cast first plain artifact {1}: spends unrestricted {C}, leaving restricted {U}.
    assert!(g.offers_cast(art1));
    g.pick(cast(art1));
    finish_payment(&mut g);
    g.pass_both();
    assert_eq!(g.s.object(art1).zone(), Zone::Battlefield);

    // Now the pool has only 1 restricted {U} (devoid-only).
    // Second plain artifact {1} is colorless, NOT devoid -> cannot be cast!
    assert!(!g.offers_cast(art2));
    // Devoid spell {U} CAN be cast using the remaining floating restricted {U}!
    assert!(g.offers_cast(devoid));
    g.pick(cast(devoid));
    finish_payment(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 20);
}

/// CR 702.170f: the plot cost of the top card is its mana cost, which contains {C}, so the Drone's
/// mana pays any part of it, its generic part included once {C} itself is paid.
#[test]
fn drone_pays_to_plot_a_card_with_c_from_the_library() {
    for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
        let mut g = game(payment);
        g.give(g.me, RANGE.name, Zone::Battlefield);
        let drone = g.give(g.me, DRONE.name, Zone::Battlefield);
        let wastes = g.give(g.me, WASTES.name, Zone::Battlefield);
        g.give(g.me, MOUNTAIN.name, Zone::Battlefield);
        let card = g.on_top(g.me, COLORED_WITH_C.name);
        g.pick(Opt::PlotTop(card));
        if payment == Payment::Manual {
            g.pick(Opt::Mana {
                slot: wastes,
                color: ManaColor::Colorless,
            });
        }
        finish_payment(&mut g);
        assert_eq!(g.s.object(card).zone(), Zone::Exile, "payment={payment:?}");
        assert!(g.s.object(drone).is_tapped(), "payment={payment:?}");
    }

    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, RANGE.name, Zone::Battlefield);
    g.give(g.me, DRONE.name, Zone::Battlefield);
    g.give(g.me, MOUNTAIN.name, Zone::Battlefield);
    let plain = g.on_top(g.me, COLORED_PLAIN.name);
    assert!(index_of(&g.current(), Opt::PlotTop(plain)).is_none());
}

/// CR 609.4b: spending mana as though it were of any color doesn't lift a restriction on it, nor
/// add one: the Drone's mana still pays for a colorless permanent's ability.
#[test]
fn drone_pays_a_colorless_permanents_colored_cost_with_mana_of_any_color() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, DRONE.name, Zone::Battlefield);
    let land = g.give(g.me, COLORLESS_LAND_BLUE_ACT.name, Zone::Battlefield);
    assert!(index_of(&g.current(), activate(land, 0)).is_none());
    g.give(g.me, PERMISSION.name, Zone::Battlefield);
    g.pick(activate(land, 0));
    finish_payment(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}
