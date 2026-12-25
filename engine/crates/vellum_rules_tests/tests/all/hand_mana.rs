//! A mana ability of a card in a hand, "Exile this card from your hand: Add {R}.": the card
//! pays for a spell and is exiled, adds mana at priority, never pays for its own cast, is kept
//! when the battlefield pays, and counts as mana for what the player could cast later.

use super::LAND;
use super::cast::{BEAR, Game, ISLAND, cast, index_of};
use super::counter_mana::PRISM;
use crate::facade::card::{
    Ability, CardDef, Cost, CostAction, CostPart, Face, ManaColor, ManaSet, Types,
};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, DecisionKind, GameTable, Opt, Payment, Profile};
use vellum_kernel::format::Format;

/// "Exile this card from your hand: Add {R}." on a {2}{R} creature.
pub(super) static GUIDE: CardDef = vellum_card::definition::card(
    "Test Spirit Guide",
    &[Face {
        cost: vellum_card::mana("{2}{R}"),
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::This(CostAction::Exile)]),
            ManaSet::one(ManaColor::Red),
        )
        .in_hand()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An instant of each cost the tests pay.
static RED: CardDef = vellum_card::definition::card(
    "Test Red",
    &[Face {
        cost: vellum_card::mana("{R}"),
        types: Types::INSTANT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static ONE: CardDef = vellum_card::definition::card(
    "Test One",
    &[Face {
        cost: vellum_card::mana("{1}"),
        types: Types::INSTANT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static WHITE: CardDef = vellum_card::definition::card(
    "Test White",
    &[Face {
        cost: vellum_card::mana("{W}"),
        types: Types::INSTANT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static BLUE_RED: CardDef = vellum_card::definition::card(
    "Test Blue Red",
    &[Face {
        cost: vellum_card::mana("{U}{R}"),
        types: Types::INSTANT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ISLAND, &GUIDE, &RED, &ONE, &WHITE, &BLUE_RED]);

fn game(payment: Payment) -> Game {
    let deck = &[
        (20, LAND.name),
        (10, ISLAND.name),
        (4, GUIDE.name),
        (2, RED.name),
        (2, ONE.name),
        (1, WHITE.name),
        (1, BLUE_RED.name),
    ];
    Game::with(
        &CARDS,
        deck,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

/// Answers any payment decision the cast left open with its first plan, as a rollout does.
fn settle(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

#[test]
fn sequence_reference_counts_mana_from_a_card_in_hand_once() {
    let mut g = game(Payment::Greedy);
    g.give(g.me, GUIDE.name, Zone::Hand);
    assert_eq!(
        crate::facade::reference::reference_sequences(&g.s, &g.t, g.me, vellum_card::mana("{R}")),
        Some(true)
    );
    assert_eq!(
        crate::facade::reference::reference_sequences(
            &g.s,
            &g.t,
            g.me,
            vellum_card::mana("{R}{R}")
        ),
        Some(false)
    );
}

static SIGNET: CardDef = vellum_card::definition::card(
    "Test Signet",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::of(vellum_card::mana("{1}"), &[CostPart::TAP]),
            &[
                vellum_card::Term::one(ManaColor::White),
                vellum_card::Term::one(ManaColor::Blue),
            ],
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

#[test]
fn hand_mana_can_pay_the_price_of_a_mana_ability() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &GUIDE, &SIGNET, &WHITE]);
    let mut g = Game::with(
        &CARDS,
        &[
            (37, LAND.name),
            (1, GUIDE.name),
            (1, SIGNET.name),
            (1, WHITE.name),
        ],
        Profile::EXACT,
    );
    let guide = g.give(g.me, GUIDE.name, Zone::Hand);
    let signet = g.give(g.me, SIGNET.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(
        &mut g.s,
        &g.t,
        &mut crate::facade::replacement::event::Sink::off(),
    )
    .unwrap();
    assert_eq!(
        crate::facade::reference::reference_sequences(
            &g.s,
            &g.t,
            g.me,
            vellum_card::mana("{W}{U}")
        ),
        Some(true)
    );

    // The guide pays the signet's activation cost. The spell spends only its white mana.
    let spell = g.give(g.me, WHITE.name, Zone::Hand);
    g.pick(cast(spell));
    settle(&mut g);
    assert_eq!(zone(&g, spell), Zone::Stack);
    assert_eq!(zone(&g, guide), Zone::Exile);
    assert!(g.s.object(signet).is_tapped());
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Blue], 1);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::White], 0);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 0);
}

/// The land can pay the Signet's price, but the Signet cannot also tap for
/// waterbend. The card in hand supplies the missing third mana.
#[test]
fn waterbend_cannot_count_a_priced_artifact_twice() {
    use vellum_card::effect::build::{gain_life, you};
    use vellum_card::{ManaCost, ObjectAbility};

    static BENDER: CardDef = vellum_card::definition::card(
        "Test Waterbend",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::activated(Cost::of(
                ManaCost::generic(3),
                &[CostPart::waterbend(3)],
            ))
            .effect(&gain_life(you(), 1))])],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &GUIDE, &SIGNET, &BENDER]);
    let deck = &[
        (35, LAND.name),
        (1, GUIDE.name),
        (3, SIGNET.name),
        (1, BENDER.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let activate = Opt::Activate {
        slot: g.give(g.me, BENDER.name, Zone::Battlefield),
        ability: ObjectAbility::own(0),
    };
    let signet = g.give(g.me, SIGNET.name, Zone::Battlefield);
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(index_of(&g.current(), activate).is_none());
    let guide = g.give(g.me, GUIDE.name, Zone::Hand);
    g.pick(activate);
    g.pick(Opt::Done);
    settle(&mut g);
    assert!(g.s.object(land).is_tapped());
    assert!(g.s.object(signet).is_tapped());
    assert_eq!(zone(&g, guide), Zone::Exile);
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);

    // With no mana to pay their prices, three artifacts can still tap directly.
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let source = g.give(g.me, BENDER.name, Zone::Battlefield);
    let artifacts = [(); 3].map(|()| g.give(g.me, SIGNET.name, Zone::Battlefield));
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    settle(&mut g);
    assert!(artifacts.iter().all(|&slot| g.s.object(slot).is_tapped()));
}

/// The Prism can pay both parts of {1}{W} with two counters. With one counter it
/// must make {W}, and the card in hand pays {1}. A manual payment can choose to
/// save a counter even when the Prism could pay the whole cost.
#[test]
fn a_payment_with_charge_counters_exiles_only_the_chosen_hand_card() {
    for (payment, human, counters, use_guide) in [
        (Payment::KeepMostPayable, false, 2, false),
        (Payment::KeepMostPayable, true, 2, false),
        (Payment::KeepMostPayable, false, 1, true),
        (Payment::KeepMostPayable, true, 1, true),
        (Payment::Greedy, false, 1, true),
        (Payment::Manual, true, 2, true),
    ] {
        static CARDS: CardTable = CardTable::new(&[&LAND, &GUIDE, &PRISM, &BEAR]);
        let deck = &[
            (37, LAND.name),
            (1, GUIDE.name),
            (1, PRISM.name),
            (1, BEAR.name),
        ];
        let mut g = Game::with(&CARDS, deck, Profile::EXACT);
        g.s.set_profile(Profile {
            payment,
            taps_mana: crate::facade::PlayerSet::of(human.then_some(g.me)),
            ..Profile::EXACT
        });
        let guide = g.give(g.me, GUIDE.name, Zone::Hand);
        let before = g.s.object(guide).incarnation();
        let prism = g.give(g.me, PRISM.name, Zone::Battlefield);
        g.s.board()
            .set_counters(prism, CounterKind::Charge, counters)
            .unwrap();
        let spell = g.give(g.me, BEAR.name, Zone::Hand);
        g.pick(cast(spell));
        if payment == Payment::Manual {
            g.pick(Opt::Mana {
                slot: guide,
                color: ManaColor::Red,
            });
        }
        settle(&mut g);
        assert_eq!(zone(&g, spell), Zone::Stack);
        assert_eq!(
            zone(&g, guide),
            if use_guide { Zone::Exile } else { Zone::Hand }
        );
        assert_eq!(
            g.s.object(guide).incarnation(),
            before + u16::from(use_guide)
        );
        assert_eq!(
            g.s.counters_of(prism, CounterKind::Charge),
            counters + u8::from(use_guide) - 2
        );
        assert!(!g.s.object(prism).is_tapped());
        assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
    }
}

#[test]
fn a_card_in_hand_pays_for_a_spell_and_is_exiled() {
    for payment in [Payment::Greedy, Payment::KeepMostPayable] {
        let mut g = game(payment);
        let guide = g.give(g.me, GUIDE.name, Zone::Hand);
        let red = g.give(g.me, RED.name, Zone::Hand);
        assert!(g.offers_cast(red), "{payment:?}");
        g.pick(cast(red));
        settle(&mut g);
        assert_eq!(zone(&g, red), Zone::Stack, "{payment:?}");
        assert_eq!(zone(&g, guide), Zone::Exile, "{payment:?}");
        assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 0, "{payment:?}");
    }
}

#[test]
fn a_manual_payment_offers_the_card_in_hand() {
    let mut g = game(Payment::Manual);
    let guide = g.give(g.me, GUIDE.name, Zone::Hand);
    let red = g.give(g.me, RED.name, Zone::Hand);
    g.pick(cast(red));
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        g.pick(Opt::Mana {
            slot: guide,
            color: ManaColor::Red,
        });
    }
    settle(&mut g);
    assert_eq!(zone(&g, red), Zone::Stack);
    assert_eq!(zone(&g, guide), Zone::Exile);
}

#[test]
fn a_card_in_hand_adds_mana_with_the_stack_empty() {
    let mut g = game(Payment::Manual);
    let guide = g.give(g.me, GUIDE.name, Zone::Hand);
    // Something else to do, so that the player has a priority decision.
    g.give(g.me, LAND.name, Zone::Hand);
    assert!(g.s.stack().is_empty());
    g.pick(Opt::Mana {
        slot: guide,
        color: ManaColor::Red,
    });
    assert_eq!(zone(&g, guide), Zone::Exile);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 1);
}

#[test]
fn a_card_in_hand_is_never_a_source_for_its_own_cast() {
    let mut g = game(Payment::Greedy);
    let guide = g.give(g.me, GUIDE.name, Zone::Hand);
    for _ in 0..2 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    // Two Plains and its own {R} would pay {2}{R}, but the card is on the stack by then.
    assert!(!g.offers_cast(guide));
    // A second copy pays the {R}. The two are interchangeable, so one of them is offered.
    let other = g.give(g.me, GUIDE.name, Zone::Hand);
    let (cast_one, kept) = if g.offers_cast(guide) {
        (guide, other)
    } else {
        (other, guide)
    };
    assert!(g.offers_cast(cast_one));
    g.pick(cast(cast_one));
    settle(&mut g);
    assert_eq!(zone(&g, cast_one), Zone::Stack);
    assert_eq!(zone(&g, kept), Zone::Exile);
}

#[test]
fn a_payment_the_battlefield_can_make_leaves_the_card_in_hand() {
    for payment in [Payment::Greedy, Payment::KeepMostPayable] {
        let mut g = game(payment);
        let guide = g.give(g.me, GUIDE.name, Zone::Hand);
        let land = g.give(g.me, LAND.name, Zone::Battlefield);
        let one = g.give(g.me, ONE.name, Zone::Hand);
        g.pick(cast(one));
        settle(&mut g);
        assert_eq!(zone(&g, one), Zone::Stack, "{payment:?}");
        assert_eq!(zone(&g, guide), Zone::Hand, "{payment:?}");
        assert!(g.s.object(land).is_tapped(), "{payment:?}");
    }
}

/// With a Plains and an Island to pay {1}, the human's payment taps the Plains when the card in
/// hand counts as {R} for later, which keeps {U}{R} castable. Without that {R}, it would tap the
/// Island to keep {W} castable.
#[test]
fn the_lookahead_counts_the_card_in_hand_as_mana_for_later() {
    for with_guide in [true, false] {
        let (plains, island) = pay_one_with_plains_and_island(with_guide);
        assert_eq!(plains, with_guide, "with the card in hand: {with_guide}");
        assert_eq!(island, !with_guide, "with the card in hand: {with_guide}");
    }
}

/// Pays {1} with a Plains and an Island on the battlefield, {W} and {U}{R} in hand and, if
/// `with_guide`, the card that makes {R} in hand. Returns whether the Plains and the Island
/// are tapped.
fn pay_one_with_plains_and_island(with_guide: bool) -> (bool, bool) {
    let mut g = game(Payment::KeepMostPayable);
    let guide = with_guide.then(|| g.give(g.me, GUIDE.name, Zone::Hand));
    let plains = g.give(g.me, LAND.name, Zone::Battlefield);
    let island = g.give(g.me, ISLAND.name, Zone::Battlefield);
    g.give(g.me, WHITE.name, Zone::Hand);
    g.give(g.me, BLUE_RED.name, Zone::Hand);
    let one = g.give(g.me, ONE.name, Zone::Hand);
    g.s.set_profile(Profile {
        payment: Payment::KeepMostPayable,
        taps_mana: crate::facade::PlayerSet::only(g.me),
        ..Profile::EXACT
    });
    g.pick(cast(one));
    settle(&mut g);
    assert_eq!(zone(&g, one), Zone::Stack);
    if let Some(guide) = guide {
        assert_eq!(zone(&g, guide), Zone::Hand);
    }
    (
        g.s.object(plains).is_tapped(),
        g.s.object(island).is_tapped(),
    )
}

/// Only a game with such a card looks in hands for mana.
#[test]
fn only_a_game_with_the_card_has_hand_mana() {
    static WITHOUT: CardTable = CardTable::new(&[&LAND, &RED]);
    let lands = &[(40, LAND.name)];
    let t = GameTable::new(Format::CONSTRUCTED, &WITHOUT, [lands, lands]).unwrap();
    assert!(!t.can(Capability::HandMana));
    assert!(game(Payment::Greedy).t.can(Capability::HandMana));
}

/// "{1}, Discard a card: You gain 1 life." and an instant for {1} with that additional cost.
static SIFTER: CardDef = vellum_card::definition::card(
    "Test Sifter",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            vellum_card::mana("{1}"),
            &[CostPart::discard(vellum_card::Filter::Any)],
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static TOLL: CardDef = vellum_card::definition::card(
    "Test Toll",
    &[Face {
        cost: vellum_card::mana("{1}"),
        types: Types::INSTANT,
        additional_cost: &[CostPart::discard(vellum_card::Filter::Any)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// The card in hand that is the only source of the mana cannot also be the card discarded
/// ([CR 118.3]), so neither the ability nor the spell is offered with no other card to
/// discard, and with one, that card is the one that goes.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[test]
fn a_card_that_must_make_the_mana_is_not_discarded_for_the_same_cost() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &GUIDE, &SIFTER, &TOLL, &RED]);
    let deck = &[
        (20, LAND.name),
        (1, GUIDE.name),
        (1, SIFTER.name),
        (1, TOLL.name),
        (1, RED.name),
    ];
    for spell in [false, true] {
        let mut g = Game::with(&CARDS, deck, Profile::EXACT);
        let guide = g.give(g.me, GUIDE.name, Zone::Hand);
        let source = if spell {
            g.give(g.me, TOLL.name, Zone::Hand)
        } else {
            g.give(g.me, SIFTER.name, Zone::Battlefield)
        };
        let option = if spell {
            cast(source)
        } else {
            Opt::Activate {
                slot: source,
                ability: vellum_card::ObjectAbility::own(0),
            }
        };
        assert!(index_of(&g.current(), option).is_none(), "spell: {spell}");

        let fodder = g.give(g.me, RED.name, Zone::Hand);
        g.pick(option);
        while g.current().kind != DecisionKind::Priority {
            let d = g.current();
            assert!(!d.is_empty(), "spell: {spell}");
            assert!(super::cast::object_index(&d, guide).is_none(), "{d:?}");
            g.choose(crate::facade::Choice(0));
        }
        assert_eq!(zone(&g, guide), Zone::Exile, "spell: {spell}");
        assert_eq!(zone(&g, fodder), Zone::Graveyard, "spell: {spell}");
    }
}

/// "Sacrifice this artifact: Add {R}.", which gives the game mana abilities that sacrifice
/// their source.
static PETAL: CardDef = vellum_card::definition::card(
    "Test Petal",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::This(CostAction::Sacrifice)]),
            ManaSet::one(ManaColor::Red),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A land with a conditional mana ability and, in hand, "Discard this card: You gain 1 life."
static CHANNEL: CardDef = vellum_card::definition::card(
    "Test Channel",
    &[Face::EMPTY.types(Types::LAND).abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP]),
            ManaSet::one(ManaColor::Red),
        )
        .only_if(&vellum_card::Condition::HasAnotherActivatedAbility),
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::Discard)]))
            .in_hand()
            .effect(&vellum_card::effect::build::gain_life(
                vellum_card::effect::build::you(),
                1,
            )),
    ])],
);

