//! Extort ([CR 702.101a]), squad ([CR 702.157a]), conspire ([CR 702.78a]) and demonstrate
//! ([CR 702.144a]), each on test-only cards: extort's payment as its controller casts a spell,
//! squad's count paid as its creature is cast and the token copies it makes as the creature
//! enters, conspire's tap of two creatures that share a color with the spell and its copy, and
//! demonstrate's copies for its caster and an opponent.
//!
//! [CR 702.101a]: https://yawgatog.com/resources/magic-rules/#R702101a
//! [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a
//! [CR 702.78a]: https://yawgatog.com/resources/magic-rules/#R70278a
//! [CR 702.144a]: https://yawgatog.com/resources/magic-rules/#R702144a

use vellum_card::effect::build::{counter, destroy, lose_life, target};
use vellum_card::{CastingKind, CastingOption, Colors, Cost, CostPart, Players, SpecIx, mana};

use super::cast::{Game, ISLAND, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Castings, Face, FaceIx, ManaColor, ManaCost, ManaSet, Purpose, TargetKind,
    TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A 2/2 for {1}{W} with extort (as Syndic of Tithes).
static EXTORTER: CardDef = vellum_card::card(
    "Test Extorter",
    &[Face {
        cost: mana("{1}{W}"),
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::EXTORT],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 for {1} with "Squad {1}" (as Powder Ganger).
static SQUADDIE: CardDef = vellum_card::card(
    "Test Squaddie",
    &[Face {
        cost: mana("{1}"),
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        casting: &[CastingOption::squad(mana("{1}"))],
        abilities: &[Ability::SQUAD],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static GRAVE_SQUAD_COST: Cost = Cost::of_parts(&[CostPart::exile(4, Zone::Graveyard, Filter::Any)]);

/// A 2/2 for {1} with "Squad—Exile four cards from your graveyard." (as Ruthless Radrat).
static GRAVE_SQUADDIE: CardDef = vellum_card::card(
    "Test Grave Squaddie",
    &[Face {
        cost: mana("{1}"),
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        casting: &[CastingOption::squad_cost(&GRAVE_SQUAD_COST)],
        abilities: &[Ability::SQUAD],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static DISCARD_SQUAD_COST: Cost = Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]);

/// A 3/2 for {1} with "Squad—{1}, Discard a card." (as Thrill-Kill Disciple).
static DISCARD_SQUADDIE: CardDef = vellum_card::card(
    "Test Discard Squaddie",
    &[Face {
        cost: mana("{1}"),
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(2),
        casting: &[CastingOption::squad_cost(&DISCARD_SQUAD_COST)],
        abilities: &[Ability::SQUAD],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A sorcery for {0} that does nothing.
static NOTHING: CardDef = vellum_card::card(
    "Test Copies Nothing",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Counter target spell." for {0}.
static COUNTER: CardDef = vellum_card::card(
    "Test Copies Counter",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Target player loses 1 life."
const LOSE_ONE: &[Ability] = &[Ability::spell()
    .target(&TargetSpec::player())
    .effect(&lose_life(Players::Target(SpecIx::new(0)), 1))];

/// "Target player loses 1 life." for {0} with conspire, of `colors`.
const fn conspirer(colors: Colors) -> Face {
    Face {
        types: Types::INSTANT,
        colors,
        abilities: LOSE_ONE,
        casting: &[CastingOption::Conspire],
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static BLUE_CONSPIRER: CardDef =
    vellum_card::card("Test Blue Conspirer", &[conspirer(Colors::BLUE)]);
static GOLD_CONSPIRER: CardDef = vellum_card::card(
    "Test Gold Conspirer",
    &[conspirer(Colors::BLUE.union(Colors::RED))],
);
static GRAY_CONSPIRER: CardDef =
    vellum_card::card("Test Gray Conspirer", &[conspirer(Colors::NONE)]);

/// A 1/1 of `colors` for {0}.
const fn creature(colors: Colors) -> Face {
    Face {
        types: Types::CREATURE,
        colors,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static PAID_CONSPIRER: CardDef = vellum_card::card(
    "Test Conspirer for Blue",
    &[Face {
        cost: mana("{U}"),
        ..conspirer(Colors::BLUE)
    }],
);

static BLUE_SOURCE: CardDef = vellum_card::card(
    "Test Blue Mana Creature",
    &[Face {
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))],
        ..creature(Colors::BLUE)
    }],
);

static BLUE: CardDef = vellum_card::card("Test Blue Creature", &[creature(Colors::BLUE)]);
static RED: CardDef = vellum_card::card("Test Red Creature", &[creature(Colors::RED)]);
static GRAY: CardDef = vellum_card::card("Test Gray Creature", &[creature(Colors::NONE)]);

/// "Demonstrate. Destroy target creature." for {0}.
static DEMONSTRATOR: CardDef = vellum_card::card(
    "Test Demonstrator",
    &[Face {
        types: Types::SORCERY,
        colors: Colors::WHITE,
        abilities: &[
            Ability::DEMONSTRATE,
            Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&destroy(target())),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND,
    &EXTORTER,
    &SQUADDIE,
    &NOTHING,
    &COUNTER,
    &BLUE_CONSPIRER,
    &PAID_CONSPIRER,
    &BLUE_SOURCE,
    &GOLD_CONSPIRER,
    &GRAY_CONSPIRER,
    &BLUE,
    &RED,
    &GRAY,
    &DEMONSTRATOR,
    &GRAVE_SQUADDIE,
    &DISCARD_SQUADDIE,
]);

const DECK: &Decklist = &[
    (20, "Test Island"),
    (3, EXTORTER.name),
    (3, SQUADDIE.name),
    (3, GRAVE_SQUADDIE.name),
    (3, DISCARD_SQUADDIE.name),
    (3, NOTHING.name),
    (2, COUNTER.name),
    (1, BLUE_CONSPIRER.name),
    (1, PAID_CONSPIRER.name),
    (1, BLUE_SOURCE.name),
    (1, GOLD_CONSPIRER.name),
    (1, GRAY_CONSPIRER.name),
    (2, BLUE.name),
    (2, RED.name),
    (2, GRAY.name),
    (1, DEMONSTRATOR.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Adds `n` mana of `color` to my pool.
fn add(g: &mut Game, color: ManaColor, n: u8) {
    let me = g.me;
    let _ = g.s.add_mana(me, None, color, n).unwrap();
}

fn life(g: &Game, seat: Seat) -> i64 {
    g.s.player(seat).life().into()
}

/// The permanents named `name` on `seat`'s battlefield.
fn named(g: &Game, seat: Seat, name: &str) -> Vec<Slot> {
    crate::fixture_slots(g.s.zone(ZoneKey::Of(seat, Zone::Battlefield)))
        .filter(|&slot| g.s.definition_name(&g.t, slot) == name)
        .collect()
}

/// Lets the stack resolve, both players passing, answering every extort payment with `pay`,
/// and stops at the first priority after it is empty.
fn resolve(g: &mut Game, pay: bool) {
    while !g.s.stack().is_empty() {
        let d = g.current();
        match d.kind {
            DecisionKind::Priority => {
                let pass = index_of(&d, Opt::Pass).expect("a pass");
                g.choose(pass);
            }
            DecisionKind::YesNo => {
                assert_eq!(d.prompt.purpose, Purpose::MayPay, "{d:?}");
                g.pick(if pay { Opt::Yes } else { Opt::No });
            }
            _ => panic!("unexpected {d:?}"),
        }
    }
}

/// Casts a squad creature and answers the count with `times`, which must be offered.
fn cast_squad(g: &mut Game, times: u8) -> Slot {
    let slot = g.give(g.me, SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    let d = g.current();
    if d.kind == DecisionKind::Mode {
        assert_eq!(d.prompt.purpose, Purpose::Squad, "{d:?}");
        g.pick(Opt::Number(times));
    } else {
        assert_eq!(times, 0, "no squad count was asked");
    }
    slot
}

#[test]
fn extort_drains_each_opponent_before_the_spell_resolves() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::White, 1);
    let spell = g.give(g.me, NOTHING.name, Zone::Hand);
    g.pick(cast(spell));
    // The trigger is above the spell, so it resolves first.
    assert_eq!(g.s.stack().len(), 2);
    g.pass_both();
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::YesNo, Purpose::MayPay)
    );
    assert_eq!(d.player, g.me);
    g.pick(Opt::Yes);
    assert_eq!(life(&g, g.them), 19);
    assert_eq!(life(&g, g.me), 21);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
}

#[test]
fn extort_declined_or_unaffordable_changes_no_life() {
    for (mana, pay) in [(1, false), (0, true)] {
        let mut g = game();
        g.give(g.me, EXTORTER.name, Zone::Battlefield);
        add(&mut g, ManaColor::White, mana);
        let spell = g.give(g.me, NOTHING.name, Zone::Hand);
        g.pick(cast(spell));
        resolve(&mut g, pay);
        assert_eq!((life(&g, g.me), life(&g, g.them)), (20, 20), "mana {mana}");
    }
}

#[test]
fn extort_pays_with_black_mana_too() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::Black, 1);
    let spell = g.give(g.me, NOTHING.name, Zone::Hand);
    g.pick(cast(spell));
    resolve(&mut g, true);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (21, 19));
}

#[test]
fn extort_ignores_the_opponents_spells() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::White, 1);
    g.main(g.them);
    let spell = g.give(g.them, NOTHING.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.stack().len(), 1);
    resolve(&mut g, true);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (20, 20));
}

#[test]
fn two_extorts_trigger_and_are_paid_separately() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::White, 2);
    let spell = g.give(g.me, NOTHING.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.stack().len(), 3);
    resolve(&mut g, true);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (22, 18));
}

#[test]
fn squad_makes_a_token_copy_for_each_payment() {
    for times in 0u8..=2 {
        let mut g = game();
        add(&mut g, ManaColor::Colorless, 3);
        let squaddie = cast_squad(&mut g, times);
        // "If it was kicked" does not see squad: its cost is no kicker cost.
        resolve(&mut g, true);
        let all = named(&g, g.me, SQUADDIE.name);
        assert_eq!(all.len(), usize::from(times) + 1, "paid {times} times");
        assert!(all.contains(&squaddie));
        let tokens: Vec<Slot> = all
            .iter()
            .copied()
            .filter(|&slot| g.s.object(slot).is_token())
            .collect();
        assert_eq!(tokens.len(), usize::from(times));
        assert!(!g.s.paid(squaddie, CastingKind::Kicker));
        // A token was not cast and remembers no payment, so its squad trigger makes nothing.
        for token in tokens {
            assert_eq!(g.s.times_kicked(token), 0);
        }
    }
}

#[test]
fn squad_asks_only_what_mana_can_pay() {
    let mut g = game();
    add(&mut g, ManaColor::Colorless, 3);
    let slot = g.give(g.me, SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::Mode, Purpose::Squad)
    );
    let offered: Vec<Opt> = d.candidates.options().collect();
    assert_eq!(
        offered,
        vec![Opt::Number(0), Opt::Number(1), Opt::Number(2)]
    );
}

#[test]
fn a_countered_squad_spell_makes_no_tokens() {
    let mut g = game();
    add(&mut g, ManaColor::Colorless, 3);
    let squaddie = cast_squad(&mut g, 2);
    let counterspell = g.give(g.them, COUNTER.name, Zone::Hand);
    let pass = index_of(&g.current(), Opt::Pass).expect("a pass");
    g.choose(pass);
    g.pick(cast(counterspell));
    resolve(&mut g, true);
    assert_eq!(g.s.object(squaddie).zone(), Zone::Graveyard);
    assert!(named(&g, g.me, SQUADDIE.name).is_empty());
}

#[test]
fn squad_tokens_are_not_cast() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::Colorless, 3);
    cast_squad(&mut g, 2);
    add(&mut g, ManaColor::White, 1);
    // Only the squad spell triggers extort; its two tokens enter uncast.
    resolve(&mut g, true);
    assert_eq!(named(&g, g.me, SQUADDIE.name).len(), 3);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (21, 19));
}

