//! "This creature gains all activated abilities of target creature until end of turn."
//! ([`LentFrom::Target`]) and "You may spend blue mana as though it were mana of any color to pay
//! the activation costs of this creature's abilities." ([`Governed::SpendColorAsAnyColor`]).

use vellum_card::ObjectAbility;
use vellum_card::prelude::*;

use super::cast::{Game, index_of};
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Payment, Profile, reference};

const fn creature_with(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(abilities)
}

const fn makes(color: ManaColor) -> Ability {
    Ability::tap_for_mana(ManaSet::one(color))
}

static BORROWER: CardDef = card(
    "Test Borrower",
    &[creature_with(&[
        Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&modify(
                this(),
                &[Modification::Lend(&Lent {
                    from: LentFrom::TARGET,
                    which: Lends::Activated,
                })],
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendColorAsAnyColor(ManaColor::Blue, Objects::This),
            when: When::AsUsual,
        }),
    ])],
);

/// "{0}: You gain 2 life. Activate only once each turn.", "{T}: Add {G}." and a triggered ability,
/// which is not lent.
static DONOR: CardDef = card(
    "Test Donor",
    &[creature_with(&[
        Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 2))
            .once_each_turn(),
        makes(ManaColor::Green),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&gain_life(you(), 100)),
    ])],
);

/// "{1}{R}: You gain 3 life." and "{C}: You gain 4 life."
static PRICED: CardDef = card(
    "Test Priced",
    &[creature_with(&[
        Ability::activated(Cost::mana(ManaCost::new(1, [0, 0, 0, 1, 0, 0])))
            .effect(&gain_life(you(), 3)),
        Ability::activated(Cost::mana(ManaCost::new(0, [0, 0, 0, 0, 0, 1])))
            .effect(&gain_life(you(), 4)),
    ])],
);

/// "Creatures lose all abilities except mana abilities."
static DULL: CardDef = card(
    "Test Dull",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: None,
            modifications: &[Modification::LoseNonManaAbilities],
        })])],
);

/// "Artifact creatures have "{0}: You gain 5 life. Destroy Test Teacher.""
static TEACHER: CardDef = card(
    "Test Teacher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::ARTIFACT)),
            condition: None,
            modifications: &[Modification::Grant(GrantIx::new(0))],
        })])
        .grants(&[Ability::activated(Cost::NONE)
            .effect(&sequence(&[gain_life(you(), 5), destroy(granter())]))])],
);
static PUPIL: CardDef = card(
    "Test Pupil",
    &[creature_with(&[]).types(Types::ARTIFACT.union(Types::CREATURE))],
);
/// A land creature with a basic land type, whose mana ability no card prints.
static ARBOR: CardDef = card(
    "Test Arbor",
    &[creature_with(&[])
        .types(Types::LAND.union(Types::CREATURE))
        .subtypes(Subtypes::of(&[Subtype::Forest]))],
);

const fn land(ability: &'static [Ability]) -> Face {
    Face::EMPTY.types(Types::LAND).abilities(ability)
}
static BLUE_LAND: CardDef = card("Test Blue Land", &[land(&[makes(ManaColor::Blue)])]);
static GREEN_LAND: CardDef = card("Test Green Land", &[land(&[makes(ManaColor::Green)])]);

static CARDS: CardTable = CardTable::new(&[
    &BLUE_LAND,
    &GREEN_LAND,
    &BORROWER,
    &DONOR,
    &PRICED,
    &DULL,
    &TEACHER,
    &PUPIL,
    &ARBOR,
]);
const DECK: &Decklist = &[
    (12, "Test Blue Land"),
    (12, "Test Green Land"),
    (3, "Test Borrower"),
    (3, "Test Donor"),
    (2, "Test Priced"),
    (2, "Test Dull"),
    (2, "Test Teacher"),
    (2, "Test Pupil"),
    (2, "Test Arbor"),
];

fn refresh(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    g.s.check_invariants(&g.t).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
}

