//! Payments with a mana ability whose cost has its player choose what to give: a card to discard,
//! a card to exile from their hand, a creature to exile, or a creature, land or artifact to
//! sacrifice, where the mana
//! may depend on what was given or be any combination of two colors. On seeded boards with several
//! objects to give, whether a cost can be paid agrees with the brute force over every sequence of
//! mana abilities, and every sequence of the answers a payment offers ends with the spell cast.

use super::*;
use crate::facade::card::CostAction::Sacrifice;
use vellum_card::{AlsoPays, Amount, ManaRestriction, Objects, Term, ZoneSet};

const BLACK: u8 = 1 << ManaColor::Black.index();
const RED: u8 = 1 << ManaColor::Red.index();
const GREEN: u8 = 1 << ManaColor::Green.index();

const PERMANENT: Face = Face {
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..PERMANENT
};
const SORCERY: Face = Face {
    types: Types::SORCERY,
    ..PERMANENT
};

/// "Discard a card: Add {B}."
static DISCARDER: CardDef = vellum_card::card(
    "Given Familiar",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
            ManaSet::one(ManaColor::Black),
        )],
        ..PERMANENT
    }],
);
/// "Exile a card from your hand: Add {B}{B} or {G}{G}."
static BLOOM: CardDef = vellum_card::card(
    "Given Bloom",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::exile(1, Zone::Hand, Filter::Any)]),
            ManaSet {
                colors: BLACK | GREEN,
                amount: 2,
            },
        )],
        ..PERMANENT
    }],
);
/// "Discard a card, Sacrifice this creature: Add {B}{B}{B}."
static APPRENTICE: CardDef = vellum_card::card(
    "Given Apprentice",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::discard(Filter::Any), CostPart::SACRIFICE]),
            ManaSet::of(ManaColor::Black, 3),
        )],
        ..CREATURE
    }],
);
/// "{T}, Sacrifice an artifact: Add an amount of {B} equal to the sacrificed artifact's mana
/// value."
static PRIEST: CardDef = vellum_card::card(
    "Given Priest",
    &[Face {
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ]),
            &[Term::counted(
                ManaColor::Black,
                Amount::ManaValue(Objects::Paid(Sacrifice)),
            )],
        )],
        ..CREATURE
    }],
);
static FOR_SORCERIES: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::SORCERY),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};
/// "{T}, Sacrifice an artifact: Add an amount of {R} equal to the sacrificed artifact's mana value.
/// Spend this mana only to cast sorcery spells."
static SPENDER: CardDef = vellum_card::card(
    "Given Spender",
    &[Face {
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ]),
            &[Term::counted(
                ManaColor::Red,
                Amount::ManaValue(Objects::Paid(Sacrifice)),
            )],
        )
        .spent_only(&FOR_SORCERIES)],
        ..CREATURE
    }],
);
/// "{T}, Sacrifice a land: Add three mana in any combination of {R} and/or {G}."
static LUMBERJACK: CardDef = vellum_card::card(
    "Given Lumberjack",
    &[Face {
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::LAND)),
            ]),
            &[Term::each_of(RED | GREEN, 3)],
        )],
        ..CREATURE
    }],
);
/// "{T}, Sacrifice another creature: Add {B}{R}."
static COMPANY: CardDef = vellum_card::card(
    "Given Company",
    &[Face {
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
            ]),
            &[Term::one(ManaColor::Black), Term::one(ManaColor::Red)],
        )],
        ..CREATURE
    }],
);
const ONE_MORE: &[Term] = &[Term::counted_of_one_color(Amount::Plus(
    1,
    &Amount::ManaValue(Objects::Paid(CostAction::Exile)),
))];
const EXILE_A_CREATURE: Cost = Cost::of_parts(&[CostPart::exile(
    1,
    Zone::Battlefield,
    creature_you_control(),
)]);
/// "Exile a creature you control: Add X mana of any one color, where X is 1 plus the exiled
/// creature's mana value."
static CHAIN: CardDef = vellum_card::card(
    "Given Chain",
    &[Face {
        abilities: &[Ability::mana_of(EXILE_A_CREATURE, ONE_MORE)],
        ..PERMANENT
    }],
);
/// The same, with "Spend this mana only to cast sorcery spells." The seeded boards leave it out:
/// two activations make more restricted mana than the `Small` layout's pool holds.
static SORCERY_CHAIN: CardDef = vellum_card::card(
    "Given Sorcery Chain",
    &[Face {
        abilities: &[Ability::mana_of(EXILE_A_CREATURE, ONE_MORE).spent_only(&FOR_SORCERIES)],
        ..PERMANENT
    }],
);
/// A creature with {T}: Add {G}, which can make its mana before it is exiled.
static GROWER: CardDef = vellum_card::card(
    "Given Grower",
    &[Face {
        cost: vellum_card::mana("{2}"),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))],
        ..CREATURE
    }],
);
/// "{B}, {T}, Discard a card: Add {B}{B}{B}.", which no payment activates.
static WITCH: CardDef = vellum_card::card(
    "Given Witch",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of(
                vellum_card::mana("{B}"),
                &[CostPart::TAP, CostPart::discard(Filter::Any)],
            ),
            ManaSet::of(ManaColor::Black, 3),
        )],
        ..CREATURE
    }],
);