#[test]
fn nonmana_squad_caps_by_available_graveyard_cards() {
    // 3 cards: forced zero is skipped, no squad prompt is asked.
    let mut g = game();
    for _ in 0..3 {
        g.give(g.me, ISLAND.name, Zone::Graveyard);
    }
    add(&mut g, ManaColor::Colorless, 1);
    let slot = g.give(g.me, GRAVE_SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    resolve(&mut g, true);
    assert_eq!(named(&g, g.me, GRAVE_SQUADDIE.name).len(), 1);
    assert_eq!(g.s.graveyard(g.me).len(), 3);

    // 4 cards: offers 0..=1.
    let mut g = game();
    for _ in 0..4 {
        g.give(g.me, ISLAND.name, Zone::Graveyard);
    }
    add(&mut g, ManaColor::Colorless, 1);
    let slot = g.give(g.me, GRAVE_SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::Mode, Purpose::Squad)
    );
    assert_eq!(
        d.candidates.options().collect::<Vec<_>>(),
        vec![Opt::Number(0), Opt::Number(1)]
    );

    // 8 cards: offers 0..=2.
    let mut g = game();
    for _ in 0..8 {
        g.give(g.me, ISLAND.name, Zone::Graveyard);
    }
    add(&mut g, ManaColor::Colorless, 1);
    let slot = g.give(g.me, GRAVE_SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::Mode, Purpose::Squad)
    );
    assert_eq!(
        d.candidates.options().collect::<Vec<_>>(),
        vec![Opt::Number(0), Opt::Number(1), Opt::Number(2)]
    );
}