/// The abilities lent to `slot` now.
fn lent(g: &mut Game, slot: Slot) -> Vec<ObjectAbility> {
    refresh(g);
    (g.s.abilities(&g.t, slot))
        .map(|(ability, _)| ability)
        .filter(|ability| matches!(ability, ObjectAbility::Lent(..)))
        .collect()
}

fn offers(g: &mut Game, slot: Slot, ability: ObjectAbility) -> bool {
    refresh(g);
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, Opt::Activate { slot, ability }).is_some()
}

fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
    (g, borrower)
}

/// Activates the borrower's own ability with `donor` as its target, and resolves it.
fn borrow(g: &mut Game, borrower: Slot, donor: Slot) {
    refresh(g);
    g.pick(Opt::Activate {
        slot: borrower,
        ability: ObjectAbility::own(0),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(donor);
    }
    g.pass_both();
}

fn use_ability(g: &mut Game, slot: Slot, ability: ObjectAbility) -> i64 {
    let life = |g: &Game| i64::from(g.s.player(g.me).life());
    let before = life(g);
    g.pick(Opt::Activate { slot, ability });
    g.pass_both();
    life(g) - before
}

/// "If you make two copies of an ability that can be activated once a turn, you can activate each
/// of them once a turn." They stay as their donor, an opponent's creature, leaves, and end with the
/// turn.
#[test]
fn two_loans_of_one_creature_are_used_apart_and_outlast_it() {
    let (mut g, borrower) = game();
    let donor = g.give(g.them, DONOR.name, Zone::Battlefield);
    borrow(&mut g, borrower, donor);
    assert_eq!(lent(&mut g, borrower).len(), 2, "no triggered ability");
    borrow(&mut g, borrower, donor);
    let all = lent(&mut g, borrower);
    assert_eq!(all.len(), 4);
    g.s.move_object(&mut Sink::off(), donor, Zone::Exile, Place::Top)
        .unwrap();
    assert_eq!(lent(&mut g, borrower), all);

    let mut gained = 0;
    for &ability in &all {
        while gained < 100 && offers(&mut g, borrower, ability) {
            gained += use_ability(&mut g, borrower, ability);
        }
    }
    assert_eq!(gained, 4, "each copy once");

    let turn = g.s.turn().active();
    while g.s.turn().active() == turn {
        g.decide();
        g.choose(Choice(0));
    }
    assert!(lent(&mut g, borrower).is_empty());
}

/// An ability another effect gave the target is one of its abilities, and one it lost is not.
#[test]
fn the_target_lends_what_it_has_as_the_ability_resolves() {
    let (mut g, borrower) = game();
    let pupil = g.give(g.them, PUPIL.name, Zone::Battlefield);
    let teacher = g.give(g.them, TEACHER.name, Zone::Battlefield);
    borrow(&mut g, borrower, pupil);
    g.s.move_object(&mut Sink::off(), teacher, Zone::Graveyard, Place::Top)
        .unwrap();
    let all = lent(&mut g, borrower);
    assert_eq!(all.len(), 1);
    assert_eq!(use_ability(&mut g, borrower, all[0]), 5);

    let (mut g, borrower) = game();
    let donor = g.give(g.them, DONOR.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: borrower,
        ability: ObjectAbility::own(0),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(donor);
    }
    let dull = g.give(g.them, DULL.name, Zone::Battlefield);
    refresh(&mut g);
    g.pass_both();
    g.s.move_object(&mut Sink::off(), dull, Zone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(lent(&mut g, borrower).len(), 1, "the mana ability alone");
}

/// An ability that names what gave it to the target still means that permanent, as Leonin Bola's
/// ruling says of Quicksilver Elemental: "You can actually unattach your opponent's Bola".
#[test]
fn a_borrowed_ability_names_what_granted_it_to_the_target() {
    let (mut g, borrower) = game();
    let pupil = g.give(g.them, PUPIL.name, Zone::Battlefield);
    let teacher = g.give(g.them, TEACHER.name, Zone::Battlefield);
    borrow(&mut g, borrower, pupil);
    let all = lent(&mut g, borrower);
    assert_eq!(use_ability(&mut g, borrower, all[0]), 5);
    assert_eq!(g.s.object(teacher).zone(), Zone::Graveyard);
}

/// The mana ability of a basic land type is one of the target's activated abilities (see CR
/// 305.6), though no card prints it.
#[test]
fn a_land_creature_lends_the_mana_ability_of_its_type() {
    let (mut g, borrower) = game();
    let arbor = g.give(g.them, ARBOR.name, Zone::Battlefield);
    let green = |g: &Game| g.s.derived(borrower).keywords.intrinsic_mana() & (1 << 4) != 0;
    refresh(&mut g);
    assert!(!green(&g));
    borrow(&mut g, borrower, arbor);
    refresh(&mut g);
    assert!(green(&g));
}

/// Blue mana pays {R} of the borrower's ability, alone or with other mana for {1}, but no {C} (see
/// CR 107.4c). Green mana pays only {1}, and blue mana pays no {R} of the donor's own ability.
#[test]
fn blue_mana_pays_a_colored_symbol_of_its_own_abilities_alone() {
    for (lands, pays) in [
        ([BLUE_LAND.name, BLUE_LAND.name], true),
        ([BLUE_LAND.name, GREEN_LAND.name], true),
        ([GREEN_LAND.name, GREEN_LAND.name], false),
    ] {
        for payment in [Payment::KeepMostPayable, Payment::Manual] {
            let profile = Profile {
                payment,
                ..Profile::EXACT
            };
            let mut g = Game::with(&CARDS, DECK, profile);
            let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
            let priced = g.give(g.me, PRICED.name, Zone::Battlefield);
            for land in lands {
                g.give(g.me, land, Zone::Battlefield);
            }
            borrow(&mut g, borrower, priced);
            let all = lent(&mut g, borrower);
            assert_eq!(all.len(), 2);
            assert_eq!(offers(&mut g, borrower, all[0]), pays, "{lands:?}");
            assert!(!offers(&mut g, borrower, all[1]), "{{C}}");
            assert!(!offers(&mut g, priced, ObjectAbility::own(0)));
            if !pays {
                continue;
            }
            let before = g.s.player(g.me).life();
            g.pick(Opt::Activate {
                slot: borrower,
                ability: all[0],
            });
            while g.current().kind != DecisionKind::Priority {
                g.choose(Choice(0));
            }
            g.pass_both();
            assert_eq!(g.s.player(g.me).life(), before + 3);
        }
    }
}

const LEND: Ability = Ability::activated(Cost::NONE)
    .target(&TargetSpec::creature())
    .effect(&modify(
        this(),
        &[Modification::Lend(&Lent {
            from: LentFrom::TARGET,
            which: Lends::Activated,
        })],
        Duration::EndOfTurn,
    ));
/// [`BORROWER`] without the permission to spend blue mana as any color.
static STRICT: CardDef = card("Test Strict Borrower", &[creature_with(&[LEND])]);
/// [`BORROWER`], which can also be sacrificed for {U}.
static FLEETING: CardDef = card(
    "Test Fleeting Borrower",
    &[creature_with(&[
        LEND,
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendColorAsAnyColor(ManaColor::Blue, Objects::This),
            when: When::AsUsual,
        }),
        Ability::mana(
            Cost::of(ManaCost::NONE, &[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Blue),
        ),
    ])],
);

const GAIN: Effect = gain_life(you(), 3);
const fn gains(cost: &'static str) -> Ability {
    Ability::activated(Cost::mana(mana(cost))).effect(&GAIN)
}
/// Each cost with a symbol that a cost can't say blue mana pays too, and "{R}{R}".
static COSTLY: CardDef = card(
    "Test Costly",
    &[creature_with(&[
        gains("{R/W}"),
        gains("{2/W}"),
        gains("{S}{R}"),
        gains("{R/W}{R/W}"),
        gains("{R}{R}"),
    ])],
);
/// "{R/W}, {T}: Add {G}{G}." and "{G}{G}: You gain 3 life."
static FILTER: CardDef = card(
    "Test Filter",
    &[creature_with(&[
        Ability::mana(
            Cost::of(mana("{R/W}"), &[CostPart::TAP]),
            ManaSet::of(ManaColor::Green, 2),
        ),
        gains("{G}{G}"),
    ])],
);
static RED_LAND: CardDef = card("Test Red Land", &[land(&[makes(ManaColor::Red)])]);
static SNOW_LAND: CardDef = card(
    "Test Snow Land",
    &[land(&[makes(ManaColor::Blue)]).supertypes(Supertypes::SNOW)],
);
static COSTLY_CARDS: CardTable = CardTable::new(&[
    &BLUE_LAND,
    &GREEN_LAND,
    &RED_LAND,
    &SNOW_LAND,
    &BORROWER,
    &STRICT,
    &FLEETING,
    &COSTLY,
]);
const COSTLY_DECK: &Decklist = &[
    (10, "Test Blue Land"),
    (10, "Test Green Land"),
    (10, "Test Red Land"),
    (10, "Test Snow Land"),
    (5, "Test Borrower"),
    (5, "Test Strict Borrower"),
    (5, "Test Fleeting Borrower"),
    (5, "Test Costly"),
];
static FILTER_CARDS: CardTable = CardTable::new(&[&BLUE_LAND, &BORROWER, &STRICT, &FILTER]);
const FILTER_DECK: &Decklist = &[
    (30, "Test Blue Land"),
    (10, "Test Borrower"),
    (10, "Test Strict Borrower"),
    (10, "Test Filter"),
];

/// A game where `borrower` has borrowed the abilities of `donor`, beside `lands`.
fn borrowed(
    (cards, deck): (&'static CardTable, &'static Decklist),
    payment: Payment,
    (borrower, donor): (&CardDef, &CardDef),
    lands: &[&CardDef],
) -> (Game, Slot, Vec<ObjectAbility>) {
    let profile = Profile {
        payment,
        ..Profile::EXACT
    };
    let mut g = Game::with(cards, deck, profile);
    let borrower = g.give(g.me, borrower.name, Zone::Battlefield);
    let donor = g.give(g.them, donor.name, Zone::Battlefield);
    for land in lands {
        g.give(g.me, land.name, Zone::Battlefield);
    }
    borrow(&mut g, borrower, donor);
    let all = lent(&mut g, borrower);
    (g, borrower, all)
}

/// Pays for `ability` with the first option of each question, checking the state at each, and
/// returns the life it gains.
fn pay_and_resolve(g: &mut Game, slot: Slot, ability: ObjectAbility) -> i64 {
    let life = |g: &Game| i64::from(g.s.player(g.me).life());
    let before = life(g);
    g.pick(Opt::Activate { slot, ability });
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
        refresh(g);
    }
    g.pass_both();
    life(g) - before
}