const fn trinket(cost: &str) -> Face {
    Face {
        types: Types::ARTIFACT,
        cost: vellum_card::mana(cost),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}
static TRINKET_0: CardDef = vellum_card::card("Given Trinket 0", &[trinket("{0}")]);
static TRINKET_1: CardDef = vellum_card::card("Given Trinket 1", &[trinket("{1}")]);
static TRINKET_4: CardDef = vellum_card::card("Given Trinket 4", &[trinket("{4}")]);

const fn spell(cost: &str) -> Face {
    Face {
        cost: vellum_card::mana(cost),
        ..SORCERY
    }
}
static BLACK_SPELL: CardDef = vellum_card::card("Given Spell 1BB", &[spell("{1}{B}{B}")]);
static RED_SPELL: CardDef = vellum_card::card("Given Spell RRG", &[spell("{R}{R}{G}")]);
static SMALL_SPELL: CardDef = vellum_card::card("Given Spell 1B", &[spell("{1}{B}")]);
static BIG_SPELL: CardDef = vellum_card::card("Given Spell 3B", &[spell("{3}{B}")]);
/// "As an additional cost to cast this spell, discard a card."
static DISCARDING: CardDef = vellum_card::card(
    "Given Discarding Spell",
    &[Face {
        additional_cost: &[CostPart::discard(Filter::Any)],
        ..spell("{1}{B}")
    }],
);
/// "As an additional cost to cast this spell, discard a card or sacrifice a creature."
static CHOOSING: CardDef = vellum_card::card(
    "Given Choosing Spell",
    &[Face {
        additional_cost: &[CostPart::OneOf(&[
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
        ])],
        ..spell("{1}{B}")
    }],
);
static CREATURE_SPELL: CardDef = vellum_card::card(
    "Given Creature Spell",
    &[Face {
        cost: vellum_card::mana("{1}{R}"),
        ..CREATURE
    }],
);
/// "{2}, Discard this card: Draw a card."
static CYCLER: CardDef = vellum_card::card(
    "Given Cycler",
    &[Face {
        abilities: &[Ability::cycling(vellum_card::mana("{2}"))],
        ..spell("{9}")
    }],
);

/// "{0}: You gain 1 life.", something to do at priority, so that the game waits in the main phase
/// once the spell has resolved rather than going on to attacks, which tap creatures too.
static WAITER: CardDef = vellum_card::card(
    "Given Waiter",
    &[Face {
        abilities: &[Ability::activated(Cost::mana(ManaCost::generic(0))).effect(
            &vellum_card::prelude::gain_life(vellum_card::prelude::you(), 1),
        )],
        ..PERMANENT
    }],
);

static GIVEN_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &REFLECTION,
    &ELF,
    &DISCARDER,
    &BLOOM,
    &APPRENTICE,
    &PRIEST,
    &SPENDER,
    &LUMBERJACK,
    &COMPANY,
    &CHAIN,
    &SORCERY_CHAIN,
    &GROWER,
    &WITCH,
    &TRINKET_0,
    &TRINKET_1,
    &TRINKET_4,
    &BLACK_SPELL,
    &RED_SPELL,
    &SMALL_SPELL,
    &BIG_SPELL,
    &DISCARDING,
    &CHOOSING,
    &CREATURE_SPELL,
    &CYCLER,
    &WAITER,
]);

const GIVERS: &[&str] = &[
    "Given Familiar",
    "Given Bloom",
    "Given Apprentice",
    "Given Priest",
    "Given Spender",
    "Given Lumberjack",
    "Given Company",
    "Given Chain",
];
const GIVEN: &[&str] = &[
    "Test Land",
    "Outlet Elf",
    "Outlet Reflection",
    "Given Trinket 0",
    "Given Trinket 1",
    "Given Trinket 4",
    "Given Grower",
    "Given Witch",
];
const SUBJECTS: &[&str] = &[
    "Given Spell 1BB",
    "Given Spell RRG",
    "Given Spell 3B",
    "Given Discarding Spell",
    "Given Creature Spell",
];

