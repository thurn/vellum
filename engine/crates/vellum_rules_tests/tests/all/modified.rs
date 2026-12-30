//! Modified, equipped, enchanted and multicolored permanents: `Filter::Modified` (CR 700.9),
//! `Filter::Equipped` (CR 301.5a), `Filter::Enchanted` (CR 303.4) and `Filter::Multicolored`
//! (CR 105.2b). Each test shows one edge the rules fix: an opponent's Aura does not modify, a
//! -1/-1 counter does, an attached artifact that is no Equipment does not equip, a static
//! ability over modified creatures follows counters as they come and go, and a creature an
//! effect makes two colors is multicolored while a colorless one is neither.

use vellum_card::effect::build::permanents;
use vellum_card::words::ColorWords;
use vellum_card::{
    Ability, Amount, CardDef, Colors, Comparison, Condition, CounterKind, Face, Filter, Keywords,
    LayerSpec, ManaCost, Modification, Objects, Players, Subtype, Subtypes, Supertypes, Types,
    Words,
};
use vellum_kernel::filter::Evaluate;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::zones::counters;
use crate::facade::{CardTable, Decklist, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

/// "Modified creature you control".
const MODIFIED_YOURS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Modified,
]);

/// "With a legendary Equipment attached to it".
const WITH_RELIC: Filter = Filter::EquippedWith(&Filter::Supertypes(Supertypes::LEGENDARY));

/// A green 2/2.
static BEAR: CardDef = card(
    "Test Modified Bear",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .colors(Colors::GREEN)
        .power_toughness(2, 2),
);

/// A colorless 1/1.
static GOLEM: CardDef = card(
    "Test Modified Golem",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .power_toughness(1, 1),
);

/// An Equipment with no abilities.
static GEAR: CardDef = card(
    "Test Modified Gear",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment])),
);

/// A legendary Equipment with no abilities.
static RELIC: CardDef = card(
    "Test Modified Relic",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .supertypes(Supertypes::LEGENDARY)
        .subtypes(Subtypes::of(&[Subtype::Equipment])),
);

/// "Creatures with a legendary Equipment attached to them have trample."
static CURATOR: CardDef = card(
    "Test Modified Curator",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Types(Types::CREATURE), WITH_RELIC])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        })]),
);

/// An artifact that is no Equipment, as an Equipment an effect made lose its subtype is.
static TRINKET: CardDef = card(
    "Test Modified Trinket",
    &Face::EMPTY.cost(ManaCost::NONE).types(Types::ARTIFACT),
);

/// An Aura with no abilities.
static AURA: CardDef = card(
    "Test Modified Aura",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura])),
);

/// "Modified creatures you control have trample.", Kodama of the West Tree's static ability.
static TRAMPLER: CardDef = card(
    "Test Modified Trampler",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(MODIFIED_YOURS),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        })]),
);

/// "Creatures you control are white in addition to their other colors."
static PAINT: CardDef = card(
    "Test Modified Paint",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(vellum_card::prelude::creature_you_control()),
            condition: None,
            modifications: &[Modification::AddColorWords(ColorWords::new(Colors::WHITE))],
        })]),
);

/// "Aura you control that's attached to a creature".
const YOUR_AURA_ON_A_CREATURE: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::Whose(&Players::You),
    Filter::AttachedTo(&permanents(Filter::Types(Types::CREATURE))),
]);

/// "This creature gets +1/+1 for each Aura you control that's attached to a creature and has
/// trample as long as there are two or more."
static WEAVER: CardDef = card(
    "Test Modified Weaver",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(YOUR_AURA_ON_A_CREATURE)),
                    &Amount::Count(&permanents(YOUR_AURA_ON_A_CREATURE)),
                )],
            }),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    Amount::Count(&permanents(YOUR_AURA_ON_A_CREATURE)),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                )),
                modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
            }),
        ]),
);

/// "All lands are creatures that are still lands."
static WAKER: CardDef = card(
    "Test Modified Waker",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::LAND)),
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        })]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &GOLEM, &GEAR, &TRINKET, &AURA, &TRAMPLER, &PAINT, &RELIC, &CURATOR, &WEAVER,
    &WAKER,
]);

