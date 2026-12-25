//! Protection from a creature type (CR 702.16a), as Warren-Scourge Elf's "protection from
//! Goblins": a Goblin can't block it, can't target it and deals it no damage, whether the
//! Goblin is a permanent, a spell or an ability's source. A player is no Goblin, so a spell
//! that is no Goblin targets it whoever controls Goblins; a creature that becomes a Goblin, or
//! a changeling, which is every creature type, is a Goblin source.

use vellum_card::effect::build::{permanents, target, this};
use vellum_card::{
    Ability, Amount, CardDef, Cost, Effect, Face, Keywords, LayerSpec, ManaCost, Modification,
    ObjectAbility, Objects, Players, Protection, Recipients, Subtype, SubtypeWords, Subtypes,
    TargetKind, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const ANY_CREATURE: &[TargetSpec] = &[TargetSpec::one(TargetKind::Permanent, CREATURE)];
const GOBLIN: SubtypeWords = SubtypeWords::new(Subtypes::of(&[Subtype::Goblin]));
const ASSASSIN: SubtypeWords = SubtypeWords::new(Subtypes::of(&[Subtype::Assassin]));
const KNIGHT: SubtypeWords = SubtypeWords::new(Subtypes::of(&[Subtype::Knight]));
const AURA_ASSASSIN: SubtypeWords =
    SubtypeWords::new(Subtypes::of(&[Subtype::Aura, Subtype::Assassin]));
const EQUIPMENT_ASSASSIN: SubtypeWords =
    SubtypeWords::new(Subtypes::of(&[Subtype::Equipment, Subtype::Assassin]));

/// "Deals 2 damage to target creature."
static TO_TARGET: Effect = Effect::DealDamage {
    to: Recipients::Permanents(target()),
    amount: Amount::Fixed(2),
};

/// "This creature has protection from Goblins."
static FROM_GOBLINS: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::AddProtection(Protection::From(
        &Filter::Subtype(Subtype::Goblin),
    ))],
};

/// A creature card of the test pool.
macro_rules! creature {
    ($name:expr, $subtypes:expr, $keywords:expr, $abilities:expr $(,)?) => {
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::CREATURE,
                subtypes: $subtypes,
                power: Some(2),
                toughness: Some(4),
                keywords: $keywords,
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    };
}

/// A 2/4 with protection from Goblins.
static ELF: CardDef = creature!(
    "Test Scourge",
    SubtypeWords::NONE,
    Keywords::NONE,
    &[Ability::static_ability(&FROM_GOBLINS)],
);
/// A Goblin 2/4: "{0}: This creature deals 2 damage to target creature."
static GOBLIN_PINGER: CardDef = creature!(
    "Test Goblin",
    GOBLIN,
    Keywords::NONE,
    &[Ability::activated(Cost::NONE)
        .targeting(ANY_CREATURE)
        .effect(&TO_TARGET)],
);
/// A 2/4 with no creature type.
static BEAR: CardDef = creature!("Test Bear", SubtypeWords::NONE, Keywords::NONE, &[]);
/// A 2/4 with changeling: a face that prints every creature type, as the card store builds
/// one whose Oracle text has changeling.
static SHAPESHIFTER: CardDef = creature!(
    "Test Shapeshifter",
    SubtypeWords::new(Subtypes::every(Types::CREATURE)),
    Keywords::CHANGELING,
    &[],
);

/// A free instant: "Deals 2 damage to target creature."
static BOLT: CardDef = vellum_card::definition::card(
    "Test Bolt",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().targeting(ANY_CREATURE).effect(&TO_TARGET)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// [`BOLT`], a Kindred Goblin instant: a Goblin source off the battlefield.
static GOBLIN_BOLT: CardDef = vellum_card::definition::card(
    "Test Goblin Bolt",
    &[Face {
        types: Types::INSTANT.union(Types::KINDRED),
        subtypes: GOBLIN,
        abilities: &[Ability::spell().targeting(ANY_CREATURE).effect(&TO_TARGET)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// Arcane Adaptation's effect, for Goblins: "Creatures you control are Goblins in addition to
/// their other creature types."
static ADAPTATION: CardDef = vellum_card::definition::card(
    "Test Adaptation",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                CREATURE,
                Filter::Whose(&vellum_card::Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Goblin)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Haytham Kenway's static abilities: protection from Assassins, and other Knights you
/// control get +2/+2 and have protection from Assassins.
static KNIGHT_LORD: CardDef = creature!(
    "Test Knight Lord",
    KNIGHT,
    Keywords::NONE,
    &[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Subtype(Subtype::Assassin),
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Knight),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Assassin))),
            ],
        }),
    ],
);