#[test]
fn nonmana_squad_exiles_four_cards_per_payment_and_makes_copies() {
    for times in 0u8..=2 {
        let mut g = game();
        for _ in 0..8 {
            g.give(g.me, ISLAND.name, Zone::Graveyard);
        }
        add(&mut g, ManaColor::Colorless, 1);
        let slot = g.give(g.me, GRAVE_SQUADDIE.name, Zone::Hand);
        g.pick(cast(slot));
        let d = g.current();
        assert_eq!(
            (d.kind, d.prompt.purpose),
            (DecisionKind::Mode, Purpose::Squad)
        );
        g.pick(Opt::Number(times));
        // If interchangeable cards remain (e.g. choosing 4 of 8), pick first available each time.
        while g.current().kind == DecisionKind::ChooseObject {
            assert_eq!(g.current().prompt.purpose, Purpose::ExileCost);
            g.choose(Choice::Index(0));
        }
        resolve(&mut g, true);
        let all = named(&g, g.me, GRAVE_SQUADDIE.name);
        assert_eq!(all.len(), usize::from(times) + 1, "paid {times} times");
        assert_eq!(g.s.graveyard(g.me).len(), 8 - 4 * usize::from(times));
        let tokens: Vec<Slot> = all
            .iter()
            .copied()
            .filter(|&s| g.s.object(s).is_token())
            .collect();
        assert_eq!(tokens.len(), usize::from(times));
        for token in tokens {
            assert_eq!(g.s.times_kicked(token), 0);
        }
    }
}