const DECK: &Decklist = &[
    (30, LAND.name),
    (2, BEAR.name),
    (1, GOLEM.name),
    (1, GEAR.name),
    (1, TRINKET.name),
    (2, AURA.name),
    (1, TRAMPLER.name),
    (1, PAINT.name),
    (1, RELIC.name),
    (1, CURATOR.name),
    (1, WEAVER.name),
    (1, WAKER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Puts `name` onto the battlefield under the starting player's control, or with `mine`
/// false under the other player's.
fn put(g: &mut Game, mine: bool, name: &str) -> Slot {
    let player = if mine { g.me } else { g.them };
    g.give(player, name, Zone::Battlefield)
}

fn passes(g: &Game, filter: Filter, slot: Slot) -> bool {
    filter.matches(&g.s, &g.t, slot, g.me, &Words::NONE)
}

fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::default()).unwrap();
}

fn attach(g: &mut Game, attachment: Slot, host: Slot) {
    let attachment = g.s.permanent(g.s.object_ref(attachment)).unwrap();
    let host = g.s.permanent(g.s.object_ref(host)).unwrap();
    g.s.attach(attachment, host);
    refresh(g);
}

fn add_counter(g: &mut Game, slot: Slot, kind: CounterKind) {
    let permanent = g.s.permanent(g.s.object_ref(slot)).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    counters::add(
        &mut game,
        permanent,
        kind,
        1,
        crate::facade::zones::counters::Putter::effect(crate::facade::ids::Seat::P0),
    )
    .unwrap();
    refresh(g);
}

fn remove_counter(g: &mut Game, slot: Slot, kind: CounterKind) {
    let permanent = g.s.permanent(g.s.object_ref(slot)).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    counters::remove(&mut game, permanent, kind, 1, None).unwrap();
    refresh(g);
}

#[test]
fn a_counter_of_any_kind_modifies_a_creature() {
    let mut g = game();
    let bear = put(&mut g, true, BEAR.name);
    assert!(!passes(&g, Filter::Modified, bear));
    // A -1/-1 counter is a counter like any other (see CR 700.9).
    add_counter(&mut g, bear, CounterKind::MinusOne);
    assert!(passes(&g, Filter::Modified, bear));
    assert!(!passes(&g, Filter::Equipped, bear));
    remove_counter(&mut g, bear, CounterKind::MinusOne);
    assert!(!passes(&g, Filter::Modified, bear));
}

#[test]
fn an_equipment_equips_and_modifies_and_an_attached_artifact_that_is_none_does_not() {
    let mut g = game();
    let bear = put(&mut g, true, BEAR.name);
    let trinket = put(&mut g, true, TRINKET.name);
    attach(&mut g, trinket, bear);
    assert!(!passes(&g, Filter::Equipped, bear));
    assert!(!passes(&g, Filter::Modified, bear));
    // An Equipment an opponent controls equips it too.
    let gear = put(&mut g, false, GEAR.name);
    attach(&mut g, gear, bear);
    assert!(passes(&g, Filter::Equipped, bear));
    assert!(passes(&g, Filter::Modified, bear));
    assert!(!passes(&g, Filter::Equipped, gear));
}

/// "With a legendary Equipment attached to it" asks for one that is both: another legendary
/// permanent beside an Equipment that is not doesn't count, and whose Equipment it is doesn't
/// matter (see CR 301.5d). The layers read it as the rules do.
#[test]
fn a_filter_on_the_attached_equipment_reads_the_equipment() {
    let mut g = game();
    put(&mut g, true, CURATOR.name);
    let bear = put(&mut g, true, BEAR.name);
    let relic = put(&mut g, false, RELIC.name);
    let tramples = |g: &Game| g.s.derived(bear).keywords.contains(Keywords::TRAMPLE);
    let gear = put(&mut g, true, GEAR.name);
    attach(&mut g, gear, bear);
    assert!(passes(&g, Filter::Equipped, bear));
    assert!(!passes(&g, WITH_RELIC, bear));
    assert!(!tramples(&g));
    attach(&mut g, relic, bear);
    assert!(passes(&g, WITH_RELIC, bear));
    assert!(tramples(&g));
    assert!(!passes(&g, WITH_RELIC, relic));
}

