//! Tests for `Governed::ExtraDevotion` (Altar of the Pantheon) and `Rewrite::ChooseRandomNumber`
//! + `Filter::ChosenNumberIs` protection (Haktos the Unscarred).

use vellum_card::effect::build::{modify, target};
use vellum_card::filter::stat::{mana_value_at_most_x, mana_value_odd};
use vellum_card::mana::mana;
use vellum_card::prelude::not_creature_below_devotion;
use vellum_card::{
    Ability, Amount, CardDef, Colors, Duration, Effect, Face, Filter, Governed, Keywords,
    LayerSpec, Modal, Mode, Modification, Objects, Players, Protection, Recipients, Replacement,
    RuleChange, Stat, TargetKind, TargetSpec, Types, When,
};
use vellum_kernel::chosen::ChosenValue;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{FaceAbility, FaceIx};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Reason, move_one};
use crate::facade::resolution::Resolution;
use crate::facade::state::{AbilityRef, StackEntry, StackItem, Target, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

const ANY_CREATURE: &[TargetSpec] = &[TargetSpec::one(
    TargetKind::Permanent,
    Filter::Types(Types::CREATURE),
)];

static PING: Effect = Effect::DealDamage {
    to: Recipients::Permanents(target()),
    amount: Amount::Fixed(1),
};

static GOD: CardDef = vellum_card::definition::card(
    "Devotion God",
    &[Face {
        types: Types::CREATURE.union(Types::ENCHANTMENT),
        power: Some(6),
        toughness: Some(5),
        keywords: Keywords::NONE,
        abilities: &[not_creature_below_devotion(Colors::RED, 5)],
        ..Face::EMPTY.cost(mana("{3}{R}"))
    }],
);

static SHRINE: CardDef = vellum_card::definition::card(
    "Red Shrine",
    &[Face::EMPTY.cost(mana("{R}{R}")).types(Types::ENCHANTMENT)],
);

static ALTAR: CardDef = vellum_card::definition::card(
    "Devotion Altar",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraDevotion(1),
            when: When::AsUsual,
        })],
        ..Face::EMPTY.cost(mana("{3}"))
    }],
);

static OTHER_THAN_CHOSEN_MV: Filter = Filter::Not(&Filter::ChosenNumberIs(&[Stat::ManaValue]));

static HAKTOS: CardDef = vellum_card::definition::card(
    "Random Protector",
    &[Face {
        types: Types::CREATURE,
        power: Some(6),
        toughness: Some(1),
        abilities: &[
            Ability::replacing(&Replacement::choose_random_number_as_enters(2, 4)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::AddProtection(Protection::From(
                    &OTHER_THAN_CHOSEN_MV,
                ))],
            }),
        ],
        ..Face::EMPTY.cost(mana("{R}{R}{W}{W}"))
    }],
);

static NO_CHOICE_PROTECTOR: CardDef = vellum_card::definition::card(
    "Unchosen Protector",
    &[Face {
        types: Types::CREATURE,
        power: Some(6),
        toughness: Some(1),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &OTHER_THAN_CHOSEN_MV,
            ))],
        })],
        ..Face::EMPTY.cost(mana("{R}{R}{W}{W}"))
    }],
);

static PING_ABILITY: &[Ability] = &[Ability::spell().effect(&PING).targeting(ANY_CREATURE)];

macro_rules! ping_spell {
    ($name:expr, $cost:expr) => {
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::SORCERY,
                abilities: PING_ABILITY,
                ..Face::EMPTY.cost(mana($cost))
            }],
        )
    };
}

static MV0: CardDef = ping_spell!("Zero Spell", "{0}");
static MV1: CardDef = ping_spell!("One Spell", "{1}");
static MV2: CardDef = ping_spell!("Two Spell", "{2}");
static MV3: CardDef = ping_spell!("Three Spell", "{3}");
static MV4: CardDef = ping_spell!("Four Spell", "{4}");
static MV5: CardDef = ping_spell!("Five Spell", "{5}");

