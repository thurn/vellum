//! A mana ability that reveals any number of cards for mana that only costs with {X} take:
//! "{T}: Reveal any number of cards with {X} in their mana cost in your hand. Add {C}{C} for each
//! card revealed this way. Spend this mana only on costs that contain {X}." A payment reveals
//! only as many cards as it needs, never the card it casts ([CR 601.2a]): "To propose the casting
//! of a spell, a player first moves that card ... from where it is to the stack."
//!
//! [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a

use vellum_kernel::SlotId as _;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::Castings;
use crate::facade::decision::DecisionKind;
use crate::facade::ids::{LargeSlot, Slot};
use crate::facade::state::ZoneKey;
use crate::facade::{
    CardTable, Choice, Decklist, Large, Opt, Payment, PlayerSet, Profile, Replay, Scratch, State,
    Step, apply, next,
};
use vellum_card::definition::Shape;
use vellum_card::effect::build::{may_pay, sequence};
use vellum_card::{
    Ability, AlsoPays, Amount, CardDef, CastingOption, Cost, CostAction, CostPart, Effect, Face,
    FaceIx, Filter, ManaColor, ManaRestriction, ManaSet, ObjectAbility, Objects, Players, Purpose,
    RuleChange, SpellCost, Term, Types, Zone, ZoneSet, mana as cost,
};

static COSTS_WITH_X: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::CostsWithX,
    rider: None,
};

static SEER: CardDef = vellum_card::definition::card(
    "Test Seer",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::reveal_any_number(Filter::ManaCostHasX),
            ]),
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Times(2, &Amount::Count(&Objects::Paid(CostAction::Reveal))),
            )],
        )
        .spent_only(&COSTS_WITH_X)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Spells cost {1} more to cast."