const BOTH: [Payment; 2] = [Payment::KeepMostPayable, Payment::Manual];
const COSTLY_GAME: (&CardTable, &Decklist) = (&COSTLY_CARDS, COSTLY_DECK);

/// Blue mana pays {R/W}, {2/W} as one mana, and {R} beside an {S} that only a snow source pays, for
/// the creature with the permission alone.
#[test]
fn blue_mana_pays_a_symbol_of_two_other_colors_and_one_beside_snow() {
    let (blue, green, red, snow) = (&BLUE_LAND, &GREEN_LAND, &RED_LAND, &SNOW_LAND);
    // The ability, the lands, and whether they pay with the permission and without it.
    let cases: &[(usize, &[&CardDef], bool, bool)] = &[
        (0, &[blue], true, false),
        (0, &[green], false, false),
        (0, &[red], true, true),
        (1, &[blue], true, false),
        (1, &[green], false, false),
        (1, &[green, green], true, true),
        (2, &[snow, blue], true, false),
        (2, &[snow, snow], true, false),
        (2, &[blue, blue], false, false),
        (2, &[snow, green], false, false),
        (2, &[snow, red], true, true),
        (3, &[blue, blue], true, false),
        (3, &[blue, red], true, false),
        (3, &[blue, green], false, false),
    ];
    for payment in BOTH {
        for &(ability, lands, with, without) in cases {
            for (borrower, pays) in [(&BORROWER, with), (&STRICT, without)] {
                let (mut g, slot, all) = borrowed(COSTLY_GAME, payment, (borrower, &COSTLY), lands);
                let names: Vec<_> = lands.iter().map(|land| land.name).collect();
                let case = format!("{payment:?} {} {ability} {names:?}", borrower.name);
                assert_eq!(offers(&mut g, slot, all[ability]), pays, "{case}");
                if pays {
                    assert_eq!(pay_and_resolve(&mut g, slot, all[ability]), 3, "{case}");
                }
            }
        }
    }
}

