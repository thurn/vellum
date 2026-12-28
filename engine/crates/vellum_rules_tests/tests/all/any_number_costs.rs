//! Spells that cost less for each card exiled from hand or creature tapped as they are cast
//! ("you may exile any number of blue cards from your hand"), with the X and the targets chosen
//! before them and with mana that would use the same object up (see CR 601.2b and CR 601.2h). And
//! spells whose own cost taps any number of creatures, which their effect counts.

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

/// {U} sorcery. As an additional cost to cast this spell, tap any number of untapped creatures you
/// control. You gain life equal to three times the number of creatures tapped this way.
static BLAZE: CardDef = card(
    "Test Blaze",
    &[Face::EMPTY
        .cost(mana("{U}"))
        .types(Types::SORCERY)
        .additional_cost(&[CostPart::tap_any_number(creature())])
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(3, &Amount::Count(&Objects::Paid(CostAction::Tap))),
        })])],
);

/// {U} sorcery. As an additional cost to cast this spell, sacrifice a creature and tap any number of
/// untapped creatures you control. You gain 1 life.
static PYRE: CardDef = card(
    "Test Pyre",
    &[Face::EMPTY
        .cost(mana("{U}"))
        .types(Types::SORCERY)
        .additional_cost(&[
            CostPart::sacrifice(creature()),
            CostPart::tap_any_number(creature()),
        ])
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

/// {6}{U} creature that costs {2} less for each creature card exiled from its caster's graveyard, and
/// deals with the cards exiled with it as it dies.
static TOMB: CardDef = card(
    "Test Tomb",
    &[Face::EMPTY
        .cost(mana("{6}{U}"))
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(
            &[Ability::triggered(&Trigger::DIES).effect(&return_to_hand(exiled_with_this()))],
        )
        .casting(&[CastingOption::ReducingExileFromGraveyard {
            filter: creature(),
            less: 2,
        }])],
);

/// Once during each of your turns, you may cast a creature spell from your graveyard by exiling three
/// other cards from your graveyard in addition to paying its other costs.
static WARDEN: CardDef = card(
    "Test Warden",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::cast_from_graveyard_each_turn_paying(&EachTurnCast {
            spells: creature(),
            parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
            exiled_instead: false,
        }),
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND, &DRAKE, &ADEPT, &GUIDE, &TIDE, &BANISH, &RALLY, &CHORUS, &GOLEM, &HYMN, &BLAZE, &PYRE,
    &TOMB, &WARDEN,
]);

const DECK: &Decklist = &[
    (8, "Test Island"),
    (10, "Test Drake"),
    (4, "Test Adept"),
    (4, "Test Guide"),
    (2, "Test Tide"),
    (2, "Test Banish"),
    (2, "Test Rally"),
    (2, "Test Chorus"),
    (2, "Test Golem"),
    (2, "Test Hymn"),
    (2, "Test Blaze"),
    (2, "Test Pyre"),
    (2, "Test Tomb"),
    (1, "Test Warden"),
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

/// The life gained by `BLAZE` cast with an Island and three creatures that arrived this turn, `n`
/// of which are tapped for it.
fn blaze(n: usize) -> i64 {
    let (mut g, _, spell) = with(&[(1, &ISLAND), (1, &DRAKE), (2, &GOLEM)], &[], &BLAZE);
    let creatures: Vec<Slot> = (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.definition_name(&g.t, slot) != "Test Island")
        .collect();
    for &slot in &creatures {
        g.s.board().set_sick(slot, true);
    }
    let before = i64::from(g.s.player(g.me).life());
    g.pick(cast(spell));
    for _ in 0..n {
        let d = g.current();
        assert_eq!(d.prompt.purpose, Purpose::TapCost);
        let offered = |slot: &Slot| index_of(&d, Opt::Object(*slot)).is_some();
        let slot = creatures.iter().copied().find(offered).expect("a creature");
        g.pick(Opt::Object(slot));
        // They are tapped together, once the last is chosen.
        let paid = n == 3 && !asks(&mut g);
        let tapped = creatures.iter().filter(|&&c| g.s.object(c).is_tapped());
        assert_eq!(tapped.count(), if paid { 3 } else { 0 });
    }
    if asks(&mut g) {
        g.pick(Opt::Done);
    }
    let tapped = creatures.iter().filter(|&&c| g.s.object(c).is_tapped());
    assert_eq!(tapped.count(), n);
    // The number was settled as the cost was paid.
    for &slot in &creatures {
        g.s.board().set_tapped(slot, false);
    }
    g.pass_both();
    i64::from(g.s.player(g.me).life()) - before
}

fn asks(g: &mut Game) -> bool {
    g.current().prompt.purpose == Purpose::TapCost
}

#[test]
fn a_spell_counts_the_creatures_its_own_cost_tapped() {
    assert_eq!([0, 1, 2, 3].map(blaze), [0, 3, 6, 9]);
}

#[test]
fn with_no_creature_the_cost_of_any_number_asks_nothing() {
    let (mut g, _, spell) = with(&[(1, &ISLAND)], &[], &BLAZE);
    let before = g.s.player(g.me).life();
    g.pick(cast(spell));
    assert!(!asks(&mut g));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), before);
}