#[test]
fn only_an_aura_its_controller_controls_modifies_a_creature() {
    let mut g = game();
    let bear = put(&mut g, true, BEAR.name);
    let aura = put(&mut g, false, AURA.name);
    attach(&mut g, aura, bear);
    assert!(passes(&g, Filter::Enchanted { ours: false }, bear));
    assert!(!passes(&g, Filter::Enchanted { ours: true }, bear));
    assert!(!passes(&g, Filter::EnchantedByYou, bear));
    assert!(!passes(&g, Filter::Modified, bear));
    // The Aura changes control: now its controller is the creature's.
    g.s.board().set_controller(aura, g.me);
    refresh(&mut g);
    assert!(passes(&g, Filter::Enchanted { ours: true }, bear));
    assert!(passes(&g, Filter::Modified, bear));
}

#[test]
fn your_aura_on_an_opponents_creature_is_an_aura_you_control() {
    let mut g = game();
    let theirs = put(&mut g, false, BEAR.name);
    let aura = put(&mut g, true, AURA.name);
    attach(&mut g, aura, theirs);
    // See CR 303.4e: the Aura's controller need not be the creature's.
    assert!(passes(&g, Filter::EnchantedByYou, theirs));
    assert!(!passes(&g, Filter::Enchanted { ours: true }, theirs));
}

/// "Each Aura you control that's attached to a creature" asks two permanents: who controls the Aura
/// and whether its host is a creature. Both are results of the layers, so a change of control of
/// the Aura and a land that stops being a creature change the count at once.
#[test]
fn auras_attached_to_creatures_are_counted_by_their_host_and_their_own_controller() {
    let mut g = game();
    let weaver = put(&mut g, true, WEAVER.name);
    let theirs = put(&mut g, false, BEAR.name);
    let land = put(&mut g, true, LAND.name);
    refresh(&mut g);
    let size = |g: &Game| (g.s.power(&g.t, weaver), g.s.toughness(&g.t, weaver));
    let tramples = |g: &Game| g.s.keywords(&g.t, weaver).matches(Keywords::TRAMPLE);
    assert_eq!(size(&g), (1, 1));
    // An Aura that is attached to nothing yet, then to an opponent's creature.
    let first = put(&mut g, true, AURA.name);
    refresh(&mut g);
    assert_eq!(size(&g), (1, 1));
    attach(&mut g, first, theirs);
    assert_eq!(size(&g), (2, 2));
    // An Equipment is no Aura.
    let gear = put(&mut g, true, GEAR.name);
    attach(&mut g, gear, weaver);
    assert_eq!(size(&g), (2, 2));
    // An Aura on a land counts only while the land is a creature.
    let second = put(&mut g, true, AURA.name);
    attach(&mut g, second, land);
    assert_eq!(size(&g), (2, 2));
    assert!(!tramples(&g));
    let waker = put(&mut g, true, WAKER.name);
    refresh(&mut g);
    assert_eq!(size(&g), (3, 3));
    assert!(tramples(&g));
    g.s.move_object(&mut Sink::off(), waker, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&mut g);
    assert_eq!(size(&g), (2, 2));
    assert!(!tramples(&g));
    // An opponent takes the Aura, which stays attached to the same creature.
    g.s.board().set_controller(first, g.them);
    refresh(&mut g);
    assert_eq!(size(&g), (1, 1));
}

#[test]
fn trample_for_modified_creatures_follows_a_counter_as_it_comes_and_goes() {
    let mut g = game();
    put(&mut g, true, TRAMPLER.name);
    let bear = put(&mut g, true, BEAR.name);
    let theirs = put(&mut g, false, BEAR.name);
    refresh(&mut g);
    let trample = |g: &Game, slot| g.s.keywords(&g.t, slot).matches(Keywords::TRAMPLE);
    assert!(!trample(&g, bear));
    add_counter(&mut g, bear, CounterKind::PlusOne);
    assert!(trample(&g, bear));
    add_counter(&mut g, theirs, CounterKind::PlusOne);
    assert!(
        !trample(&g, theirs),
        "only creatures the ability's controller controls"
    );
    remove_counter(&mut g, bear, CounterKind::PlusOne);
    assert!(!trample(&g, bear));
    // An Equipment attached and then unattached.
    let gear = put(&mut g, true, GEAR.name);
    attach(&mut g, gear, bear);
    assert!(trample(&g, bear));
    let permanent = g.s.permanent(g.s.object_ref(gear)).unwrap();
    g.s.unattach(permanent);
    refresh(&mut g);
    assert!(!trample(&g, bear));
}