#[test]
fn nonmana_squad_with_mana_and_discard_caps_by_both() {
    // 0 extra cards in hand: casting card is not counted in hand, so forced zero is skipped.
    let mut g = game();
    add(&mut g, ManaColor::Colorless, 5);
    let slot = g.give(g.me, DISCARD_SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    resolve(&mut g, true);
    assert_eq!(named(&g, g.me, DISCARD_SQUADDIE.name).len(), 1);

    // 3 mana (base {1} + 2 squad mana), only 1 extra card in hand -> capped at 1.
    let mut g = game();
    add(&mut g, ManaColor::Colorless, 3);
    g.give(g.me, ISLAND.name, Zone::Hand);
    let slot = g.give(g.me, DISCARD_SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::Mode, Purpose::Squad)
    );
    assert_eq!(
        d.candidates.options().collect::<Vec<_>>(),
        vec![Opt::Number(0), Opt::Number(1)]
    );
    g.pick(Opt::Number(1));
    while g.current().kind == DecisionKind::ChooseObject {
        assert_eq!(g.current().prompt.purpose, Purpose::Discard);
        g.choose(Choice::Index(0));
    }
    resolve(&mut g, true);
    assert_eq!(named(&g, g.me, DISCARD_SQUADDIE.name).len(), 2);
    assert_eq!(g.s.graveyard(g.me).len(), 1);

    // 2 distinct cards in hand, 3 mana: squad 2 discards two distinct cards and never reuses one.
    let mut g = game();
    add(&mut g, ManaColor::Colorless, 3);
    let first = g.give(g.me, ISLAND.name, Zone::Hand);
    let second = g.give(g.me, BLUE.name, Zone::Hand);
    let slot = g.give(g.me, DISCARD_SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    g.pick(Opt::Number(2));
    let mut picked = Vec::new();
    while g.current().kind == DecisionKind::ChooseObject {
        let d = g.current();
        assert_eq!(d.prompt.purpose, Purpose::Discard);
        let chosen = d.candidates.object(Choice::Index(0)).expect("a card");
        assert!(
            !picked.contains(&chosen),
            "never pay with the same discard twice"
        );
        picked.push(chosen);
        g.choose(Choice::Index(0));
    }
    resolve(&mut g, true);
    assert_eq!(named(&g, g.me, DISCARD_SQUADDIE.name).len(), 3);
    assert_eq!(g.s.object(first).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(second).zone(), Zone::Graveyard);
}

#[test]
fn nonmana_squad_with_cost_reduction_reduces_total_mana_once() {
    use vellum_card::{RuleChange, SpellCost};

    static REDUCER: CardDef = vellum_card::card(
        "Test Creature Reducer",
        &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Types(Types::CREATURE),
                SpellCost::Less(1),
            ))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    );
    static TABLE: CardTable = CardTable::new(&[&ISLAND, &BLUE, &DISCARD_SQUADDIE, &REDUCER]);
    const LIST: &Decklist = &[
        (30, ISLAND.name),
        (4, BLUE.name),
        (4, DISCARD_SQUADDIE.name),
        (4, REDUCER.name),
    ];

    // Base {1} + squad 2 ({2}) - {1} reduction (applied once) = {2} total mana.
    let mut g = Game::with(&TABLE, LIST, Profile::EXACT);
    g.give(g.me, REDUCER.name, Zone::Battlefield);
    add(&mut g, ManaColor::Colorless, 2);
    g.give(g.me, ISLAND.name, Zone::Hand);
    g.give(g.me, BLUE.name, Zone::Hand);
    let slot = g.give(g.me, DISCARD_SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    let d = g.current();
    assert_eq!(
        d.candidates.options().collect::<Vec<_>>(),
        vec![Opt::Number(0), Opt::Number(1), Opt::Number(2)]
    );
    g.pick(Opt::Number(2));
    while g.current().kind == DecisionKind::ChooseObject {
        g.choose(Choice::Index(0));
    }
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
    resolve(&mut g, true);
    assert_eq!(named(&g, g.me, DISCARD_SQUADDIE.name).len(), 3);
}