#[test]
fn any_number_may_be_tapped_beside_a_sacrifice() {
    let (mut g, _, spell) = with(&[(1, &ISLAND), (1, &DRAKE), (1, &GOLEM)], &[], &PYRE);
    let named = |g: &Game, name: &str| {
        (g.s.battlefield().iter().copied())
            .find(|&slot| g.s.definition_name(&g.t, slot) == name)
            .expect("a permanent")
    };
    let (drake, golem) = (named(&g, "Test Drake"), named(&g, "Test Golem"));
    g.pick(cast(spell));
    g.pick_object(drake);
    g.pick(Opt::Object(golem));
    assert_eq!(in_zone(&g, &[drake], Zone::Graveyard), 1);
    assert!(g.s.object(golem).is_tapped());
}

/// A game with a Warden, `islands` Islands, and a Tomb, `drakes` Drakes and `lands` Islands in the
/// graveyard. It returns the slots of the Drakes, of the lands and of the Tomb.
fn buried(islands: usize, drakes: usize, lands: usize) -> (Game, Vec<Slot>, Vec<Slot>, Slot) {
    let (mut g, _, tomb) = with(&[(islands, &ISLAND), (1, &WARDEN)], &[], &TOMB);
    g.s.board()
        .place(tomb, Zone::Graveyard)
        .expect("room in the graveyard");
    let drakes = (0..drakes)
        .map(|_| g.give(g.me, DRAKE.name, Zone::Graveyard))
        .collect();
    let lands = (0..lands)
        .map(|_| g.give(g.me, ISLAND.name, Zone::Graveyard))
        .collect();
    (g, drakes, lands, tomb)
}

fn from_the_graveyard(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_added_way(0),
    }
}

#[test]
fn cards_another_cost_needs_take_nothing_off() {
    let offered = |islands, drakes, lands| {
        let (mut g, _, _, tomb) = buried(islands, drakes, lands);
        index_of(&g.current(), from_the_graveyard(tomb)).is_some()
    };
    assert!(
        !offered(7, 2, 0),
        "two other cards are too few for the Warden"
    );
    assert!(offered(7, 3, 0));
    assert!(!offered(6, 3, 0), "all three Drakes pay the Warden's cost");
    assert!(
        offered(5, 1, 3),
        "the lands pay it, and the Drake takes {{2}} off"
    );
    assert!(!offered(4, 2, 2), "one of the Drakes pays it");
}

#[test]
fn only_what_the_spell_itself_exiled_is_exiled_with_it() {
    let (mut g, drakes, lands, tomb) = buried(5, 1, 3);
    g.pick(from_the_graveyard(tomb));
    for &land in &lands {
        if index_of(&g.current(), Opt::Object(land)).is_some() {
            g.pick(Opt::Object(land));
        }
    }
    assert_eq!(in_zone(&g, &drakes, Zone::Exile), 1);
    assert_eq!(in_zone(&g, &lands, Zone::Exile), 3);
    g.pass_both();
    assert_eq!(g.s.object(tomb).zone(), Zone::Battlefield);
    let tomb = g.s.object_ref(tomb);
    let with_it = g.s.exiled_with(&g.t, tomb);
    assert!(with_it.contains(drakes[0]));
    assert!(lands.iter().all(|&land| !with_it.contains(land)));
}
