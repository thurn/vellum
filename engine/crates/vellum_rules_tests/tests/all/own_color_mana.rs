//! "{T}: Add one mana of any of this creature's colors. Spend this mana only to activate an ability
//! of a creature. Activate only if this creature has another activated ability.", given to each
//! creature a player controls: which creatures make mana, of which colors and for what
//! ([CR 602.5]): "A player can't begin to activate an ability that's prohibited from being
//! activated."
//!
//! [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025

use vellum_card::effect::build::{gain_life, you};
use vellum_card::prelude::{creature_you_control, permanents};
use vellum_card::{
    Ability, AbilityIx, Added, AlsoPays, CardDef, Colors, Condition, Cost, CostPart, Face, Filter,
    LayerSpec, ManaChange, ManaColor, ManaRestriction, ManaSet, Modification, ObjectAbility,
    Subtype, Subtypes, Tapped, Term, Types, Words, ZoneSet, mana as cost,
};

use super::cast::{Game, index_of};
use crate::facade::decision::DecisionKind;
use crate::facade::filter::Evaluate;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Keyworded, Paying};
use crate::facade::state::Zone;
use crate::facade::{Bitboard, CardTable, Decklist, Opt, Payment, Profile};

static CREATURE_ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOf(&Filter::Types(Types::CREATURE)),
    rider: None,
};

/// Gives each creature its controller has the ability. It is an enchantment, so that it has none
/// itself.
static GUIDE: CardDef = vellum_card::card(
    "Test Guide",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::mana_of(Cost::TAP, &[Term::colors_of_this()])
            .spent_only(&CREATURE_ABILITIES)
            .only_if(&Condition::HasAnotherActivatedAbility)])],
);

/// "{W}: You gain 1 life."
const GAIN: Ability = Ability::activated(Cost::mana(cost("{W}"))).effect(&gain_life(you(), 1));

const fn creature(name: &'static str, face: &'static [Face]) -> CardDef {
    vellum_card::card(name, face)
}
const BODY: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1);

static WHITE_BLUE: CardDef = creature(
    "Test White Blue",
    &[BODY
        .colors(Colors(Colors::WHITE.0 | Colors::BLUE.0))
        .abilities(&[GAIN])],
);
static COLORLESS: CardDef = creature("Test Colorless", &[BODY.abilities(&[GAIN])]);
static PLAIN: CardDef = creature("Test Plain", &[BODY.colors(Colors::WHITE)]);
/// Its other activated ability can't be activated from the battlefield.
static CYCLER: CardDef = creature(
    "Test Cycler",
    &[BODY
        .colors(Colors::WHITE)
        .abilities(&[Ability::cycling(cost("{2}"))])],
);
/// Its other activated ability is a mana ability.
static ELF: CardDef = creature(
    "Test Elf",
    &[BODY
        .colors(Colors::WHITE)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);
/// A land creature whose other activated ability is that of its basic land type (CR 305.6).
static DRYAD: CardDef = creature(
    "Test Dryad",
    &[BODY
        .types(Types::CREATURE.union(Types::LAND))
        .subtypes(Subtypes::of(&[Subtype::Forest]))
        .colors(Colors::WHITE)],
);
/// "{T}, Sacrifice this creature: Add one mana of any color."
static HOARD: CardDef = creature(
    "Test Hoard",
    &[BODY.colors(Colors::WHITE).abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(1),
    )])],
);

/// "Whenever a player taps a land for mana, that player adds one mana of any type that land
/// produced": a triggered mana ability (CR 605.1b).
static FLARE: CardDef = vellum_card::card(
    "Test Flare",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ManaChange::adds(
            Tapped::A(Filter::Types(Types::LAND)),
            Added::TypeProduced,
        ))])],
);
/// "If you tap a land for mana, it produces twice as much of that mana instead": a replacement
/// effect (CR 106.12b).
static DOUBLER: CardDef = vellum_card::card(
    "Test Doubler",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ManaChange::Multiplies {
            tapped: Filter::Types(Types::LAND),
            by: 2,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &GUIDE,
    &WHITE_BLUE,
    &COLORLESS,
    &PLAIN,
    &CYCLER,
    &ELF,
    &DRYAD,
    &HOARD,
]);
const DECK: &Decklist = &[
    (4, "Test Guide"),
    (4, "Test White Blue"),
    (4, "Test Colorless"),
    (4, "Test Plain"),
    (4, "Test Cycler"),
    (4, "Test Elf"),
    (4, "Test Dryad"),
    (4, "Test Hoard"),
];