const DECK: &[(u8, &str)] = &[
    (12, "Test Land"),
    (4, "Outlet Elf"),
    (2, "Outlet Reflection"),
    (2, "Given Familiar"),
    (2, "Given Bloom"),
    (2, "Given Apprentice"),
    (2, "Given Priest"),
    (2, "Given Spender"),
    (2, "Given Lumberjack"),
    (2, "Given Company"),
    (2, "Given Chain"),
    (2, "Given Sorcery Chain"),
    (3, "Given Grower"),
    (2, "Given Witch"),
    (3, "Given Trinket 0"),
    (3, "Given Trinket 1"),
    (3, "Given Trinket 4"),
    (3, "Given Spell 1BB"),
    (3, "Given Spell RRG"),
    (1, "Given Spell 1B"),
    (3, "Given Spell 3B"),
    (3, "Given Discarding Spell"),
    (3, "Given Creature Spell"),
    (3, "Given Cycler"),
    (1, "Given Waiter"),
    (1, "Given Choosing Spell"),
];

fn table() -> GameTable {
    GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &GIVEN_CARDS,
        [DECK, DECK],
    )
    .unwrap()
}

/// A game in the first player's main phase with an empty hand.
fn empty_handed(t: &GameTable, seed: u64) -> (State, crate::facade::Seat) {
    let mut s = State::new(t, seed, Profile::EXACT).unwrap();
    super::super::begin(t, &mut s);
    let p = s.turn().starting_player();
    for slot in crate::fixture_slots(s.zone(crate::facade::state::ZoneKey::Of(p, Zone::Hand))) {
        s.board().place(slot, Zone::Library).unwrap();
    }
    s.settle_question();
    let mut turn = s.board();
    turn.set_active(p);
    turn.set_step(crate::facade::state::TurnStep::PrecombatMain);
    turn.set_priority(p);
    (s, p)
}

/// The position of the option that casts or activates `slot`, if one is offered.
fn offer(d: &crate::facade::Decision, wanted: crate::facade::ids::Slot) -> Option<usize> {
    (0..d.len()).find(|&i| {
        matches!(d.candidates.option(Choice(i as u16)),
            Some(Opt::Cast { slot, .. } | Opt::Activate { slot, .. }) if slot == wanted)
    })
}

#[test]
fn payments_that_give_objects_agree_with_the_reference_on_seeded_boards() {
    let t = table();
    let mut rng = SplitMix64::new(0x61FE);
    let (mut paid, mut needed, mut refused, mut outcomes) = (0, 0, 0, 0);
    for board in 0..240u64 {
        let (mut s, p) = empty_handed(&t, board + 1);
        let mut placed = Vec::new();
        for _ in 0..=rng.below(2) {
            let name = GIVERS[rng.below(GIVERS.len() as u64) as usize];
            place_permanent(&t, &mut s, &mut rng, p, name, &mut placed);
        }
        for _ in 0..rng.below(5) {
            let name = GIVEN[rng.below(GIVEN.len() as u64) as usize];
            place_permanent(&t, &mut s, &mut rng, p, name, &mut placed);
        }
        place(&t, &mut s, p, "Given Waiter", Zone::Battlefield).unwrap();
        let held = rng.below(4);
        for name in ["Test Land", "Given Trinket 1", "Given Cycler"]
            .into_iter()
            .take(held as usize)
        {
            place(&t, &mut s, p, name, Zone::Hand).unwrap();
        }
        let subject = SUBJECTS[rng.below(SUBJECTS.len() as u64) as usize];
        let card = place(&t, &mut s, p, subject, Zone::Hand).unwrap();
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        let ctx = format!("board {board}: {placed:?}, {held} other cards, {subject}");
        let paying = mana::Paying::casting(&s, &t, card, vellum_card::FaceIx::FRONT);
        let funds = mana::Funds::of(&s, &t, p).unwrap();
        for cost in ["{1}", "{B}{B}", "{R}{G}", "{2}{G}", "{4}", "{B}{R}", "{6}"] {
            let cost: ManaCost = vellum_card::mana(cost);
            let expected = crate::facade::reference::reference_outlets(&s, &t, p, cost, paying)
                .expect("the brute force reads the board");
            let none = Bitboard::EMPTY;
            assert_eq!(
                funds.pays_for(&s, &t, cost, none, paying),
                expected,
                "Funds::pays_for disagrees for {cost:?}: {ctx}"
            );
            assert_eq!(
                mana::payable(&s, &t, p, cost, none, paying).unwrap(),
                expected,
                "mana::payable disagrees for {cost:?}: {ctx}"
            );
            let plain = !mana::plans(&s, &t, &mut Sink::off(), p, cost, none, false, paying)
                .unwrap()
                .is_empty();
            needed += usize::from(expected && !plain);
        }
        let cost = s.card_def(&t, card).unwrap().front().cost;
        let pays = crate::facade::reference::reference_outlets(&s, &t, p, cost, paying).unwrap();
        let before = s;
        let mut outcome = OutcomeCheck::new(&before, p, cost, paying);
        for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
            let mut s = before;
            s.set_profile(Profile {
                payment,
                ..Profile::EXACT
            });
            let d = super::super::decide(&t, &mut s);
            let offered = offer(&d, card);
            let ctx = format!("{payment:?}, {ctx}");
            if subject == DISCARDING.name {
                // The card its own cost discards is one the mana may not take.
                assert!(offered.is_none() || (pays && held > 0), "{ctx}");
            } else {
                assert_eq!(offered.is_some(), pays, "offered as it is payable: {ctx}");
            }
            let Some(i) = offered else {
                refused += 1;
                continue;
            };
            paid += 1;
            let mut x = Scratch::new();
            crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
            let mut leaves = 120;
            // The reference reads no card that an additional cost takes.
            let check = (subject != DISCARDING.name).then_some(&mut outcome);
            every_sequence_casts(&t, &s, card, &ctx, &mut leaves, check);
        }
        outcomes += outcome.verified.len();
    }
    assert!(
        paid > 120 && needed > 150 && refused > 50 && outcomes > 60,
        "{paid} {needed} {refused} {outcomes}"
    );
}