/// After one blue mana pays an {R/W}, either blue or red mana still pays the other, and no mana
/// ability can be activated any more, which could end the permission in the middle of the payment.
#[test]
fn a_symbol_left_by_hand_still_takes_every_mana_it_did() {
    let lands = [&BLUE_LAND];
    let (mut g, slot, all) = borrowed(COSTLY_GAME, Payment::Manual, (&FLEETING, &COSTLY), &lands);
    for (color, n) in [(ManaColor::Blue, 2), (ManaColor::Red, 1)] {
        let _ = g.s.add_mana(g.me, None, color, n).unwrap();
    }
    refresh(&mut g);
    g.pick(Opt::Activate {
        slot,
        ability: all[3],
    });
    g.pick(Opt::Pool(ManaColor::Blue));
    let d = g.current();
    for color in [ManaColor::Blue, ManaColor::Red] {
        assert!(index_of(&d, Opt::Pool(color)).is_some(), "{color:?}");
    }
    assert_eq!(d.len(), 2, "only floating mana");
}

/// The permission ends as its creature is sacrificed for mana (see CR 611.3b), so that mana pays no
/// {R}, and a payment that needs the permission never offers the sacrifice.
#[test]
fn the_permission_does_not_outlast_its_creature() {
    for payment in BOTH {
        let one = [&BLUE_LAND];
        let (mut g, slot, all) = borrowed(COSTLY_GAME, payment, (&FLEETING, &COSTLY), &one);
        assert!(!offers(&mut g, slot, all[4]), "{payment:?}");
    }
    let two = [&BLUE_LAND, &BLUE_LAND];
    let (mut g, slot, all) = borrowed(COSTLY_GAME, Payment::Manual, (&FLEETING, &COSTLY), &two);
    assert!(offers(&mut g, slot, all[4]));
    g.pick(Opt::Activate {
        slot,
        ability: all[4],
    });
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        let sacrifices = (d.candidates.options())
            .any(|o| matches!(o, Opt::Activate { slot: of, .. } if of == slot));
        assert!(!sacrifices, "it would leave {{R}} unpaid");
        g.choose(Choice(0));
        refresh(&mut g);
    }
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
}