/// Casting `slot` with its first casting option, conspire, paid.
fn conspired(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Whether the open priority decision offers casting `slot` with conspire.
fn offers_conspire(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), conspired(slot)).is_some()
}

/// Casts the conspire spell `slot` targeting the opponent, with its cost paid by `tapped`.
fn conspire(g: &mut Game, slot: Slot, tapped: [Slot; 2]) {
    g.pick(conspired(slot));
    let mut tapped = tapped.into_iter();
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            break;
        }
        if d.prompt.purpose == Purpose::TapCost {
            assert_eq!(d.kind, DecisionKind::ChooseObject, "{d:?}");
            g.pick_object(tapped.next().expect("a creature to tap"));
        } else if d.kind == DecisionKind::TriggerOrder {
            g.choose(Choice(0));
        } else {
            g.pick(Opt::Player(g.them));
        }
    }
}

#[test]
fn conspire_taps_two_sharing_creatures_and_copies_the_spell() {
    let mut g = game();
    let a = g.give(g.me, BLUE.name, Zone::Battlefield);
    let b = g.give(g.me, BLUE.name, Zone::Battlefield);
    let spell = g.give(g.me, BLUE_CONSPIRER.name, Zone::Hand);
    assert!(offers_conspire(&mut g, spell));
    conspire(&mut g, spell, [a, b]);
    assert!(g.s.object(a).is_tapped() && g.s.object(b).is_tapped());
    // The spell and its conspire trigger above it.
    assert_eq!(g.s.stack().len(), 2);
    g.pass_both();
    // The copy may keep its target: keep the opponent.
    let d = g.current();
    if d.prompt.purpose == Purpose::Retarget {
        g.choose(Choice(0));
    }
    resolve(&mut g, true);
    assert_eq!(life(&g, g.them), 18);
}