/// "As an additional cost to cast this spell, discard a card." with "Discard a card: Add {B}.":
/// {1}{B} beside one land takes one card for mana, so the spell needs two others. The same goes for
/// a cost that may be paid with a discard, where nothing else pays it.
#[test]
fn a_card_discarded_for_mana_does_not_pay_an_additional_cost_too() {
    let t = table();
    for (held, subject) in (0..3usize).flat_map(|held| [(held, &DISCARDING), (held, &CHOOSING)]) {
        let (mut s, p) = empty_handed(&t, 7);
        for name in ["Given Familiar", "Test Land", "Given Waiter"] {
            place(&t, &mut s, p, name, Zone::Battlefield).unwrap();
        }
        for name in ["Given Trinket 1", "Given Trinket 4"].iter().take(held) {
            place(&t, &mut s, p, name, Zone::Hand).unwrap();
        }
        let card = place(&t, &mut s, p, subject.name, Zone::Hand).unwrap();
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        let d = super::super::decide(&t, &mut s);
        let offered = offer(&d, card);
        let ctx = format!("{}, {held} other cards", subject.name);
        assert_eq!(offered.is_some(), held == 2, "{ctx}");
        let Some(i) = offered else { continue };
        let mut x = Scratch::new();
        crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
        every_sequence_casts(&t, &s, card, &ctx, &mut 200, None);
    }
}

/// Cycling discards the card itself, so no mana ability discards it for the cycling's mana.
#[test]
fn a_card_that_cycles_is_not_discarded_for_its_own_mana() {
    let t = table();
    for held in 0..3usize {
        let (mut s, p) = empty_handed(&t, 7);
        place(&t, &mut s, p, "Given Familiar", Zone::Battlefield).unwrap();
        for name in ["Given Trinket 1", "Given Trinket 4"].iter().take(held) {
            place(&t, &mut s, p, name, Zone::Hand).unwrap();
        }
        let card = place(&t, &mut s, p, CYCLER.name, Zone::Hand).unwrap();
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        let d = super::super::decide(&t, &mut s);
        assert_eq!(offer(&d, card).is_some(), held == 2, "{held} other cards");
    }
}