/// Blue mana pays the {R/W} of a borrowed mana ability too, at priority by hand and as part of the
/// payment for another ability.
#[test]
fn blue_mana_pays_the_price_of_a_borrowed_mana_ability() {
    for payment in BOTH {
        for (borrower, pays) in [(&BORROWER, true), (&STRICT, false)] {
            let cards = (&FILTER_CARDS, FILTER_DECK);
            let (mut g, slot, all) = borrowed(cards, payment, (borrower, &FILTER), &[&BLUE_LAND]);
            assert_eq!(offers(&mut g, slot, all[1]), pays, "{payment:?}");
            if !pays {
                assert!(!offers(&mut g, slot, all[0]));
                continue;
            }
            assert_eq!(pay_and_resolve(&mut g, slot, all[1]), 3, "{payment:?}");
        }
    }
    let cards = (&FILTER_CARDS, FILTER_DECK);
    let pair = (&BORROWER, &FILTER);
    let (mut g, slot, all) = borrowed(cards, Payment::Manual, pair, &[&BLUE_LAND]);
    assert!(offers(&mut g, slot, all[0]));
    g.pick(Opt::Activate {
        slot,
        ability: all[0],
    });
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
        refresh(&mut g);
    }
    let floating = g.s.player(g.me).mana().amounts();
    assert_eq!(i64::from(floating[ManaColor::Green.index()]), 2);
}

