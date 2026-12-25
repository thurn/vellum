//! Spells that cost less for each card exiled from hand or creature tapped as they are cast
//! ("you may exile any number of blue cards from your hand"), with the X and the targets chosen
//! before them and with mana that would use the same object up (see CR 601.2b and CR 601.2h).

use vellum_card::prelude::*;

use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decklist, Opt, Payment, Profile};
use vellum_card::{Castings, FaceIx};

static ISLAND: CardDef = card(
    "Test Island",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])],
);

/// A {2}{U} blue creature with no abilities.
static DRAKE: CardDef = card(
    "Test Drake",
    &[Face::EMPTY
        .cost(mana("{2}{U}"))
        .colors(Colors::BLUE)
        .types(Types::CREATURE)
        .power_toughness(3, 3)],
);

/// A blue creature with "{T}: Add {U}."
static ADEPT: CardDef = card(
    "Test Adept",
    &[Face::EMPTY
        .cost(mana("{U}"))
        .colors(Colors::BLUE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])],
);

/// A blue creature with "Exile this card from your hand: Add {U}."
static GUIDE: CardDef = card(
    "Test Guide",
    &[Face::EMPTY
        .cost(mana("{2}{U}"))
        .colors(Colors::BLUE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::This(CostAction::Exile)]),
            ManaSet::one(ManaColor::Blue),
        )
        .in_hand()])],
);

const EXILES: CastingOption = CastingOption::ReducingExileFromHand {
    filter: Filter::Colors(Colors::BLUE),
    less: 2,
};
const TAPS: CastingOption = CastingOption::ReducingTap {
    filter: creature(),
    less: 1,
};

/// {X}{U} instant. You gain X life.
static TIDE: CardDef = card(
    "Test Tide",
    &[Face::EMPTY
        .cost(mana("{X}{U}"))
        .colors(Colors::BLUE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::X,
        })])
        .casting(&[EXILES])],
);

/// {X}{U} instant. Exile target creature with mana value X or less.
static BANISH: CardDef = card(
    "Test Banish",
    &[Face::EMPTY
        .cost(mana("{X}{U}"))
        .colors(Colors::BLUE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), mana_value_at_most_x()]),
            ))
            .effect(&exile(target()))])
        .casting(&[EXILES])],
);

/// {3}{U} sorcery that taps creatures. You gain 1 life.
static RALLY: CardDef = card(
    "Test Rally",
    &[Face::EMPTY
        .cost(mana("{3}{U}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])
        .casting(&[TAPS])],
);

/// {4} sorcery with convoke that taps creatures. You gain 1 life.
static CHORUS: CardDef = card(
    "Test Chorus",
    &[Face::EMPTY
        .cost(mana("{4}"))
        .types(Types::SORCERY)
        .keywords(Keywords::CONVOKE)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])
        .casting(&[TAPS])],
);

/// A {3} colorless creature with no abilities.
static GOLEM: CardDef = card(
    "Test Golem",
    &[Face::EMPTY
        .cost(mana("{3}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)],
);

/// {1}{U} sorcery with convoke that taps creatures. You gain 1 life.
static HYMN: CardDef = card(
    "Test Hymn",
    &[Face::EMPTY
        .cost(mana("{1}{U}"))
        .types(Types::SORCERY)
        .keywords(Keywords::CONVOKE)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])
        .casting(&[TAPS])],
);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND, &DRAKE, &ADEPT, &GUIDE, &TIDE, &BANISH, &RALLY, &CHORUS, &GOLEM, &HYMN,
]);

const DECK: &Decklist = &[
    (12, "Test Island"),
    (10, "Test Drake"),
    (4, "Test Adept"),
    (4, "Test Guide"),
    (2, "Test Tide"),
    (2, "Test Banish"),
    (2, "Test Rally"),
    (2, "Test Chorus"),
    (2, "Test Golem"),
    (2, "Test Hymn"),
];

/// A game with `permanents` on the battlefield and `cards` and `spell` in hand. It returns the
/// slots of the cards and of the spell.
fn with(
    permanents: &[(usize, &CardDef)],
    cards: &[&CardDef],
    spell: &CardDef,
) -> (Game, Vec<Slot>, Slot) {
    let profile = Profile {
        payment: Payment::KeepMostPayable,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, DECK, profile);
    for &(n, def) in permanents {
        for _ in 0..n {
            g.give(g.me, def.name, Zone::Battlefield);
        }
    }
    let hand = (cards.iter())
        .map(|def| g.give(g.me, def.name, Zone::Hand))
        .collect();
    let spell = g.give(g.me, spell.name, Zone::Hand);
    (g, hand, spell)
}

fn cast(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    }
}

fn offered(permanents: &[(usize, &CardDef)], cards: &[&CardDef], spell: &CardDef) -> bool {
    let (mut g, _, spell) = with(permanents, cards, spell);
    index_of(&g.current(), cast(spell)).is_some()
}

/// The greatest X offered as `TIDE` is cast. An X with one legal value is chosen without asking.
fn most_x(permanents: &[(usize, &CardDef)], cards: &[&CardDef]) -> u8 {
    let (mut g, _, spell) = with(permanents, cards, &TIDE);
    g.pick(cast(spell));
    let d = g.current();
    let offered = |&x: &u8| index_of(&d, Opt::Number(x)).is_some();
    (0..=20).rev().find(offered).unwrap_or(0)
}

fn in_zone(g: &Game, slots: &[Slot], zone: Zone) -> usize {
    let there = |slot: &&Slot| g.s.object(**slot).zone() == zone;
    slots.iter().filter(there).count()
}