static TAX: CardDef = vellum_card::definition::card(
    "Test Tax",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::Any,
            SpellCost::More(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static FREE_CASTS: RuleChange =
    RuleChange::cast_without_paying(Players::You, Filter::Any, Some(Zone::Hand));

/// "You may cast spells from your hand without paying their mana costs."
static FREE: CardDef = vellum_card::definition::card(
    "Test Free",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&FREE_CASTS)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const fn artifact(mana: &'static str) -> Face {
    Face {
        types: Types::ARTIFACT,
        cost: cost(mana),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static WITH_X: CardDef = vellum_card::definition::card("Test With X", &[artifact("{X}{1}")]);
static WITHOUT_X: CardDef = vellum_card::definition::card("Test Without X", &[artifact("{1}")]);

/// "Kicker {X}": an additional cost with {X} for a spell whose mana cost has none.
static KICKED: CardDef = vellum_card::definition::card(
    "Test Kicked",
    &[Face {
        casting: &[CastingOption::Kicker {
            cost: cost("{X}"),
            min_x: 0,
            parts: &[],
        }],
        ..artifact("{1}")
    }],
);

/// "{0}: You may pay {X}. You gain that much life."
static OFFER: CardDef = vellum_card::definition::card(
    "Test Offer",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&sequence(&[
            may_pay(Players::You, cost("{X}")),
            Effect::GainLife {
                player: Players::You,
                amount: Amount::ThatMany,
            },
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{X}{1}, Discard a card: You gain X life."
static DISCARDER: CardDef = vellum_card::definition::card(
    "Test Discarder",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            cost("{X}{1}"),
            &[CostPart::discard(Filter::Any)],
        ))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::X,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{0}: Manifest the top card of your library."
static MANIFESTER: CardDef = vellum_card::definition::card(
    "Test Manifester",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&Effect::manifest_top(&Players::You, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CREATURE_WITH_X: CardDef = vellum_card::definition::card(
    "Test Creature With X",
    &[Face {
        types: Types::CREATURE,
        cost: cost("{X}{2}"),
        has_mana_cost: true,
        power: Some(3),
        toughness: Some(3),
        ..Face::EMPTY
    }],
);

/// A split card with {X} in its second half alone.
static SPLIT: CardDef = vellum_card::definition::card_with_shape(
    "Test Split",
    HALVES,
    &[
        half("Test Split", "{9}").for_shape(HALVES, FaceIx::FRONT),
        half("Test Half", "{X}{9}").for_shape(HALVES, FaceIx::BACK),
    ],
);
const HALVES: Shape = Shape::Split { fuse: false };

const fn half(name: &'static str, mana: &'static str) -> Face {
    Face {
        name,
        types: Types::SORCERY,
        cost: cost(mana),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "{1}, {T}, Exert this: Add {R}{R}."
static EXERTER: CardDef = vellum_card::definition::card(
    "Test Exerter",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of(cost("{1}"), &[CostPart::TAP, CostPart::EXERT]),
            ManaSet::of(ManaColor::Red, 2),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{1}, {T}: Add {R}{R}."
static SIGNET: CardDef = vellum_card::definition::card(
    "Test Signet",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of(cost("{1}"), &[CostPart::TAP]),
            ManaSet::of(ManaColor::Red, 2),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TWO: CardDef = vellum_card::definition::card("Test Two", &[artifact("{2}")]);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &SEER,
    &OFFER,
    &DISCARDER,
    &MANIFESTER,
    &CREATURE_WITH_X,
    &SPLIT,
    &EXERTER,
    &SIGNET,
    &TWO,
    &TAX,
    &FREE,
    &WITH_X,
    &WITHOUT_X,
    &KICKED,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Seer"),
    (1, "Test Tax"),
    (1, "Test Free"),
    (5, "Test With X"),
    (2, "Test Without X"),
    (2, "Test Kicked"),
    (1, "Test Offer"),
    (1, "Test Discarder"),
    (1, "Test Manifester"),
    (1, "Test Creature With X"),
    (1, "Test Split"),
    (1, "Test Exerter"),
    (1, "Test Signet"),
    (1, "Test Two"),
];

/// A game in which the player to act controls the Seer.
fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let seer = g.give(g.me, SEER.name, Zone::Battlefield);
    (g, seer)
}

/// Whether casting a card named `name` is offered: cards that are alike are one option.
fn offers(g: &mut Game, name: &str) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| {
        matches!(
            d.candidates.option(Choice(i as u16)),
            Some(Opt::Cast { slot, .. }) if g.s.definition_name(&g.t, slot) == name
        )
    })
}

/// The cards in the hand of the player to act that their opponent knows.
fn shown(g: &Game) -> usize {
    (g.s.hand_by_definition(g.me).iter())
        .filter(|&&card| g.s.knows(g.them, card))
        .count()
}

#[test]
fn a_cost_without_x_does_not_take_the_mana() {
    let (mut g, _) = game();
    g.give(g.me, WITHOUT_X.name, Zone::Hand);
    g.give(g.me, WITH_X.name, Zone::Hand);
    assert!(!offers(&mut g, WITHOUT_X.name));
    // Its own card has left the hand by the time the mana is made.
    assert!(!offers(&mut g, WITH_X.name));
    g.give(g.me, WITH_X.name, Zone::Hand);
    assert!(offers(&mut g, WITH_X.name));
    assert!(!offers(&mut g, WITHOUT_X.name));
}

#[test]
fn a_payment_reveals_the_fewest_cards_that_pay() {
    for (x, reveals) in [(0, 1), (1, 1), (2, 2), (3, 2)] {
        let (mut g, seer) = game();
        for _ in 0..4 {
            g.give(g.me, WITH_X.name, Zone::Hand);
        }
        assert_eq!(shown(&g), 0);
        // The four are one option, of the least slot.
        let with = crate::fixture_slots(g.s.zone(ZoneKey::Of(g.me, Zone::Hand)))
            .min()
            .unwrap();
        g.pick(cast(with));
        let d = g.current();
        assert_eq!((d.kind, d.len()), (DecisionKind::X, 6), "{d:?}");
        g.pick(Opt::Number(x));
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::Priority, "X is {x}: {d:?}");
        assert_eq!(g.s.object(with).zone(), Zone::Stack);
        assert!(g.s.object(seer).is_tapped());
        assert_eq!(shown(&g), reveals, "X is {x}");
    }
}

#[test]
fn a_spell_cast_free_has_no_x_in_what_it_pays() {
    let (mut g, _) = game();
    g.give(g.me, FREE.name, Zone::Battlefield);
    g.give(g.me, WITH_X.name, Zone::Hand);
    // Free, with no cost to pay.
    assert!(offers(&mut g, WITH_X.name));
    g.give(g.me, TAX.name, Zone::Battlefield);
    g.give(g.me, WITH_X.name, Zone::Hand);
    // Paid for, {X}{1} and the tax take the Seer's mana. Cast free, the tax alone is {1}, with no
    // {X}, which only a land's mana pays.
    let casts = |g: &mut Game| {
        let d = g.current();
        (0..d.len())
            .filter(|&i| {
                matches!(
                    d.candidates.option(Choice(i as u16)),
                    Some(Opt::Cast { .. })
                )
            })
            .count()
    };
    assert_eq!(casts(&mut g), 1);
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert_eq!(casts(&mut g), 2);
}

#[test]
fn an_additional_cost_with_x_lets_the_mana_pay_for_the_whole_spell() {
    let (mut g, _) = game();
    let kicked = g.give(g.me, KICKED.name, Zone::Hand);
    g.give(g.me, WITH_X.name, Zone::Hand);
    let d = g.current();
    let offered: Vec<_> = (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Cast { slot, how }) if slot == kicked => Some(how.costs()),
            _ => None,
        })
        .collect();
    assert_eq!(offered.len(), 1, "{d:?}");
    assert_ne!(offered[0], Castings::NONE);
}

#[test]
fn a_player_may_reveal_no_card_for_no_mana() {
    let (mut g, seer) = game();
    g.give(g.me, WITH_X.name, Zone::Hand);
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(g.me),
        ..Profile::EXACT
    });
    // With no spell to cast, priority would be passed for the player.
    let d = g.current();
    let activate = Opt::Activate {
        slot: seer,
        ability: ObjectAbility::own(0),
    };
    g.choose(index_of(&d, activate).unwrap_or_else(|| panic!("{d:?}")));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::RevealForMana, "{d:?}");
    g.pick(Opt::Done);
    assert!(g.s.object(seer).is_tapped());
    assert!(g.s.player(g.me).remembered_mana().is_empty());
    assert_eq!(shown(&g), 0);
}

#[test]
fn an_effect_that_offers_to_pay_x_takes_the_mana() {
    let (mut g, seer) = game();
    let offer = g.give(g.me, OFFER.name, Zone::Battlefield);
    g.give(g.me, WITH_X.name, Zone::Hand);
    g.pick(Opt::Activate {
        slot: offer,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    g.pick(Opt::Yes);
    let d = g.current();
    assert_eq!((d.kind, d.len()), (DecisionKind::X, 3), "{d:?}");
    g.pick(Opt::Number(2));
    assert_eq!(g.s.player(g.me).life(), 22);
    assert!(g.s.object(seer).is_tapped());
}

/// A pool of ten restricted mana is more than a `Small` game holds. Each {C} is the same mana, so
/// the spell has one payment.
#[test]
fn ten_floating_mana_pay_one_cost_in_a_wide_game() {
    let (mut g, seer) = game();
    for _ in 0..5 {
        g.give(g.me, WITH_X.name, Zone::Hand);
    }
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(g.me),
        ..Profile::EXACT
    });
    let me = g.me;
    let mut large = g.s.widen();
    let mut x = Scratch::<Large>::new();
    let mut choose = |large: &mut State<Large>, wanted: &dyn Fn(Opt<Large>) -> bool| {
        let Step::Decide(d) = next(large, &g.t, &mut x, &mut Replay) else {
            panic!("a decision");
        };
        let choice = (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| d.candidates.option(c).is_some_and(wanted))
            .unwrap_or_else(|| panic!("{d:?}"));
        apply(large, &g.t, &mut x, &mut Replay, choice);
    };
    let seer: LargeSlot = seer.to().unwrap();
    choose(
        &mut large,
        &|o| matches!(o, Opt::Activate { slot, .. } if slot == seer),
    );
    for _ in 0..5 {
        choose(&mut large, &|o| matches!(o, Opt::Object(_)));
    }
    assert_eq!(large.player(me).remembered_mana().len(), 10);
    choose(&mut large, &|o| matches!(o, Opt::Cast { .. }));
    choose(&mut large, &|o| matches!(o, Opt::Number(9)));
    assert!(large.player(me).remembered_mana().is_empty());
    assert_eq!(large.stack().len(), 1);
}

/// Mana abilities are activated before a cost is paid ([CR 601.2g]), so the only card revealed may
/// be the one discarded: "the player then has a chance to activate mana abilities".
///
/// [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
#[test]
fn a_card_is_revealed_before_the_same_cost_discards_it() {
    let (mut g, seer) = game();
    let discarder = g.give(g.me, DISCARDER.name, Zone::Battlefield);
    let with = g.give(g.me, WITH_X.name, Zone::Hand);
    g.pick(Opt::Activate {
        slot: discarder,
        ability: ObjectAbility::own(0),
    });
    g.pick(Opt::Number(1));
    assert!(g.s.object(seer).is_tapped());
    assert_eq!(g.s.object(with).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// A split card's mana cost is that of both halves in a hand (see CR 709.4b).
#[test]
fn a_split_card_with_x_in_its_second_half_is_revealed() {
    let (mut g, _) = game();
    g.give(g.me, WITH_X.name, Zone::Hand);
    assert!(!offers(&mut g, WITH_X.name));
    let split = g.give(g.me, SPLIT.name, Zone::Hand);
    assert!(offers(&mut g, WITH_X.name));
    let with = crate::fixture_slots(g.s.zone(ZoneKey::Of(g.me, Zone::Hand)))
        .find(|&slot| slot != split)
        .unwrap();
    g.pick(cast(with));
    g.pick(Opt::Number(1));
    assert!(g.s.knows(g.them, split));
}

/// Turning a manifested creature face up pays its mana cost with an X of 0, which has {X} in it.
#[test]
fn a_manifested_creature_with_x_turns_face_up_with_the_mana() {
    let (mut g, seer) = game();
    let manifester = g.give(g.me, MANIFESTER.name, Zone::Battlefield);
    g.give(g.me, WITH_X.name, Zone::Hand);
    let creature = g.on_top(g.me, CREATURE_WITH_X.name);
    g.pick(Opt::Activate {
        slot: manifester,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
    g.pick(Opt::TurnFaceUp(creature));
    assert!(g.s.object(seer).is_tapped());
    assert_eq!(g.s.derived(creature).power, 3);
}

/// Beside a land, a payment reveals the cards that leave the land untapped, as a payment taps the
/// fewest sources that pay, and no card more.
#[test]
fn a_payment_beside_a_land_saves_the_land_and_reveals_no_more() {
    let (mut g, _) = game();
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    for _ in 0..5 {
        g.give(g.me, WITH_X.name, Zone::Hand);
    }
    let with = crate::fixture_slots(g.s.zone(ZoneKey::Of(g.me, Zone::Hand)))
        .min()
        .unwrap();
    g.pick(cast(with));
    g.pick(Opt::Number(2));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    assert_eq!(shown(&g), 2);
    assert!(!g.s.object(land).is_tapped());
}

/// Tapped by hand toward a payment, the ability asks which cards to reveal: no fewer than the
/// payment needs, and as many more as the player likes.
#[test]
fn a_manual_payment_asks_which_cards_to_reveal() {
    let (mut g, seer) = game();
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    for _ in 0..4 {
        g.give(g.me, WITH_X.name, Zone::Hand);
    }
    let with = crate::fixture_slots(g.s.zone(ZoneKey::Of(g.me, Zone::Hand)))
        .min()
        .unwrap();
    g.pick(cast(with));
    g.pick(Opt::Number(1));
    let activate = Opt::Activate {
        slot: seer,
        ability: ObjectAbility::own(0),
    };
    let d = g.current();
    if d.prompt.purpose != Purpose::RevealForMana {
        g.choose(index_of(&d, activate).unwrap_or_else(|| panic!("{d:?}")));
    }
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::RevealForMana, "{d:?}");
    // The first of three cards alike is no choice, as the payment needs one.
    assert_eq!(d.prompt.most, 2, "{d:?}");
    let card = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Object(_))))
        .unwrap();
    g.choose(card);
    g.pick(Opt::Done);
    assert_eq!(shown(&g), 2);
    assert!(g.s.object(seer).is_tapped());
}

/// "An exerted permanent won't untap during your next untap step", so no payment exerts one that
/// another source pays without, in either order of the sources.
#[test]
fn no_payment_exerts_where_another_source_pays() {
    for payment in [Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = Game::with(
            &CARDS,
            DECK,
            Profile {
                payment,
                ..Profile::EXACT
            },
        );
        g.give(g.me, LAND.name, Zone::Battlefield);
        let exerter = g.give(g.me, EXERTER.name, Zone::Battlefield);
        let two = g.give(g.me, TWO.name, Zone::Hand);
        let with_signet = g.s;
        // Alone, the source that exerts pays.
        g.pick(cast(two));
        assert!(g.s.object(exerter).is_tapped());
        g.s = with_signet;
        let signet = g.give(g.me, SIGNET.name, Zone::Battlefield);
        g.pick(cast(two));
        assert_eq!(g.s.object(two).zone(), Zone::Stack, "{payment:?}");
        assert!(g.s.object(signet).is_tapped(), "{payment:?}");
        assert!(!g.s.object(exerter).is_tapped(), "{payment:?}");
    }
}

/// "{T}: Reveal any number of creature cards in your hand. Add {G} for each card revealed this
/// way."
static SPEAKER: CardDef = vellum_card::definition::card(
    "Test Speaker",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::reveal_any_number(Filter::Types(Types::CREATURE)),
            ]),
            &[Term::counted(
                ManaColor::Green,
                Amount::Times(1, &Amount::Count(&Objects::Paid(CostAction::Reveal))),
            )],
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static GREEN_CREATURE: CardDef = vellum_card::definition::card(
    "Test Green Creature",
    &[Face {
        types: Types::CREATURE,
        cost: cost("{G}"),
        has_mana_cost: true,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

/// A table with no restricted mana: the spell being cast is still not one of the cards revealed.
static UNRESTRICTED: CardTable = CardTable::new(&[&LAND, &SPEAKER, &GREEN_CREATURE]);

#[test]
fn unrestricted_reveal_mana_never_takes_the_card_being_cast() {
    let deck: &Decklist = &[
        (20, "Test Land"),
        (1, "Test Speaker"),
        (3, "Test Green Creature"),
    ];
    let mut g = Game::with(&UNRESTRICTED, deck, Profile::EXACT);
    g.give(g.me, SPEAKER.name, Zone::Battlefield);
    g.give(g.me, GREEN_CREATURE.name, Zone::Hand);
    assert!(!offers(&mut g, GREEN_CREATURE.name));
    g.give(g.me, GREEN_CREATURE.name, Zone::Hand);
    assert!(offers(&mut g, GREEN_CREATURE.name));
}