/// Cards in hand are not permanents, so no check of a sacrificed mana source applies to them,
/// though their other mana abilities are of a kind that such a check reads.
#[test]
fn a_hand_activates_beside_a_sacrificed_mana_source() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &GUIDE, &PETAL, &CHANNEL]);
    let deck = &[
        (37, LAND.name),
        (1, GUIDE.name),
        (1, PETAL.name),
        (1, CHANNEL.name),
    ];
    let mut g = Game::with(
        &CARDS,
        deck,
        Profile {
            payment: Payment::Manual,
            ..Profile::EXACT
        },
    );
    assert!(g.t.can(Capability::SacrificeAlternative));
    g.give(g.me, PETAL.name, Zone::Battlefield);
    let guide = g.give(g.me, GUIDE.name, Zone::Hand);
    let channel = g.give(g.me, CHANNEL.name, Zone::Hand);
    g.pick(Opt::Mana {
        slot: guide,
        color: ManaColor::Red,
    });
    assert_eq!(zone(&g, guide), Zone::Exile);
    g.pick(Opt::Activate {
        slot: channel,
        ability: vellum_card::ObjectAbility::own(1),
    });
    assert_eq!(zone(&g, channel), Zone::Graveyard);
    assert_eq!(g.s.stack().len(), 1);
}