#[test]
fn x_counts_the_cards_that_could_be_exiled() {
    assert_eq!(most_x(&[(1, &ISLAND)], &[]), 0);
    assert_eq!(most_x(&[(2, &ISLAND)], &[&DRAKE, &DRAKE]), 5);
    // An Island in hand is not blue.
    assert_eq!(most_x(&[(1, &ISLAND)], &[&ISLAND, &DRAKE]), 2);
}

#[test]
fn a_card_exiled_for_mana_is_not_also_exiled_for_the_cost() {
    // One Guide makes the {U}, and only the other takes {2} off.
    assert!(!offered(&[], &[&DRAKE, &DRAKE], &TIDE));
    assert_eq!(most_x(&[], &[&GUIDE, &GUIDE]), 2);
}

#[test]
fn the_chosen_cards_are_exiled_and_the_rest_is_paid_with_mana() {
    let (mut g, hand, spell) = with(&[(2, &ISLAND)], &[&DRAKE, &DRAKE], &TIDE);
    g.pick(cast(spell));
    g.pick(Opt::Number(3));
    // {3}{U} from two Islands needs one card. The two are alike, so the first is chosen without
    // asking, and then the end is offered beside the second.
    assert_eq!(in_zone(&g, &hand, Zone::Hand), 2);
    g.pick(Opt::Done);
    assert_eq!(in_zone(&g, &hand, Zone::Exile), 1);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 23);
}

#[test]
fn more_cards_than_the_generic_mana_may_be_exiled() {
    let (mut g, hand, spell) = with(&[(1, &ISLAND)], &[&DRAKE, &DRAKE], &TIDE);
    g.pick(cast(spell));
    g.pick(Opt::Number(1));
    // One card is needed, and is chosen without asking. The second takes nothing more off.
    let d = g.current();
    let second = (hand.iter().copied()).find(|&slot| index_of(&d, Opt::Object(slot)).is_some());
    g.pick(Opt::Object(second.expect("the second card")));
    assert_eq!(in_zone(&g, &hand, Zone::Exile), 2);
    let tapped = (g.s.battlefield().iter()).filter(|&&slot| g.s.object(slot).is_tapped());
    assert_eq!(tapped.count(), 1);
}

#[test]
fn a_target_that_needs_a_large_x_can_be_paid_for_with_cards() {
    // The only creature has mana value 3: {3}{U} needs one Island and two cards.
    assert!(!offered(&[(1, &ISLAND), (1, &DRAKE)], &[&DRAKE], &BANISH));
    assert!(offered(
        &[(1, &ISLAND), (1, &DRAKE)],
        &[&DRAKE, &DRAKE],
        &BANISH
    ));
}

#[test]
fn a_creature_tapped_for_mana_is_not_also_tapped_for_the_cost() {
    // {3}{U}: the Adept makes the {U}, so three others must be tapped.
    assert!(!offered(&[(1, &ADEPT), (2, &DRAKE)], &[], &RALLY));
    assert!(offered(&[(1, &ADEPT), (3, &DRAKE)], &[], &RALLY));
}

#[test]
fn a_creature_that_just_arrived_can_be_tapped_for_the_cost() {
    let (mut g, _, spell) = with(&[(1, &ISLAND), (3, &DRAKE)], &[], &RALLY);
    let drakes: Vec<Slot> = (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.definition_name(&g.t, slot) == "Test Drake")
        .collect();
    for &slot in &drakes {
        g.s.board().set_sick(slot, true);
    }
    g.pick(cast(spell));
    while g.current().prompt.purpose == Purpose::TapCost {
        let d = g.current();
        let offered = |slot: &Slot| index_of(&d, Opt::Object(*slot)).is_some();
        let slot = drakes.iter().copied().find(offered).expect("a creature");
        g.pick(Opt::Object(slot));
    }
    assert!(drakes.iter().all(|&slot| g.s.object(slot).is_tapped()));
    // Nothing remembers the spell once the cost is paid.
    assert!(g.s.reductions_chosen(g.s.object_ref(spell)).is_empty());
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

#[test]
fn a_creature_tapped_for_convoke_is_not_also_tapped_for_the_cost() {
    // {4} from creatures alone: each one is tapped once.
    assert!(!offered(&[(3, &DRAKE)], &[], &CHORUS));
    assert!(offered(&[(4, &DRAKE)], &[], &CHORUS));
    assert!(offered(&[(3, &DRAKE), (1, &ISLAND)], &[], &CHORUS));
}

#[test]
fn a_creature_is_kept_from_the_cost_where_only_convoke_pays_a_color() {
    // The Golem takes {1} off, and the blue Drake must convoke the {U} instead.
    assert!(offered(&[(1, &DRAKE), (1, &GOLEM)], &[], &HYMN));
    assert!(!offered(&[(2, &GOLEM)], &[], &HYMN));
    let (mut g, _, spell) = with(&[(1, &DRAKE), (1, &GOLEM)], &[], &HYMN);
    let named = |g: &Game, name: &str| {
        let mine = g.s.battlefield().iter().copied();
        let mut found = mine.filter(|&slot| g.s.definition_name(&g.t, slot) == name);
        found.next().expect("a creature")
    };
    let (drake, golem) = (named(&g, "Test Drake"), named(&g, "Test Golem"));
    g.pick(cast(spell));
    assert!(index_of(&g.current(), Opt::Object(golem)).is_some());
    assert!(index_of(&g.current(), Opt::Object(drake)).is_none());
}