#[test]
fn a_creature_made_two_colors_is_multicolored_and_a_colorless_one_is_neither() {
    let mut g = game();
    let bear = put(&mut g, true, BEAR.name);
    let golem = put(&mut g, true, GOLEM.name);
    refresh(&mut g);
    assert!(passes(&g, Filter::Colored, bear));
    assert!(!passes(&g, Filter::Multicolored, bear));
    assert!(passes(&g, Filter::ColorCount(1), bear));
    assert!(!passes(&g, Filter::ColorCount(2), bear));
    assert!(passes(&g, Filter::ColorCount(0), golem));
    put(&mut g, true, PAINT.name);
    refresh(&mut g);
    assert!(passes(&g, Filter::Multicolored, bear));
    assert!(passes(&g, Filter::ColorCount(2), bear));
    assert!(!passes(&g, Filter::ColorCount(1), bear));
    assert!(!passes(&g, Filter::ColorCount(3), bear));
    // White alone is one color.
    assert!(!passes(&g, Filter::Multicolored, golem));
    assert!(passes(&g, Filter::ColorCount(1), golem));
    let unpainted = put(&mut g, false, GOLEM.name);
    refresh(&mut g);
    assert!(!passes(&g, Filter::Colored, unpainted));
    assert!(!passes(&g, Filter::Multicolored, unpainted));
    assert!(passes(&g, Filter::ColorCount(0), unpainted));
}

#[test]
fn member_counters_in_static_set_base_pt() {
    use vellum_card::filter::with_counter;
    use vellum_card::{Amount, CounterKind, Objects, Types};

    const LOYALTY: Amount = Amount::Counters(Objects::Those, CounterKind::Loyalty);
    static WALKER: CardDef = CardDef {
        name: "Test Loyalty Walker",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::PLANESWALKER,
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static RUPTURE: CardDef = CardDef {
        name: "Test Spark Rupture",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[Ability::static_ability(&LayerSpec {
                affected: Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        with_counter(CounterKind::Loyalty),
                    ]),
                },
                modifications: &[
                    Modification::LoseAllAbilities,
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetBasePt(&LOYALTY, &LOYALTY),
                ],
                condition: None,
            })],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static TABLE: CardTable = CardTable::new(&[&LAND, &WALKER, &RUPTURE]);
    const LIST: &Decklist = &[(30, LAND.name), (4, WALKER.name), (4, RUPTURE.name)];

    let mut g = Game::with(&TABLE, LIST, Profile::EXACT);
    let w1 = g.give(g.me, WALKER.name, Zone::Battlefield);
    let w2 = g.give(g.me, WALKER.name, Zone::Battlefield);
    let _r = g.give(g.me, RUPTURE.name, Zone::Battlefield);
    let w1_obj = g.s.current(g.s.object_ref(w1)).unwrap();
    let w2_obj = g.s.current(g.s.object_ref(w2)).unwrap();
    g.s.add_counters(w1_obj, CounterKind::Loyalty, 3, false)
        .unwrap();
    g.s.add_counters(w2_obj, CounterKind::Loyalty, 5, false)
        .unwrap();
    refresh(&mut g);
    assert_eq!(g.s.power(&g.t, w1), 3);
    assert_eq!(g.s.toughness(&g.t, w1), 3);
    assert_eq!(g.s.power(&g.t, w2), 5);
    assert_eq!(g.s.toughness(&g.t, w2), 5);
    assert!(g.s.types(&g.t, w1).contains(Types::CREATURE));
    assert!(!g.s.types(&g.t, w1).contains(Types::PLANESWALKER));
    g.s.add_counters(w1_obj, CounterKind::Loyalty, 2, false)
        .unwrap();
    refresh(&mut g);
    assert_eq!(g.s.power(&g.t, w1), 5);
    assert_eq!(g.s.toughness(&g.t, w1), 5);
}