/// A 4-mana creature that has chosen `$n`, with protection from each other mana value, or from
/// what `$from` says.
macro_rules! protector {
    ($name:expr, $n:expr, $from:expr) => {
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::CREATURE,
                power: Some(6),
                toughness: Some(1),
                abilities: &[
                    Ability::replacing(&Replacement::choose_random_number_as_enters($n, $n)),
                    Ability::static_ability(&LayerSpec {
                        affected: Objects::This,
                        condition: None,
                        modifications: &[Modification::AddProtection(Protection::From($from))],
                    }),
                ],
                ..Face::EMPTY.cost(mana("{R}{R}{W}{W}"))
            }],
        )
    };
}

static CHOSE_THREE: CardDef = protector!("Chose Three", 3, &OTHER_THAN_CHOSEN_MV);
static CHOSE_FIVE: CardDef = protector!("Chose Five", 5, &OTHER_THAN_CHOSEN_MV);
static SAFE_FROM_ODD: CardDef = protector!("Safe From Odd", 3, &mana_value_odd());

static X_PING: CardDef = ping_spell!("X Spell", "{X}{1}");
static XX_PING: CardDef = ping_spell!("Double X Spell", "{X}{X}{1}");

const X_OR_LESS: &[TargetSpec] = &[TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
)];

/// "Deals 1 damage to target creature with mana value X or less."
static X_LIMITED: CardDef = vellum_card::definition::card(
    "Limited X Spell",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&PING).targeting(X_OR_LESS)],
        ..Face::EMPTY.cost(mana("{X}{1}"))
    }],
);

/// "Choose one — deals 1 damage to target creature; or 1 damage to target artifact."
static X_MODAL: CardDef = vellum_card::definition::card(
    "Modal X Spell",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::modal(&Modal::choose_one(&[
            Mode::new(&PING, ANY_CREATURE),
            Mode::new(
                &PING,
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
        ]))],
        ..Face::EMPTY.cost(mana("{X}{1}"))
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GOD,
    &SHRINE,
    &ALTAR,
    &HAKTOS,
    &NO_CHOICE_PROTECTOR,
    &MV0,
    &MV1,
    &MV2,
    &MV3,
    &MV4,
    &MV5,
    &CHOSE_THREE,
    &CHOSE_FIVE,
    &SAFE_FROM_ODD,
    &X_PING,
    &XX_PING,
    &X_LIMITED,
    &X_MODAL,
]);

const DECK: &Decklist = &[
    (10, LAND.name),
    (1, GOD.name),
    (1, SHRINE.name),
    (2, ALTAR.name),
    (1, HAKTOS.name),
    (1, NO_CHOICE_PROTECTOR.name),
    (1, MV0.name),
    (1, MV1.name),
    (1, MV2.name),
    (1, MV3.name),
    (1, MV4.name),
    (1, MV5.name),
    (1, CHOSE_THREE.name),
    (1, CHOSE_FIVE.name),
    (1, SAFE_FROM_ODD.name),
    (1, X_PING.name),
    (1, XX_PING.name),
    (1, X_LIMITED.name),
    (1, X_MODAL.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn is_creature(g: &mut Game, slot: Slot) -> bool {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.s.types(&g.t, slot).contains(Types::CREATURE)
}

fn resolve(g: &mut Game, source: Slot, effect: &'static Effect, targets: &[Slot]) {
    static SPECS: [TargetSpec; 1] = [TargetSpec::one(TargetKind::Permanent, Filter::Any)];
    let ability: &'static Ability = Box::leak(Box::new(
        Ability::activated(vellum_card::Cost::NONE)
            .effect(effect)
            .targeting(&SPECS[..targets.len()]),
    ));
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut entry = StackEntry::new(StackItem::Activated {
        of: AbilityRef {
            source: Some(source),
            card: g.s.copiable(source.slot).record(&g.t).0,
            face: FaceIx::default(),
            ability: FaceAbility::own(0),
            controller: g.s.controller(source.slot).into(),
        },
        modes: vellum_card::ModePicks::default(),
        paid: None,
    });
    for &slot in targets {
        let target = Target::object(vellum_card::SpecIx::new(0), g.s.object_ref(slot));
        entry.targets.push(target).unwrap();
    }
    let legal = crate::facade::stack::resolve::legal_targets(&g.s, &g.t, &entry, ability);
    let mut resolution = Resolution::new(entry, ability, legal, None);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let flow = crate::facade::interpret::resolve(&mut game, &mut resolution);
    crate::facade::interpret::finish(&mut game, flow).unwrap();
}

