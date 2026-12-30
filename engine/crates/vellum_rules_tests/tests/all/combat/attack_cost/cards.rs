//! The test-only cards of the tests of costs to attack.

use crate::facade::CardTable;
use crate::facade::card::{
    Ability, CardDef, Cost, CostPart, Face, Keywords, ManaColor, ManaCost, ManaSet, Objects,
    Players, RuleChange, Types,
};
use vellum_card::{Filter, Governed, PermanentRule, When, Zone};

static ATTACK_COST: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCost(ManaCost::generic(2)),
    when: When::AsUsual,
};
/// "Creatures can't attack you unless their controller pays {U} for each of those creatures."
static BLUE_ATTACK_COST: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCost(ManaCost::new(0, [0, 1, 0, 0, 0, 0])),
    when: When::AsUsual,
};
/// "For each {U} in a cost, you may pay 2 life rather than pay that mana."
static LIFE_FOR_BLUE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LifeForMana(ManaColor::Blue),
    when: When::AsUsual,
};
/// "Creatures can't attack you or planeswalkers you control unless their controller pays {1} for
/// each of those creatures."
static WALKER_COST: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCostWithPlaneswalkers(ManaCost::generic(1)),
    when: When::AsUsual,
};
/// "Creatures can't attack you or planeswalkers you control unless their controller pays 2 life for
/// each of those creatures."
pub(super) static LIFE_COST: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackLifeCost {
        defended: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ]),
        },
        life: 2,
    },
    when: When::AsUsual,
};
static MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(Objects::This),
    when: When::AsUsual,
};
static ALONE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Alone {
        attack: true,
        block: true,
        creatures: Objects::This,
    },
    when: When::AsUsual,
};

/// "Enchanted player can't cast more than one spell each turn", whose players only the permanent's
/// attachment names.
static ENCHANTED_CAP: RuleChange = RuleChange {
    players: Players::Enchanted,
    what: Governed::SpellCap {
        spells: Filter::Any,
        limit: 1,
    },
    when: When::Never,
};

/// Blue mana, which the lands and the mana creatures make.
const BLUE: ManaSet = ManaSet {
    colors: 1 << 1,
    amount: 1,
};
/// Red mana, which the second kind of land makes.
const RED: ManaSet = ManaSet {
    colors: 1 << 3,
    amount: 1,
};

macro_rules! card {
    ($ident:ident, $name:literal, $types:expr, $pt:expr, $keywords:expr, $abilities:expr) => {
        static $ident: CardDef = CardDef {
            name: $name,
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                types: $types,
                power: $pt,
                toughness: $pt,
                keywords: $keywords,
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
            tokens: &[],
        };
    };
}

card!(
    TOLL,
    "Toll",
    Types::ENCHANTMENT,
    None,
    Keywords::NONE,
    &[Ability::rule_change(&ATTACK_COST)]
);
card!(
    MOAT,
    "Moat Toll",
    Types::ENCHANTMENT,
    None,
    Keywords::NONE,
    &[Ability::rule_change(&BLUE_ATTACK_COST)]
);
card!(
    PACT,
    "Pact",
    Types::ENCHANTMENT,
    None,
    Keywords::NONE,
    &[Ability::rule_change(&LIFE_FOR_BLUE)]
);
card!(
    GATE,
    "Gate",
    Types::ENCHANTMENT,
    None,
    Keywords::NONE,
    &[Ability::rule_change(&WALKER_COST)]
);
card!(
    HEX,
    "Hex",
    Types::ENCHANTMENT,
    None,
    Keywords::NONE,
    &[Ability::rule_change(&ENCHANTED_CAP)]
);
card!(
    ISLE,
    "Isle",
    Types::LAND,
    None,
    Keywords::NONE,
    &[Ability::tap_for_mana(BLUE)]
);
card!(
    PEAK,
    "Peak",
    Types::LAND,
    None,
    Keywords::NONE,
    &[Ability::tap_for_mana(RED)]
);
card!(
    PLAIN,
    "Plain",
    Types::CREATURE,
    Some(2),
    Keywords::NONE,
    &[]
);
card!(
    DORK,
    "Dork",
    Types::CREATURE,
    Some(1),
    Keywords::NONE,
    &[Ability::tap_for_mana(BLUE)]
);
card!(
    DRIVEN,
    "Driven",
    Types::CREATURE,
    Some(1),
    Keywords::NONE,
    &[
        Ability::tap_for_mana(BLUE),
        Ability::rule_change(&MUST_ATTACK)
    ]
);
card!(
    WATCHER,
    "Watcher",
    Types::CREATURE,
    Some(1),
    Keywords::VIGILANCE,
    &[Ability::tap_for_mana(BLUE)]
);
card!(
    RECKLESS,
    "Reckless",
    Types::CREATURE,
    Some(2),
    Keywords::NONE,
    &[Ability::rule_change(&MUST_ATTACK)]
);
card!(
    SHY,
    "Shy",
    Types::CREATURE,
    Some(2),
    Keywords::NONE,
    &[Ability::rule_change(&ALONE)]
);

card!(
    BANDER,
    "Bander",
    Types::CREATURE,
    Some(1),
    Keywords::BANDING,
    &[]
);

card!(
    THORN,
    "Thorn",
    Types::ENCHANTMENT,
    None,
    Keywords::NONE,
    &[Ability::rule_change(&LIFE_COST)]
);

static WALKER: CardDef = CardDef {
    name: "Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "No more than one creature can attack [this] each combat."
static ONE_ATTACKER: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::This,
        rule: PermanentRule::AttackedByAtMost(1),
    },
    when: When::AsUsual,
};

static RECLUSE: CardDef = CardDef {
    name: "Recluse",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        abilities: &[Ability::rule_change(&ONE_ATTACKER)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

// "Sacrifice an artifact: Add {C}{C}.", an outlet: a mana ability whose cost is another
// permanent the player chooses.
card!(
    FORGE,
    "Forge",
    Types::ARTIFACT,
    None,
    Keywords::NONE,
    &[Ability::mana(
        Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))]),
        ManaSet::of(ManaColor::Colorless, 2),
    )]
);
card!(BAUBLE, "Bauble", Types::ARTIFACT, None, Keywords::NONE, &[]);

pub(super) static CARDS: CardTable = CardTable::new(&[
    &TOLL, &ISLE, &PEAK, &PLAIN, &DORK, &WATCHER, &RECKLESS, &SHY, &WALKER, &FORGE, &BAUBLE,
    &BANDER, &DRIVEN, &MOAT, &PACT, &GATE, &RECLUSE, &THORN, &HEX,
]);
