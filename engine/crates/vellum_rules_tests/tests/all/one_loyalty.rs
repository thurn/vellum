//! "As long as you control a creature, if damage dealt to a planeswalker you control of the chosen
//! type would result in all loyalty counters on it being removed, instead all but one of those
//! counters are removed", and the choice of a planeswalker type it reads ([CR 205.3j]):
//! "Planeswalkers have their own unique set of subtypes; these subtypes are called planeswalker
//! types."
//!
//! [CR 205.3j]: https://yawgatog.com/resources/magic-rules/#R2053j

use vellum_card::DamageInstruction;
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Cost, Effect, Face, Filter, Keywords, LayerSpec, Modification,
    Objects, Players, TargetSpec, Trigger, Types, Zone as CardZone, card, exists, permanents,
    target,
};
use vellum_card::{ChosenKind, Recipients, Replacement, Subtype, SubtypeWords, Subtypes};
use vellum_kernel::chosen::{ANOTHER, ChosenValue, numbers};

use super::LAND;
use super::cast::Game;
use super::events::resolve_all;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile};

const fn creature(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const fn walker(subtype: &'static [Subtype]) -> Face {
    Face {
        types: Types::PLANESWALKER,
        subtypes: SubtypeWords::new(Subtypes::of(subtype)),
        loyalty: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

const YOURS: Filter = Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Whose(&Players::You),
    Filter::Chosen(ChosenKind::PlaneswalkerType),
]);

static HALO: CardDef = card(
    "Test Halo",
    &[enchantment(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::PlaneswalkerType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(YOURS),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::replacing(&Replacement::leave_one_loyalty(&YOURS))
            .only_if(&exists(&permanents(creature_you_control()))),
    ])],
);
static JACE: CardDef = card("Test Jace", &[walker(&[Subtype::Jace])]);
static AJANI: CardDef = card("Test Ajani", &[walker(&[Subtype::Ajani])]);
/// A Jace with loyalty 3 that is also a 1/9 creature.
static LIVING_JACE: CardDef = card(
    "Test Living Jace",
    &[Face {
        types: Types::PLANESWALKER.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(9),
        ..walker(&[Subtype::Jace])
    }],
);
static BEAR: CardDef = card("Test Bear", &[creature(2, 2)]);
static OGRE: CardDef = card("Test Ogre", &[creature(5, 5)]);
static VAMPIRE: CardDef = card(
    "Test Vampire",
    &[Face {
        keywords: Keywords::LIFELINK,
        ..creature(3, 3)
    }],
);
const YOUR_CREATURES: Objects = Objects::All {
    zone: CardZone::Battlefield,
    filter: creature_you_control(),
};
/// "Creatures you control each deal damage equal to their power to target permanent."
static VOLLEY: CardDef = card(
    "Test Volley",
    &[enchantment(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::permanent(Filter::Types(Types::PLANESWALKER)))
        .effect(&Effect::Damage(
            DamageInstruction::DealDamageFrom {
                from: YOUR_CREATURES,
                to: &Recipients::Permanents(target()),
                amount: Amount::Power(YOUR_CREATURES),
            },
        ))])],
);
/// "Whenever a creature is dealt excess noncombat damage, you gain that much life."
static TALLY: CardDef = card(
    "Test Tally",
    &[enchantment(&[Ability::triggered(
        &Trigger::a_creature_dealt_excess_noncombat_damage(Filter::Types(Types::CREATURE)),
    )
    .effect(&Effect::GainLife {
        player: Players::You,
        amount: Amount::Carried,
    })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &HALO,
    &JACE,
    &AJANI,
    &LIVING_JACE,
    &BEAR,
    &OGRE,
    &VAMPIRE,
    &VOLLEY,
    &TALLY,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, HALO.name),
    (1, JACE.name),
    (1, AJANI.name),
    (1, LIVING_JACE.name),
    (1, BEAR.name),
    (2, OGRE.name),
    (1, VAMPIRE.name),
    (1, VOLLEY.name),
    (1, TALLY.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

/// Gives `player` a Halo that chose `subtype`.
fn halo(g: &mut Game, player: Seat, subtype: Subtype) {
    let slot = g.give(player, HALO.name, Zone::Battlefield);
    let (n, _) = (g.t.subtypes().planeswalker_types())
        .find(|&(_, each)| each == subtype)
        .unwrap();
    g.s.choose_anew(slot, ChosenValue::PlaneswalkerType(Some(n)))
        .unwrap();
}

fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

/// Has `source` deal `amount` damage to `to`, and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Slot, amount: u8) -> u8 {
    refresh(g);
    let (source, to) = (g.s.object_ref(source), g.s.object_ref(to));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, Recipient::Permanent(to), amount, false)
        .unwrap()
}

fn loyalty(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, CounterKind::Loyalty)
}

/// A permanent of `name` with three loyalty counters.
fn planeswalker(g: &mut Game, player: Seat, name: &str) -> Slot {
    let slot = g.give(player, name, Zone::Battlefield);
    assert_eq!(loyalty(g, slot), 3);
    slot
}

/// The types the game's cards name are offered, then one for every other type.
#[test]
fn a_planeswalker_type_is_chosen_among_those_the_game_names() {
    let g = game();
    let names: Vec<String> = numbers(&g.t, ChosenKind::PlaneswalkerType)
        .map(|n| {
            let value = ChosenValue::<crate::facade::layout::Small>::of_number(
                ChosenKind::PlaneswalkerType,
                n,
            );
            let value = value.unwrap();
            assert_eq!(value.number(), n);
            value.name(&g.t)
        })
        .collect();
    assert_eq!(names, ["Ajani", "Jace", "Another planeswalker type"]);
}

#[test]
fn damage_past_the_last_counter_leaves_one_and_is_all_dealt() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    halo(&mut g, me, Subtype::Jace);
    g.give(me, BEAR.name, Zone::Battlefield);
    let jace = planeswalker(&mut g, me, JACE.name);
    let ogre = g.give(them, OGRE.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, ogre, jace, 1), 1);
    assert_eq!(loyalty(&g, jace), 2, "not all of them would be removed");
    assert_eq!(deal(&mut g, ogre, jace, 2), 2, "exactly all of them");
    assert_eq!(loyalty(&g, jace), 1);
    let vampire = g.give(them, VAMPIRE.name, Zone::Battlefield);
    let life = g.s.player(them).life();
    assert_eq!(deal(&mut g, vampire, jace, 3), 3);
    assert_eq!(loyalty(&g, jace), 1, "the last counter stays again");
    assert_eq!(g.s.player(them).life(), life + 3, "lifelink sees all of it");
}