fn can_cast_spell(g: &mut Game, spell: Slot) -> bool {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let d = g.decide();
    (0..d.len() as u16).any(|i| {
        matches!(
            d.candidates.option(crate::facade::Choice(i)),
            Some(crate::facade::Opt::Cast { slot, .. }) if slot == spell
        )
    })
}

#[test]
fn extra_devotion_raises_god_threshold_and_pair_by_one() {
    let mut g = game();
    let god = g.give(g.me, GOD.name, Zone::Battlefield);
    let _shrine = g.give(g.me, SHRINE.name, Zone::Battlefield);
    assert!(!is_creature(&mut g, god));
    assert_eq!(g.s.devotion_of(&g.t, g.me, Colors::RED), 3);

    // One Altar adds 1 (to 4, still below 5); devotion to R+W also increases by 1 (not 2).
    let _altar1 = g.give(g.me, ALTAR.name, Zone::Battlefield);
    assert!(!is_creature(&mut g, god));
    assert_eq!(g.s.devotion_of(&g.t, g.me, Colors::RED), 4);
    assert_eq!(
        g.s.devotion_of(&g.t, g.me, Colors::RED.union(Colors::WHITE)),
        4
    );
    assert_eq!(g.s.devotion_of(&g.t, g.them, Colors::RED), 0);

    // Two Altars add 2 (to 5): God becomes a creature.
    let _altar2 = g.give(g.me, ALTAR.name, Zone::Battlefield);
    assert!(is_creature(&mut g, god));
    assert_eq!(g.s.devotion_of(&g.t, g.me, Colors::RED), 5);
}

#[test]
fn extra_devotion_persists_when_losing_abilities_and_follows_controller() {
    static LOSE_ALL: Effect = modify(
        target(),
        &[Modification::LoseAllAbilities],
        Duration::Indefinite,
    );
    static STEAL: Effect = modify(target(), &[Modification::Control], Duration::Indefinite);

    let mut g = game();
    let god = g.give(g.me, GOD.name, Zone::Battlefield);
    let _shrine = g.give(g.me, SHRINE.name, Zone::Battlefield);
    let altar1 = g.give(g.me, ALTAR.name, Zone::Battlefield);
    let _altar2 = g.give(g.me, ALTAR.name, Zone::Battlefield);
    let opp_land = g.give(g.them, LAND.name, Zone::Battlefield);
    assert!(is_creature(&mut g, god));

    // Losing all abilities does not remove the devotion bonus (CR 700.5a / 2020-01-24 ruling).
    resolve(&mut g, god, &LOSE_ALL, &[altar1]);
    assert!(is_creature(&mut g, god));
    assert_eq!(g.s.devotion_of(&g.t, g.me, Colors::RED), 5);

    // Control change transfers the bonus to the new controller.
    resolve(&mut g, opp_land, &STEAL, &[altar1]);
    assert!(!is_creature(&mut g, god));
    assert_eq!(g.s.devotion_of(&g.t, g.me, Colors::RED), 4);
    assert_eq!(g.s.devotion_of(&g.t, g.them, Colors::RED), 1);
}

