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