#[test]
fn it_needs_a_creature_the_chosen_type_and_your_planeswalker() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    halo(&mut g, me, Subtype::Jace);
    let ogre = g.give(them, OGRE.name, Zone::Battlefield);
    let jace = planeswalker(&mut g, me, JACE.name);
    assert_eq!(deal(&mut g, ogre, jace, 5), 5);
    assert_eq!(loyalty(&g, jace), 0, "you control no creature");
    g.give(me, BEAR.name, Zone::Battlefield);
    let ajani = planeswalker(&mut g, me, AJANI.name);
    assert_eq!(deal(&mut g, ogre, ajani, 5), 5);
    assert_eq!(loyalty(&g, ajani), 0, "of another type");
    let theirs = planeswalker(&mut g, them, JACE.name);
    assert_eq!(deal(&mut g, ogre, theirs, 5), 5);
    assert_eq!(loyalty(&g, theirs), 0, "an opponent's");
}

#[test]
fn a_type_no_card_names_is_no_planeswalkers() {
    let mut g = game();
    let me = g.me;
    let halo = g.give(me, HALO.name, Zone::Battlefield);
    let another = ChosenValue::of_number(ChosenKind::PlaneswalkerType, ANOTHER.into()).unwrap();
    g.s.choose_anew(halo, another).unwrap();
    let ogre = g.give(me, OGRE.name, Zone::Battlefield);
    let jace = planeswalker(&mut g, me, JACE.name);
    refresh(&mut g);
    assert!(!g.s.keywords(&g.t, jace).contains(Keywords::HEXPROOF));
    deal(&mut g, ogre, jace, 5);
    assert_eq!(loyalty(&g, jace), 0);
}

#[test]
fn a_planeswalker_of_the_chosen_type_has_hexproof() {
    let mut g = game();
    let me = g.me;
    halo(&mut g, me, Subtype::Jace);
    let [jace, ajani] = [JACE.name, AJANI.name].map(|name| planeswalker(&mut g, me, name));
    refresh(&mut g);
    assert!(g.s.keywords(&g.t, jace).contains(Keywords::HEXPROOF));
    assert!(!g.s.keywords(&g.t, ajani).contains(Keywords::HEXPROOF));
}

/// Two Ogres together deal 10 damage to a planeswalker creature with loyalty 3 and toughness 9, so
/// 7 of it is excess (see CR 120.10), though the first one's damage leaves a loyalty counter for the
/// second one's to remove.
#[test]
fn the_counter_left_takes_nothing_from_excess_damage() {
    let mut g = game();
    let me = g.me;
    halo(&mut g, me, Subtype::Jace);
    let volley = g.give(me, VOLLEY.name, Zone::Battlefield);
    g.give(me, TALLY.name, Zone::Battlefield);
    let ogres = [OGRE.name; 2].map(|name| g.give(me, name, Zone::Battlefield));
    // The Living Jace is a creature you control too, and deals its 1 damage to itself.
    planeswalker(&mut g, me, LIVING_JACE.name);
    refresh(&mut g);
    let life = g.s.player(me).life();
    g.pick(Opt::Activate {
        slot: volley,
        ability: ObjectAbility::own(0),
    });
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(ogres.iter().all(|&ogre| g.s.object(ogre).damage() == 0));
    assert_eq!(g.s.player(me).life(), life + 8, "11 damage less 3");
}