/// The price of "{B}, {T}, Discard a card: Add {B}{B}{B}." is paid at priority, first, and the
/// player then chooses the card.
#[test]
fn an_outlet_with_a_price_is_activated_at_priority() {
    let t = table();
    for (black, held) in [(1u8, 2usize), (0, 2), (1, 0)] {
        let (mut s, p) = empty_handed(&t, 7);
        let witch = place(&t, &mut s, p, "Given Witch", Zone::Battlefield).unwrap();
        let mut cards = Vec::new();
        for name in ["Given Trinket 1", "Given Trinket 4"].iter().take(held) {
            cards.push(place(&t, &mut s, p, name, Zone::Hand).unwrap());
        }
        let mut pool = ManaPool::default();
        pool[ManaColor::Black] = black;
        s.board().set_mana(p, pool);
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        let d = super::super::decide(&t, &mut s);
        let offered = offer(&d, witch);
        assert_eq!(offered.is_some(), black == 1 && held == 2, "{black} {held}");
        let Some(i) = offered else { continue };
        let mut x = Scratch::new();
        crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
        let d = super::super::decide(&t, &mut s);
        assert_eq!(d.kind, DecisionKind::ChooseObject);
        let i = (0..d.len())
            .find(|&i| d.candidates.object(Choice(i as u16)) == Some(cards[1]))
            .expect("each card may be discarded");
        crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
        assert_eq!(s.object(cards[1]).zone(), Zone::Graveyard);
        assert_eq!(s.object(cards[0]).zone(), Zone::Hand);
        assert!(s.object(witch).is_tapped());
        assert_eq!(s.player(p).mana().amounts()[ManaColor::Black.index()], 3);
    }
}

/// "Exile a creature you control: Add X mana of any one color, where X is 1 plus the exiled
/// creature's mana value." at priority asks for the creature and then once for the color, and all of
/// the mana has that color.
#[test]
fn an_exiled_creature_makes_its_mana_value_and_one_more_of_one_color() {
    let t = table();
    let (mut s, p) = empty_handed(&t, 7);
    let chain = place(&t, &mut s, p, CHAIN.name, Zone::Battlefield).unwrap();
    let elf = place(&t, &mut s, p, "Outlet Elf", Zone::Battlefield).unwrap();
    let grower = place(&t, &mut s, p, GROWER.name, Zone::Battlefield).unwrap();
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    let mut x = Scratch::new();
    let d = super::super::decide(&t, &mut s);
    let i = offer(&d, chain).expect("two creatures can be exiled");
    crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
    let d = super::super::decide(&t, &mut s);
    assert_eq!(d.kind, DecisionKind::ChooseObject);
    let i = (0..d.len())
        .find(|&i| d.candidates.object(Choice(i as u16)) == Some(grower))
        .expect("the creature may be exiled");
    crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
    let d = super::super::decide(&t, &mut s);
    assert_eq!(d.prompt.purpose, vellum_card::Purpose::ManaColor);
    assert_eq!(d.len(), 5);
    crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    assert_eq!(s.object(grower).zone(), Zone::Exile);
    assert_eq!(s.object(elf).zone(), Zone::Battlefield);
    let mut made: Vec<_> = s.player(p).mana().amounts().to_vec();
    made.retain(|&n| n > 0);
    assert_eq!(made, [3], "three mana of one color");
}

/// "Spend this mana only to cast sorcery spells." restricts each mana that an exiled creature makes:
/// all of it floats, a creature spell can't be cast with it, and a sorcery takes what it costs and
/// leaves the rest.
#[test]
fn each_mana_from_an_exiled_creature_keeps_its_restriction() {
    let t = table();
    let (mut s, p) = empty_handed(&t, 7);
    let chain = place(&t, &mut s, p, SORCERY_CHAIN.name, Zone::Battlefield).unwrap();
    place(&t, &mut s, p, GROWER.name, Zone::Battlefield).unwrap();
    place(&t, &mut s, p, WAITER.name, Zone::Battlefield).unwrap();
    let creature = place(&t, &mut s, p, CREATURE_SPELL.name, Zone::Hand).unwrap();
    let sorcery = place(&t, &mut s, p, SMALL_SPELL.name, Zone::Hand).unwrap();
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    let mut x = Scratch::new();
    let d = super::super::decide(&t, &mut s);
    assert!(offer(&d, creature).is_none(), "no payment exiles for it");
    assert!(offer(&d, sorcery).is_some(), "exiling the creature pays");
    let i = offer(&d, chain).expect("the creature can be exiled");
    crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
    let d = super::super::decide(&t, &mut s);
    assert_eq!(d.prompt.purpose, vellum_card::Purpose::ManaColor);
    // White, blue, black.
    crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(2));
    let held = s.player(p).remembered_mana();
    assert_eq!(held.len(), 3);
    assert!(held.iter().all(|mana| mana.color == ManaColor::Black));
    let d = super::super::decide(&t, &mut s);
    assert!(offer(&d, creature).is_none());
    let i = offer(&d, sorcery).expect("two of the three mana pay for it");
    crate::facade::apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
    assert_eq!(s.player(p).remembered_mana().len(), 1);
}