#[test]
fn conspire_cannot_tap_the_same_creature_for_mana() {
    let mut g = game();
    let source = g.give(g.me, BLUE_SOURCE.name, Zone::Battlefield);
    let other = g.give(g.me, BLUE.name, Zone::Battlefield);
    let spell = g.give(g.me, PAID_CONSPIRER.name, Zone::Hand);
    assert!(g.offers_cast(spell));
    assert!(!offers_conspire(&mut g, spell));

    let island = g.give(g.me, ISLAND.name, Zone::Battlefield);
    assert!(offers_conspire(&mut g, spell));
    conspire(&mut g, spell, [source, other]);
    for slot in [source, other, island] {
        assert!(g.s.object(slot).is_tapped());
    }
    assert_eq!(g.s.stack().len(), 2);
}

#[test]
fn conspire_needs_two_creatures_that_share_a_color() {
    // One blue creature and a red one: only one shares a color with the blue spell.
    let mut g = game();
    g.give(g.me, BLUE.name, Zone::Battlefield);
    g.give(g.me, RED.name, Zone::Battlefield);
    let spell = g.give(g.me, BLUE_CONSPIRER.name, Zone::Hand);
    assert!(g.offers_cast(spell));
    assert!(!offers_conspire(&mut g, spell));
    // A tapped creature can't be tapped to pay.
    let mut g = game();
    g.give(g.me, BLUE.name, Zone::Battlefield);
    let tapped = g.give(g.me, BLUE.name, Zone::Battlefield);
    g.s.board().set_tapped(tapped, true);
    let spell = g.give(g.me, BLUE_CONSPIRER.name, Zone::Hand);
    assert!(!offers_conspire(&mut g, spell));
}

#[test]
fn a_multicolored_spell_conspires_with_creatures_of_either_color() {
    let mut g = game();
    let blue = g.give(g.me, BLUE.name, Zone::Battlefield);
    let red = g.give(g.me, RED.name, Zone::Battlefield);
    g.give(g.me, GRAY.name, Zone::Battlefield);
    let spell = g.give(g.me, GOLD_CONSPIRER.name, Zone::Hand);
    assert!(offers_conspire(&mut g, spell));
    g.pick(conspired(spell));
    // Targets are chosen before costs are paid.
    g.pick(Opt::Player(g.them));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::TapCost);
    let offered: Vec<Slot> = (0..d.len())
        .filter_map(|i| d.candidates.object(Choice(i as u16)))
        .collect();
    assert_eq!(
        offered.len(),
        2,
        "the colorless creature shares no color: {d:?}"
    );
    assert!(offered.contains(&blue) && offered.contains(&red));
}