/// A plain 2/4 Knight.
static KNIGHT_ALLY: CardDef = creature!("Test Knight", KNIGHT, Keywords::NONE, &[]);

/// An Assassin 2/4: "{0}: This creature deals 2 damage to target creature."
static ASSASSIN_PINGER: CardDef = creature!(
    "Test Assassin",
    ASSASSIN,
    Keywords::NONE,
    &[Ability::activated(Cost::NONE)
        .targeting(ANY_CREATURE)
        .effect(&TO_TARGET)],
);

/// A non-Assassin 2/4 with the same activated ping ability, for testing a creature that
/// becomes an Assassin.
static BEAR_PINGER: CardDef = creature!(
    "Test Bear Pinger",
    SubtypeWords::NONE,
    Keywords::NONE,
    &[Ability::activated(Cost::NONE)
        .targeting(ANY_CREATURE)
        .effect(&TO_TARGET)],
);

/// A Kindred Assassin instant: "Deals 2 damage to target creature."
static ASSASSIN_BOLT: CardDef = vellum_card::definition::card(
    "Test Assassin Bolt",
    &[Face {
        types: Types::INSTANT.union(Types::KINDRED),
        subtypes: ASSASSIN,
        abilities: &[Ability::spell().targeting(ANY_CREATURE).effect(&TO_TARGET)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A Kindred Assassin Aura: "Enchant creature."
static ASSASSIN_AURA: CardDef = vellum_card::definition::card(
    "Test Assassin Aura",
    &[Face {
        types: Types::ENCHANTMENT.union(Types::KINDRED),
        subtypes: AURA_ASSASSIN,
        abilities: &[Ability::spell().targeting(ANY_CREATURE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A Kindred Assassin Equipment: "Equip {0}."
static ASSASSIN_EQUIPMENT: CardDef = vellum_card::definition::card(
    "Test Assassin Equipment",
    &[Face {
        types: Types::ARTIFACT.union(Types::KINDRED),
        subtypes: EQUIPMENT_ASSASSIN,
        abilities: &[Ability::equip(ManaCost::NONE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Creatures you control are Assassins in addition to their other creature types."
static ASSASSIN_ADAPTATION: CardDef = vellum_card::definition::card(
    "Test Assassin Adaptation",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[CREATURE, Filter::Whose(&Players::You)])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Assassin)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ELF,
    &GOBLIN_PINGER,
    &BEAR,
    &SHAPESHIFTER,
    &BOLT,
    &GOBLIN_BOLT,
    &ADAPTATION,
    &KNIGHT_LORD,
    &KNIGHT_ALLY,
    &ASSASSIN_PINGER,
    &BEAR_PINGER,
    &ASSASSIN_BOLT,
    &ASSASSIN_AURA,
    &ASSASSIN_EQUIPMENT,
    &ASSASSIN_ADAPTATION,
]);

fn game() -> Game {
    let g = Game::with(
        &CARDS,
        &[
            (12, LAND.name),
            (1, ELF.name),
            (2, GOBLIN_PINGER.name),
            (2, BEAR.name),
            (1, SHAPESHIFTER.name),
            (2, BOLT.name),
            (2, GOBLIN_BOLT.name),
            (1, ADAPTATION.name),
            (1, KNIGHT_LORD.name),
            (2, KNIGHT_ALLY.name),
            (2, ASSASSIN_PINGER.name),
            (2, BEAR_PINGER.name),
            (2, ASSASSIN_BOLT.name),
            (2, ASSASSIN_AURA.name),
            (2, ASSASSIN_EQUIPMENT.name),
            (1, ASSASSIN_ADAPTATION.name),
        ],
        Profile::EXACT,
    );
    assert!(g.t.can(Capability::ClassProtection));
    g
}

/// The objects the open decision offers.
fn offered(g: &mut Game) -> Vec<Slot> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.object(Choice(i as u16)))
        .collect()
}

/// Answers every decision with `at` where it is offered, else the first option, until the
/// player with priority could pass.
fn choose_target(g: &mut Game, at: Slot) {
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            return;
        }
        g.choose(object_index(&d, at).unwrap_or(Choice(0)));
    }
}

/// The elf of the starting player's, attacking the other player, and whether `blocker` may
/// block it.
fn may_block_attacking_elf(g: &mut Game, elf: Slot, blocker: Slot) -> bool {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    if !g.s.object(elf).is_attacking() {
        g.s.declare_attacker(g.s.permanent_at(elf).unwrap(), g.them);
    }
    crate::facade::combat::can_block(&g.s, &g.t, blocker, elf)
}

/// Deals 2 damage from `source` to the permanent `to` outside combat, as an effect does, and
/// returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Slot) -> u8 {
    let to = Recipient::Permanent(g.s.object_ref(to));
    let source = g.s.object_ref(source);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, 2, false).unwrap()
}

#[test]
fn a_goblin_cannot_block_it_and_a_creature_of_no_type_can() {
    let mut g = game();
    let elf = g.give(g.me, ELF.name, Zone::Battlefield);
    let goblin = g.give(g.them, GOBLIN_PINGER.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    assert!(!may_block_attacking_elf(&mut g, elf, goblin));
    assert!(may_block_attacking_elf(&mut g, elf, bear));
}

#[test]
fn damage_from_a_goblin_is_prevented() {
    let mut g = game();
    let elf = g.give(g.me, ELF.name, Zone::Battlefield);
    let goblin = g.give(g.them, GOBLIN_PINGER.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, goblin, elf), 0);
    assert_eq!(deal(&mut g, bear, elf), 2);
    assert_eq!(g.s.object(elf).damage(), 2);
}

#[test]
fn a_goblins_ability_and_a_goblin_spell_cannot_target_it() {
    let mut g = game();
    let elf = g.give(g.them, ELF.name, Zone::Battlefield);
    let goblin = g.give(g.me, GOBLIN_PINGER.name, Zone::Battlefield);
    let spell = g.give(g.me, GOBLIN_BOLT.name, Zone::Hand);
    g.main(g.me);
    g.pick(Opt::Activate {
        slot: goblin,
        ability: ObjectAbility::own(0),
    });
    assert!(!offered(&mut g).contains(&elf));
    choose_target(&mut g, goblin);
    g.pass_both();
    // The Goblin is the only creature it could target, and it is a Goblin spell.
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.pick(cast(spell));
    assert!(!offered(&mut g).contains(&elf));
    choose_target(&mut g, bear);
    g.pass_both();
    assert_eq!(g.s.object(elf).damage(), 0);
}

#[test]
fn a_spell_that_is_no_goblin_targets_it_though_its_controller_controls_goblins() {
    let mut g = game();
    let elf = g.give(g.them, ELF.name, Zone::Battlefield);
    g.give(g.me, GOBLIN_PINGER.name, Zone::Battlefield);
    let bolt = g.give(g.me, BOLT.name, Zone::Hand);
    g.main(g.me);
    g.pick(cast(bolt));
    assert!(offered(&mut g).contains(&elf));
    choose_target(&mut g, elf);
    g.pass_both();
    assert_eq!(g.s.object(elf).damage(), 2);
}

#[test]
fn a_creature_that_becomes_a_goblin_is_a_goblin_source() {
    let mut g = game();
    let elf = g.give(g.me, ELF.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    assert!(may_block_attacking_elf(&mut g, elf, bear));
    g.give(g.them, ADAPTATION.name, Zone::Battlefield);
    assert!(!may_block_attacking_elf(&mut g, elf, bear));
    assert_eq!(deal(&mut g, bear, elf), 0);
}

#[test]
fn a_changeling_is_a_goblin_source() {
    let mut g = game();
    let elf = g.give(g.me, ELF.name, Zone::Battlefield);
    let shapeshifter = g.give(g.them, SHAPESHIFTER.name, Zone::Battlefield);
    assert!(!may_block_attacking_elf(&mut g, elf, shapeshifter));
    assert_eq!(deal(&mut g, shapeshifter, elf), 0);
}

#[test]
fn granted_protection_from_assassins_stops_blocking() {
    let mut g = game();
    g.give(g.me, KNIGHT_LORD.name, Zone::Battlefield);
    let knight = g.give(g.me, KNIGHT_ALLY.name, Zone::Battlefield);
    let assassin = g.give(g.them, ASSASSIN_PINGER.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    assert!(!may_block_attacking_elf(&mut g, knight, assassin));
    assert!(may_block_attacking_elf(&mut g, knight, bear));
    g.give(g.them, ASSASSIN_ADAPTATION.name, Zone::Battlefield);
    assert!(!may_block_attacking_elf(&mut g, knight, bear));
}

#[test]
fn granted_protection_from_assassins_stops_targeting() {
    let mut g = game();
    g.give(g.them, KNIGHT_LORD.name, Zone::Battlefield);
    let knight = g.give(g.them, KNIGHT_ALLY.name, Zone::Battlefield);
    let assassin = g.give(g.me, ASSASSIN_PINGER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR_PINGER.name, Zone::Battlefield);
    let spell = g.give(g.me, ASSASSIN_BOLT.name, Zone::Hand);
    g.main(g.me);
    // An Assassin creature's ability cannot target the protected Knight.
    g.pick(Opt::Activate {
        slot: assassin,
        ability: ObjectAbility::own(0),
    });
    assert!(!offered(&mut g).contains(&knight));
    choose_target(&mut g, assassin);
    g.pass_both();
    // A Kindred Assassin spell cannot target the protected Knight.
    g.pick(cast(spell));
    assert!(!offered(&mut g).contains(&knight));
    choose_target(&mut g, assassin);
    g.pass_both();
    // A non-Assassin creature can target it, until it becomes an Assassin.
    g.pick(Opt::Activate {
        slot: bear,
        ability: ObjectAbility::own(0),
    });
    assert!(offered(&mut g).contains(&knight));
    choose_target(&mut g, bear);
    g.pass_both();
    g.give(g.me, ASSASSIN_ADAPTATION.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: bear,
        ability: ObjectAbility::own(0),
    });
    assert!(!offered(&mut g).contains(&knight));
}

#[test]
fn granted_protection_from_assassins_prevents_damage() {
    let mut g = game();
    g.give(g.me, KNIGHT_LORD.name, Zone::Battlefield);
    let knight = g.give(g.me, KNIGHT_ALLY.name, Zone::Battlefield);
    let assassin = g.give(g.them, ASSASSIN_PINGER.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, assassin, knight), 0);
    assert_eq!(deal(&mut g, bear, knight), 2);
    g.give(g.them, ASSASSIN_ADAPTATION.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, bear, knight), 0);
}

#[test]
fn granted_protection_from_assassins_stops_enchanting_and_equipping() {
    let mut g = game();
    let knight = g.give(g.me, KNIGHT_ALLY.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let pinger = g.give(g.me, BEAR_PINGER.name, Zone::Battlefield);
    let aura = g.give(g.them, ASSASSIN_AURA.name, Zone::Battlefield);
    let equipment = g.give(g.me, ASSASSIN_EQUIPMENT.name, Zone::Battlefield);
    // Attach both before the Knight lord enters, then check SBA removes both (CR 702.16c, d).
    g.s.board().attach(aura, knight);
    g.s.board().attach(equipment, knight);
    assert_eq!(g.s.object(aura).attached_to(), Some(knight));
    assert_eq!(g.s.object(equipment).attached_to(), Some(knight));
    g.give(g.me, KNIGHT_LORD.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.object(aura).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(equipment).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(equipment).attached_to(), None);
    // An Assassin Aura cannot enchant the protected Knight, though it can enchant a non-Knight.
    let aura2 = g.give(g.them, ASSASSIN_AURA.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert!(!crate::facade::actions::attach::may_enchant(
        &g.s, &g.t, aura2, knight
    ));
    assert!(crate::facade::actions::attach::may_enchant(
        &g.s, &g.t, aura2, bear
    ));
    // Equipping with an Assassin Equipment cannot target the protected Knight, only the Bears.
    g.main(g.me);
    g.pick(Opt::Activate {
        slot: equipment,
        ability: ObjectAbility::own(0),
    });
    assert!(!offered(&mut g).contains(&knight));
    assert!(offered(&mut g).contains(&bear));
    assert!(offered(&mut g).contains(&pinger));
}