/// Cards of [`CARDS`] with the two that change the mana lands make.
static MANA_CARDS: CardTable = CardTable::new(&[
    &GUIDE,
    &WHITE_BLUE,
    &PLAIN,
    &CYCLER,
    &ELF,
    &DRYAD,
    &HOARD,
    &FLARE,
    &DOUBLER,
]);
const MANA_DECK: &Decklist = &[
    (4, "Test Guide"),
    (4, "Test White Blue"),
    (4, "Test Plain"),
    (4, "Test Cycler"),
    (4, "Test Elf"),
    (4, "Test Dryad"),
    (4, "Test Hoard"),
    (4, "Test Flare"),
    (4, "Test Doubler"),
];

fn game(payment: Payment) -> Game {
    Game::with(
        &CARDS,
        DECK,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

const fn own(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(index)),
    }
}

const fn granted(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Granted(index),
    }
}

/// Whether the player can pay `price` for an ability of the creature in `slot`.
fn pays(g: &mut Game, slot: Slot, price: &'static str) -> bool {
    g.current();
    let paying = Paying::activating(&g.s, &g.t, slot, Keyworded::No);
    mana::payable(&g.s, &g.t, g.me, cost(price), Bitboard::EMPTY, paying).unwrap()
}

/// Each creature makes mana of its own colors only, and none if it is colorless or has no other
/// activated ability. Cycling, a mana ability and a basic land type's ability are all another.
#[test]
fn a_creature_with_another_activated_ability_makes_its_own_colors() {
    for (source, colors) in [
        (&WHITE_BLUE, "WU"),
        (&COLORLESS, ""),
        (&PLAIN, ""),
        (&CYCLER, "W"),
        (&ELF, "WG"),
        (&DRYAD, "WG"),
        (&HOARD, "WUBRG"),
    ] {
        for (color, price) in [
            ("W", "{W}"),
            ("U", "{U}"),
            ("B", "{B}"),
            ("R", "{R}"),
            ("G", "{G}"),
        ] {
            let mut g = game(Payment::KeepMostPayable);
            g.give(g.me, GUIDE.name, Zone::Battlefield);
            let target = g.give(g.me, COLORLESS.name, Zone::Battlefield);
            g.give(g.me, source.name, Zone::Battlefield);
            assert_eq!(
                pays(&mut g, target, price),
                colors.contains(color),
                "{} for {price}",
                source.name
            );
            assert!(!pays(&mut g, target, "{W}{W}"), "one mana each");
        }
    }
}

/// Two of them make one mana each, whichever colors they have.
#[test]
fn two_creatures_pay_two_colors() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, GUIDE.name, Zone::Battlefield);
    let a = g.give(g.me, WHITE_BLUE.name, Zone::Battlefield);
    g.give(g.me, CYCLER.name, Zone::Battlefield);
    assert!(pays(&mut g, a, "{W}{U}"));
    assert!(pays(&mut g, a, "{W}{W}"));
    assert!(!pays(&mut g, a, "{U}{U}"));
    // The mana of either pays for no ability of a creature card in another zone.
    let buried = g.give(g.me, CYCLER.name, Zone::Hand);
    assert!(!pays(&mut g, buried, "{W}"));
}

/// With two such effects, a creature with no activated ability of its own has two of these
/// abilities, and each is another beside the other.
#[test]
fn two_instances_of_the_ability_are_each_another() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, GUIDE.name, Zone::Battlefield);
    let target = g.give(g.me, COLORLESS.name, Zone::Battlefield);
    g.give(g.me, PLAIN.name, Zone::Battlefield);
    assert!(!pays(&mut g, target, "{W}"));
    g.give(g.me, GUIDE.name, Zone::Battlefield);
    assert!(pays(&mut g, target, "{W}"));
}