#[test]
fn a_colorless_spell_cannot_conspire() {
    let mut g = game();
    g.give(g.me, GRAY.name, Zone::Battlefield);
    g.give(g.me, GRAY.name, Zone::Battlefield);
    let spell = g.give(g.me, GRAY_CONSPIRER.name, Zone::Hand);
    assert!(g.offers_cast(spell));
    assert!(!offers_conspire(&mut g, spell));
}

#[test]
fn the_conspire_copy_may_change_its_target() {
    let mut g = game();
    let a = g.give(g.me, BLUE.name, Zone::Battlefield);
    let b = g.give(g.me, BLUE.name, Zone::Battlefield);
    let spell = g.give(g.me, BLUE_CONSPIRER.name, Zone::Hand);
    conspire(&mut g, spell, [a, b]);
    g.pass_both();
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    assert_eq!(d.player, g.me);
    g.pick(Opt::Player(g.me));
    resolve(&mut g, true);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (19, 19));
}

#[test]
fn the_conspire_copy_is_not_cast() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    let a = g.give(g.me, BLUE.name, Zone::Battlefield);
    let b = g.give(g.me, BLUE.name, Zone::Battlefield);
    add(&mut g, ManaColor::White, 2);
    let spell = g.give(g.me, BLUE_CONSPIRER.name, Zone::Hand);
    conspire(&mut g, spell, [a, b]);
    // The spell, its conspire trigger and one extort trigger.
    assert_eq!(g.s.stack().len(), 3);
    loop {
        let d = g.current();
        match (d.kind, d.prompt.purpose) {
            (DecisionKind::Priority, _) if g.s.stack().is_empty() => break,
            (DecisionKind::Priority, _) => g.choose(index_of(&d, Opt::Pass).expect("a pass")),
            (DecisionKind::YesNo, Purpose::MayPay) => g.pick(Opt::Yes),
            (_, Purpose::Retarget) => g.choose(Choice(0)),
            _ => panic!("unexpected {d:?}"),
        }
    }
    // Extort drained once, for the cast spell; the copy and the spell each took 1.
    assert_eq!((life(&g, g.me), life(&g, g.them)), (21, 17));
}

/// Casts the demonstrate sorcery targeting `target`, and answers its "may" with `copy`.
fn demonstrate(g: &mut Game, target: Slot, copy: bool) -> Slot {
    let spell = g.give(g.me, DEMONSTRATOR.name, Zone::Hand);
    g.pick(cast(spell));
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        g.pick_object(target);
    }
    assert_eq!(
        g.s.stack().len(),
        2,
        "the spell and its demonstrate trigger"
    );
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    assert_eq!(d.player, g.me);
    g.pick(if copy { Opt::Yes } else { Opt::No });
    spell
}

#[test]
fn demonstrate_declined_makes_no_copies() {
    let mut g = game();
    let theirs = g.give(g.them, BLUE.name, Zone::Battlefield);
    let mine = g.give(g.me, RED.name, Zone::Battlefield);
    demonstrate(&mut g, theirs, false);
    assert_eq!(g.s.stack().len(), 1, "only the spell");
    resolve(&mut g, true);
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
}

#[test]
fn demonstrate_gives_the_opponent_a_copy_that_resolves_first() {
    let mut g = game();
    let theirs = g.give(g.them, BLUE.name, Zone::Battlefield);
    let mine = g.give(g.me, RED.name, Zone::Battlefield);
    let other = g.give(g.them, GRAY.name, Zone::Battlefield);
    demonstrate(&mut g, theirs, true);
    // My copy: a new target, the opponent's other creature.
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Retarget, g.me));
    g.pick(Opt::Object(other));
    // The opponent's copy: they choose its target.
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Retarget, g.them));
    g.pick(Opt::Object(mine));
    assert_eq!(g.s.stack().len(), 3);
    let top = g.s.stack().last().expect("the opponent's copy");
    assert_eq!(top.controller(), g.them, "the opponent controls their copy");
    // The opponent's copy resolves first, destroying my creature.
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(other).zone(), Zone::Battlefield);
    g.pass_both();
    assert_eq!(g.s.object(other).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
    assert!(g.s.stack().is_empty());
}
