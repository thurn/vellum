//! Payments with an outlet that taps two creatures at once: whether a cost can be paid agrees
//! with the brute force, a spell is offered exactly when it can be paid, and every sequence of
//! the options its payment offers ends with it cast.

use super::*;

/// "Tap two untapped creatures you control: Add one mana of any color.", a creature that can be
/// one of the two, as Supportive Parents is, even with summoning sickness (CR 302.6).
static TAP_TWO: CardDef = CardDef {
    name: "Outlet Couple",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                    measure: Measure::Count(2),
                    other: false,
                },
            )]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static COUPLE_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &TAP_TWO,
    &SAC_CREATURE,
    &TAP_CREATURE,
    &THOPTER,
    &ELF,
    &SPAWN,
    &SPELL_3,
    &SPELL_2U,
    &SPELL_1GW,
]);

const DECK: &[(u8, &str)] = &[
    (3, "Test Land"),
    (3, "Outlet Couple"),
    (2, "Outlet Altar"),
    (2, "Outlet Drum"),
    (6, "Outlet Thopter"),
    (4, "Outlet Elf"),
    (4, "Outlet Spawn"),
    (3, "Outlet Spell 3"),
    (3, "Outlet Spell 2U"),
    (3, "Outlet Spell 1GW"),
];
const BESIDE: [&str; 9] = [
    "Test Land",
    "Outlet Couple",
    "Outlet Altar",
    "Outlet Drum",
    "Outlet Thopter",
    "Outlet Thopter",
    "Outlet Thopter",
    "Outlet Elf",
    "Outlet Spawn",
];
const COUPLE_SPELLS: [&str; 3] = ["Outlet Spell 3", "Outlet Spell 2U", "Outlet Spell 1GW"];

#[test]
fn payments_that_tap_two_creatures_agree_with_the_reference_on_60_seeded_boards() {
    let t = GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &COUPLE_CARDS,
        [DECK, DECK],
    )
    .unwrap();
    let mut rng = SplitMix64::new(0x00C0_0B1E);
    let mut spells = 0;
    let mut through_couples = 0;
    for board in 0..60 {
        let mut s = State::new(&t, board + 1, Profile::EXACT).unwrap();
        super::super::begin(&t, &mut s);
        let p = s.turn().starting_player();
        let mut placed = Vec::new();
        place_permanent(&t, &mut s, &mut rng, p, TAP_TWO.name, &mut placed);
        for _ in 0..rng.below(6) {
            let name = BESIDE[rng.below(BESIDE.len() as u64) as usize];
            place_permanent(&t, &mut s, &mut rng, p, name, &mut placed);
        }
        let spell = COUPLE_SPELLS[rng.below(COUPLE_SPELLS.len() as u64) as usize];
        place(&t, &mut s, p, spell, Zone::Hand);
        let mut pool = ManaPool::default();
        pool[ManaColor::Colorless] = rng.below(3) as u8;
        s.board().set_mana(p, pool);
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        let ctx = format!(
            "board {board}: {placed:?}, {spell}, pool {:?}",
            pool.amounts()
        );
        let none = Bitboard::EMPTY;
        let nothing = mana::Paying::NOTHING;
        for cost in ["{1}", "{2}", "{3}", "{2}{U}", "{1}{G}{W}", "{W}{W}"] {
            let cost: ManaCost = vellum_card::mana(cost);
            let expected = crate::facade::reference::reference_outlets(&s, &t, p, cost, nothing)
                .expect("the brute force reads the board");
            assert_eq!(
                mana::payable(&s, &t, p, cost, none, nothing).unwrap(),
                expected,
                "mana::payable disagrees for {cost:?}: {ctx}"
            );
            let plain = !mana::plans(&s, &t, &mut Sink::off(), p, cost, none, false, nothing)
                .unwrap()
                .is_empty();
            let others = placed
                .iter()
                .any(|n| [SAC_CREATURE.name, TAP_CREATURE.name].contains(&n.as_str()));
            through_couples += usize::from(expected && !plain && !others);
        }
        let card = *(s.hand_by_definition(p).iter())
            .find(|&&slot| s.definition_name(&t, slot) == spell)
            .unwrap();
        let cost = s.card_def(&t, card).unwrap().front().cost;
        let expected =
            crate::facade::reference::reference_outlets(&s, &t, p, cost, nothing).unwrap();
        let before = s;
        let mut outcome = OutcomeCheck::new(&before, p, cost, nothing);
        for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
            let mut s = before;
            s.set_profile(Profile {
                payment,
                ..Profile::EXACT
            });
            let d = super::super::decide(&t, &mut s);
            let offer = (0..d.len()).find(|&i| {
                matches!(d.candidates.option(Choice(i as u16)),
                    Some(Opt::Cast { slot, .. }) if slot == card)
            });
            assert_eq!(offer.is_some(), expected, "{payment:?}: {ctx}");
            let Some(i) = offer else { continue };
            spells += 1;
            crate::facade::apply(
                &mut s,
                &t,
                &mut Scratch::new(),
                &mut Replay,
                Choice(i as u16),
            );
            let mut leaves = 60;
            let ctx = format!("{payment:?}, {ctx}");
            std::thread::scope(|scope| {
                std::thread::Builder::new()
                    .stack_size(SEQUENCE_STACK)
                    .spawn_scoped(scope, || {
                        every_sequence_casts(&t, &s, card, &ctx, &mut leaves, Some(&mut outcome));
                    })
                    .unwrap()
                    .join()
                    .unwrap();
            });
        }
    }
    assert!(spells > 20, "too few spells were cast: {spells}");
    assert!(
        through_couples > 10,
        "too few costs needed a Couple: {through_couples}"
    );
}