/// The controller of the effect alone has the mana: an opponent's creature makes none, whichever
/// player's turn it is.
#[test]
fn an_opponents_creature_makes_none() {
    let mut g = game(Payment::KeepMostPayable);
    let them = g.s.opponents_of(g.me).in_seat_order().next().unwrap();
    g.give(g.me, GUIDE.name, Zone::Battlefield);
    let theirs = g.give(them, WHITE_BLUE.name, Zone::Battlefield);
    g.current();
    let paying = Paying::activating(&g.s, &g.t, theirs, Keyworded::No);
    assert_eq!(
        mana::payable(&g.s, &g.t, them, cost("{W}"), Bitboard::EMPTY, paying),
        Ok(false)
    );
}

/// A creature taps for the cost of its own ability.
#[test]
fn a_creature_pays_for_its_own_ability() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, GUIDE.name, Zone::Battlefield);
    let slot = g.give(g.me, WHITE_BLUE.name, Zone::Battlefield);
    let life = g.s.player(g.me).life();
    g.pick(own(slot, 0));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    assert!(g.s.object(slot).is_tapped());
    assert!(g.s.player(g.me).remembered_mana().is_empty());
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);
}

/// At priority the player chooses among the creature's colors, and the mana keeps its restriction.
#[test]
fn at_priority_its_controller_chooses_the_color() {
    let mut g = game(Payment::Manual);
    g.give(g.me, GUIDE.name, Zone::Battlefield);
    let slot = g.give(g.me, WHITE_BLUE.name, Zone::Battlefield);
    let plain = g.give(g.me, PLAIN.name, Zone::Battlefield);
    let d = g.current();
    assert!(index_of(&d, granted(plain, 0)).is_none());
    g.pick(granted(slot, 0));
    let d = g.current();
    let color = |color: ManaColor| Opt::Number(color.index() as u8);
    assert!(index_of(&d, color(ManaColor::White)).is_some());
    assert!(index_of(&d, color(ManaColor::Red)).is_none());
    g.pick(color(ManaColor::Blue));
    assert!(g.s.object(slot).is_tapped());
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
    let floating = g.s.player(g.me).remembered_mana();
    assert_eq!(floating.len(), 1);
    assert_eq!(floating[0].color, ManaColor::Blue);
    assert_eq!(
        g.t.restriction_id(&CREATURE_ABILITIES),
        Some(floating[0].restriction)
    );
}

/// A creature that sacrifices itself for mana still can at priority beside the given ability.
#[test]
fn a_treasure_creature_can_still_be_sacrificed_at_priority() {
    let mut g = game(Payment::Manual);
    g.give(g.me, GUIDE.name, Zone::Battlefield);
    let hoard = g.give(g.me, HOARD.name, Zone::Battlefield);
    // Keeps the player's priority.
    g.give(g.me, COLORLESS.name, Zone::Battlefield);
    let d = g.current();
    assert!(index_of(&d, granted(hoard, 0)).is_some());
    g.pick(own(hoard, 0));
    let d = g.current();
    g.choose(index_of(&d, Opt::Number(ManaColor::Red.index() as u8)).unwrap());
    assert_eq!(g.s.object(hoard).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 1);
}