#[test]
fn haktos_chooses_random_number_and_protects_all_other_mvs() {
    let mut g = game();
    let haktos = g.give(g.them, HAKTOS.name, Zone::Hand);
    move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        haktos,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();

    let Some(ChosenValue::Number(chosen)) = g.s.chosen(haktos) else {
        panic!("expected Haktos to have a chosen number");
    };
    assert!(
        (2..=4).contains(&chosen),
        "unexpected chosen number {chosen}"
    );

    // Give enough red mana to cast any of MV 0..=5 spells.
    for _ in 0..5 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let spells = [
        (0u8, g.give(g.me, MV0.name, Zone::Hand)),
        (1u8, g.give(g.me, MV1.name, Zone::Hand)),
        (2u8, g.give(g.me, MV2.name, Zone::Hand)),
        (3u8, g.give(g.me, MV3.name, Zone::Hand)),
        (4u8, g.give(g.me, MV4.name, Zone::Hand)),
        (5u8, g.give(g.me, MV5.name, Zone::Hand)),
    ];
    for (mv, spell) in spells {
        assert_eq!(
            can_cast_spell(&mut g, spell),
            mv == chosen,
            "mv={mv}, chosen={chosen}"
        );
    }
}

#[test]
fn haktos_without_chosen_number_has_no_protection() {
    let mut g = game();
    let _unchosen = g.give(g.them, NO_CHOICE_PROTECTOR.name, Zone::Battlefield);
    for _ in 0..4 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    for name in [MV0.name, MV2.name, MV3.name, MV4.name] {
        let spell = g.give(g.me, name, Zone::Hand);
        assert!(
            can_cast_spell(&mut g, spell),
            "{name} should be castable targeting protector when no number was chosen"
        );
    }
}

/// Puts `protector` onto their battlefield, `spell` into my hand and `lands` lands onto mine.
fn facing(protector: &CardDef, spell: &CardDef, lands: usize) -> (Game, Slot, Slot) {
    let mut g = game();
    let creature = g.give(g.them, protector.name, Zone::Hand);
    move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        creature,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let spell = g.give(g.me, spell.name, Zone::Hand);
    (g, creature, spell)
}

/// Casts the spell with the only creature it could target, always with the first option, checks
/// that X became `x`, and lets it resolve.
fn cast_with_x(protector: &CardDef, spell: &CardDef, lands: usize, x: u8) {
    let name = spell.name;
    let (mut g, creature, spell) = facing(protector, spell, lands);
    assert!(can_cast_spell(&mut g, spell), "{name} with {lands} lands");
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.stack().last().unwrap().x, x, "{name}");
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(creature).zone(), Zone::Graveyard, "{name}");
}

/// A spell's X counts toward its mana value (see CR 202.3e), so it can be cast where an X that its
/// caster can pay for gives it the one mana value that the only creature isn't protected from.
#[test]
fn an_x_spell_is_offered_for_an_x_that_the_protection_allows() {
    cast_with_x(&CHOSE_THREE, &X_PING, 3, 2);
    cast_with_x(&CHOSE_THREE, &X_PING, 5, 2);
    // {X}{X}{1} with X = 1.
    cast_with_x(&CHOSE_THREE, &XX_PING, 5, 1);
    // An even mana value.
    cast_with_x(&SAFE_FROM_ODD, &X_PING, 2, 1);
    // X limits the targets too: 4 or more for a creature with mana value 4.
    cast_with_x(&CHOSE_FIVE, &X_LIMITED, 7, 4);
    // Its modes are chosen before X.
    cast_with_x(&CHOSE_THREE, &X_MODAL, 4, 2);
}

#[test]
fn an_x_spell_is_not_offered_where_no_payable_x_gives_it_a_target() {
    for (protector, spell, lands) in [
        (&CHOSE_THREE, &X_PING, 2),
        (&SAFE_FROM_ODD, &X_PING, 1),
        // No X makes 1 + 2X even.
        (&SAFE_FROM_ODD, &XX_PING, 7),
        // X must be 4 or more for the target, and 2 for the protection.
        (&CHOSE_THREE, &X_LIMITED, 7),
        (&CHOSE_FIVE, &X_LIMITED, 4),
        (&CHOSE_THREE, &X_MODAL, 2),
    ] {
        let name = spell.name;
        let (mut g, _, spell) = facing(protector, spell, lands);
        assert!(!can_cast_spell(&mut g, spell), "{name} with {lands} lands");
    }
}