/// "{0}: Each creature you control gains all activated abilities of target creature until end of
/// turn. You may spend blue mana as though it were mana of any color to activate those abilities."
static TINKERER: CardDef = card(
    "Test Tinkerer",
    &[creature_with(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&modify(
            permanents(creature_you_control()),
            &[Modification::Lend(&Lent {
                from: LentFrom::TARGET,
                which: Lends::ActivatedColorAsAny(ManaColor::Blue),
            })],
            Duration::EndOfTurn,
        ))])],
);
static TINKERED_CARDS: CardTable =
    CardTable::new(&[&BLUE_LAND, &GREEN_LAND, &TINKERER, &PRICED, &COSTLY]);
const TINKERED_DECK: &Decklist = &[
    (20, "Test Blue Land"),
    (20, "Test Green Land"),
    (8, "Test Tinkerer"),
    (8, "Test Priced"),
    (4, "Test Costly"),
];

/// Every creature its controller had then gains the abilities, and one that arrives later doesn't.
/// Blue mana pays {R} of the abilities the effect gave, however the mana is paid, and no colored
/// symbol of an ability that the same creature has of its own (see CR 609.4b). Green mana pays
/// neither.
#[test]
fn blue_mana_pays_for_the_abilities_lent_to_a_group_alone() {
    for (lands, pays) in [
        ([BLUE_LAND.name, BLUE_LAND.name], true),
        ([GREEN_LAND.name, GREEN_LAND.name], false),
    ] {
        for payment in [Payment::KeepMostPayable, Payment::Manual] {
            let profile = Profile {
                payment,
                ..Profile::EXACT
            };
            let mut g = Game::with(&TINKERED_CARDS, TINKERED_DECK, profile);
            let tinkerer = g.give(g.me, TINKERER.name, Zone::Battlefield);
            let priced = g.give(g.me, PRICED.name, Zone::Battlefield);
            let costly = g.give(g.them, COSTLY.name, Zone::Battlefield);
            for land in lands {
                g.give(g.me, land, Zone::Battlefield);
            }
            borrow(&mut g, tinkerer, costly);
            let late = g.give(g.me, PRICED.name, Zone::Battlefield);
            assert!(lent(&mut g, late).is_empty());
            assert!(lent(&mut g, costly).is_empty(), "their creature");
            for slot in [tinkerer, priced] {
                let all = lent(&mut g, slot);
                assert_eq!(all.len(), 5);
                // "{R/W}{R/W}" and "{R}{R}".
                for ability in [all[3], all[4]] {
                    assert_eq!(offers(&mut g, slot, ability), pays, "{lands:?}");
                }
            }
            // "{1}{R}", its own.
            assert!(!offers(&mut g, priced, ObjectAbility::own(0)));
            if !pays {
                continue;
            }
            let ability = lent(&mut g, priced)[4];
            let before = g.s.player(g.me).life();
            g.pick(Opt::Activate {
                slot: priced,
                ability,
            });
            while g.current().kind != DecisionKind::Priority {
                g.choose(Choice(0));
            }
            g.pass_both();
            assert_eq!(g.s.player(g.me).life(), before + 3);
        }
    }
}