/// Without a restriction or a condition, as on a permanent's own ability, the colors are the same,
/// and a creature that its cost sacrifices had the colors it last had (CR 608.2h).
#[test]
fn a_permanents_own_ability_makes_its_colors() {
    static PRISM: CardDef = creature(
        "Test Prism",
        &[BODY
            .colors(Colors(Colors::BLUE.0 | Colors::RED.0))
            .abilities(&[Ability::mana_of(Cost::TAP, &[Term::colors_of_this()])])],
    );
    static SHARD: CardDef = creature(
        "Test Shard",
        &[BODY.colors(Colors::RED).abilities(&[Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
            &[Term::colors_of_this()],
        )])],
    );
    static OWN: CardTable = CardTable::new(&[&PRISM, &SHARD]);
    let deck: &Decklist = &[(10, "Test Prism"), (10, "Test Shard")];
    for (source, prices) in [
        (&PRISM, [("{U}", true), ("{R}", true), ("{W}", false)]),
        (&SHARD, [("{U}", false), ("{R}", true), ("{W}", false)]),
    ] {
        for (price, paid) in prices {
            let mut g = Game::with(&OWN, deck, Profile::EXACT);
            let slot = g.give(g.me, source.name, Zone::Battlefield);
            g.current();
            let price = cost(price);
            let none = Bitboard::EMPTY;
            let nothing = Paying::NOTHING;
            let mut off = crate::facade::replacement::event::Sink::off();
            let plans =
                mana::plans(&g.s, &g.t, &mut off, g.me, price, none, false, nothing).unwrap();
            assert_eq!(!plans.is_empty(), paid, "{} for {price:?}", source.name);
            if let Some(plan) = plans.get(0) {
                mana::pay(&mut g.s, &g.t, &mut off, g.me, price, none, plan, nothing).unwrap();
                assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
                assert_eq!(g.s.object(slot).on_battlefield(), source.name == PRISM.name);
            }
        }
    }
}

/// "With activated abilities that aren't mana abilities" (CR 605.1a), of a permanent and of a card
/// in a graveyard.
#[test]
fn a_mana_ability_is_no_other_activated_ability() {
    for (card, has) in [
        (&WHITE_BLUE, true),
        (&CYCLER, true),
        (&PLAIN, false),
        (&ELF, false),
        (&DRYAD, false),
        (&HOARD, false),
    ] {
        for zone in [Zone::Battlefield, Zone::Graveyard] {
            let mut g = game(Payment::KeepMostPayable);
            // What gives a permanent a mana ability gives it none of these.
            g.give(g.me, GUIDE.name, Zone::Battlefield);
            let slot = g.give(g.me, card.name, zone);
            g.current();
            let filter = Filter::HasNonManaActivatedAbility;
            assert_eq!(
                filter.matches(&g.s, &g.t, slot, g.me, &Words::NONE),
                has,
                "{} in {zone:?}",
                card.name
            );
        }
    }
}

/// "That has an activated ability with {T} in its cost" (CR 107.5): a mana ability and one that an
/// effect gave count.
#[test]
fn a_tap_ability_may_be_a_mana_ability_or_a_granted_one() {
    let filter = Filter::HasTapAbility;
    for guided in [false, true] {
        for (card, has) in [(&PLAIN, false), (&ELF, true), (&DRYAD, true)] {
            let mut g = game(Payment::KeepMostPayable);
            if guided {
                g.give(g.me, GUIDE.name, Zone::Battlefield);
            }
            let slot = g.give(g.me, card.name, Zone::Battlefield);
            g.current();
            assert_eq!(
                filter.matches(&g.s, &g.t, slot, g.me, &Words::NONE),
                has || guided,
                "{} with a guide: {guided}",
                card.name
            );
        }
    }
}

/// "With a mana ability", of a permanent, which a static ability may have given it one, and of a
/// card in a library: activated (CR 605.1a), triggered (CR 605.1b) or a basic land type's, and no
/// replacement effect.
#[test]
fn a_mana_ability_is_activated_triggered_or_a_land_types() {
    for (card, permanent, in_library) in [
        (&WHITE_BLUE, true, false),
        (&CYCLER, true, false),
        (&PLAIN, true, false),
        (&ELF, true, true),
        (&DRYAD, true, true),
        (&HOARD, true, true),
        (&FLARE, true, true),
        (&DOUBLER, false, false),
        (&GUIDE, false, false),
    ] {
        for (zone, has) in [(Zone::Battlefield, permanent), (Zone::Library, in_library)] {
            let mut g = Game::with(&MANA_CARDS, MANA_DECK, Profile::EXACT);
            // It gives each creature its controller has a mana ability.
            g.give(g.me, GUIDE.name, Zone::Battlefield);
            let slot = g.give(g.me, card.name, zone);
            g.current();
            assert_eq!(
                Filter::HasManaAbility.matches(&g.s, &g.t, slot, g.me, &Words::NONE),
                has,
                "{} in {zone:?}",
                card.name
            );
        }
    }
}
