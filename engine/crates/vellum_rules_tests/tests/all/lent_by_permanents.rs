//! Activated abilities lent by other permanents on the battlefield
//! ([`LentFrom::Battlefield`]): "all activated abilities of creatures you control that don't have
//! the same name as this creature."

use vellum_card::effect::build::{add_counters, gain_life, this, you};
use vellum_card::{
    Ability, CardDef, Cost, CounterKind, Face, Filter, GrantIx, LayerSpec, Lends, Lent, LentFrom,
    LentSpending, Modification, ObjectAbility, Objects, Players, Subtype, Types,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::decision::DecisionKind;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile, continuous::layers, reference};
use vellum_card::{AbilitySources, Governed, Replacement, Rewrite, RuleChange, When};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

/// "All activated abilities of creatures you control that don't have the same name as this
/// creature."
static OTHERS: Lent = Lent {
    from: LentFrom::Battlefield(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Not(&Filter::SameNameAs(&Objects::This)),
    ])),
    which: Lends::Activated,
};

const MIMICS: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::Lend(&OTHERS)],
};

/// "This creature has all activated abilities of each other creature with a +1/+1 counter on it."
static COLLECTOR: CardDef = card(
    "Test Collector",
    &CREATURE.abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Lend(&Lent {
                from: LentFrom::Battlefield(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&Objects::This)),
                    Filter::WithCounter(Some(CounterKind::PlusOne)),
                ])),
                which: Lends::Activated,
            })],
        }),
        Ability::activated(Cost::NONE).effect(&gain_life(you(), 8)),
    ]),
);

const CREATURE: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::CREATURE)
    .power_toughness(2, 2);

static MIMIC: CardDef = card(
    "Test Mimic",
    &CREATURE.abilities(&[Ability::static_ability(&MIMICS)]),
);

/// The same ability under another name, with "{0}: You gain 7 life." of its own.
static TWIN: CardDef = card(
    "Test Other Mimic",
    &CREATURE.abilities(&[
        Ability::static_ability(&MIMICS),
        Ability::activated(Cost::NONE).effect(&gain_life(you(), 7)),
    ]),
);

/// "{0}: You gain 1 life. Activate only once each turn."
static ONCE_A: CardDef = card(
    "Test Once A",
    &CREATURE.abilities(&[Ability::activated(Cost::NONE)
        .effect(&gain_life(you(), 1))
        .once_each_turn()]),
);

/// "{0}: You gain 2 life. Activate only once each turn."
static ONCE_B: CardDef = card(
    "Test Once B",
    &CREATURE.abilities(&[Ability::activated(Cost::NONE)
        .effect(&gain_life(you(), 2))
        .once_each_turn()]),
);

/// "{0}: Put a +1/+1 counter on this creature."
static GROWER: CardDef = card(
    "Test Grower",
    &CREATURE.abilities(&[Ability::activated(Cost::NONE).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))]),
);

/// A land that is a creature with the basic land type Forest, and no written ability.
static ARBOR: CardDef = card(
    "Test Arbor",
    &Face::EMPTY
        .types(Types::LAND.union(Types::CREATURE))
        .subtypes(vellum_card::Subtypes::of(&[Subtype::Forest]))
        .power_toughness(1, 1),
);

/// "Other creatures you control have '{0}: You gain 4 life.'"
static TEACHER: CardDef = card(
    "Test Teacher",
    &CREATURE
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: Filter::All(&[Filter::Named("Test Vanilla"), Filter::Whose(&Players::You)]),
            }),
            condition: None,
            modifications: &[Modification::Grant(GrantIx::new(0))],
        })])
        .grants(&[Ability::activated(Cost::NONE).effect(&gain_life(you(), 4))]),
);

const COACHED: LayerSpec = LayerSpec {
    affected: Objects::All {
        zone: vellum_card::Zone::Battlefield,
        filter: Filter::Named("Test Vanilla"),
    },
    condition: None,
    modifications: &[Modification::Grant(GrantIx::new(0))],
};

/// "Creatures named Test Vanilla have '{0}: You gain 5 life. Activate only once each turn.'"
static COACH_A: CardDef = card(
    "Test Coach A",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&COACHED)])
        .grants(&[Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 5))
            .once_each_turn()]),
);

/// The same with 6 life.
static COACH_B: CardDef = card(
    "Test Coach B",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&COACHED)])
        .grants(&[Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 6))
            .once_each_turn()]),
);

static VANILLA: CardDef = card("Test Vanilla", &CREATURE);

/// "Creatures lose all abilities."
static PLAIN: CardDef = card(
    "Test Plain",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: Filter::Named("Test Once A"),
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })]),
);

static CHOOSER: CardDef = card(
    "Test Chooser",
    &CREATURE.abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::ChoosePermanent {
            among: &vellum_card::effect::build::nonland(),
            optional: true,
        })),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::ChosenPermanent,
                mana_abilities: true,
            },
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Lend(&Lent {
                from: LentFrom::ChosenPermanent,
                which: Lends::NonloyaltyAnyColor,
            })],
        }),
        Ability::activated(Cost::NONE).effect(&gain_life(you(), 3)),
    ]),
);

static DONOR: CardDef = card(
    "Test Donor",
    &CREATURE.abilities(&[
        Ability::activated(Cost::NONE).effect(&gain_life(you(), 1)),
        Ability::loyalty(1).effect(&gain_life(you(), 2)),
    ]),
);

static ROCK: CardDef = card(
    "Test Rock",
    &Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(vellum_card::ManaCost::NONE)
        .abilities(&[Ability::tap_for_mana(vellum_card::ManaSet::one(
            vellum_card::ManaColor::White,
        ))]),
);

static ONE: CardDef = card("Test One", &CREATURE.cost(vellum_card::mana("{1}")));

static CARDS: CardTable = CardTable::new(&[
    &LAND, &MIMIC, &TWIN, &ONCE_A, &ONCE_B, &GROWER, &ARBOR, &TEACHER, &VANILLA, &PLAIN, &COACH_A,
    &COACH_B, &CHOOSER, &DONOR, &ROCK, &ONE, &COLLECTOR,
]);

const DECK: &Decklist = &[
    (4, "Test Mimic"),
    (4, "Test Other Mimic"),
    (4, "Test Once A"),
    (4, "Test Once B"),
    (4, "Test Grower"),
    (4, "Test Arbor"),
    (4, "Test Teacher"),
    (4, "Test Vanilla"),
    (4, "Test Plain"),
    (2, "Test Coach A"),
    (2, "Test Coach B"),
    (4, "Test Land"),
    (4, "Test Chooser"),
    (4, "Test Donor"),
    (4, ROCK.name),
    (4, ONE.name),
    (4, COLLECTOR.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn put(g: &mut Game, name: &str) -> Slot {
    g.give(g.me, name, Zone::Battlefield)
}

fn refresh(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
}

/// The abilities lent to the permanent in `slot`, each with the name of the card it is on.
fn lent(g: &Game, slot: Slot) -> Vec<(ObjectAbility, &'static str)> {
    g.s.abilities(&g.t, slot)
        .filter(|(ability, _)| matches!(ability, ObjectAbility::Lent(..)))
        .map(|(ability, _)| {
            let (card, ..) = g.s.lent_ability(&g.t, slot, ability).unwrap();
            (ability, g.t.def(card).name)
        })
        .collect()
}

fn lenders(g: &Game, slot: Slot) -> Vec<&'static str> {
    lent(g, slot).into_iter().map(|(_, name)| name).collect()
}

/// The ability lent to `slot` that the card named `name` prints.
fn lent_by(g: &Game, slot: Slot, name: &str) -> ObjectAbility {
    let all = lent(g, slot);
    all.iter()
        .find(|&&(_, lender)| lender == name)
        .unwrap_or_else(|| panic!("{name} lends nothing: {all:?}"))
        .0
}

fn offers(g: &mut Game, slot: Slot, ability: ObjectAbility) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, Opt::Activate { slot, ability }).is_some()
}

fn use_it(g: &mut Game, slot: Slot, ability: ObjectAbility) {
    g.pick(Opt::Activate { slot, ability });
    g.pass_both();
}

fn life(g: &Game) -> i64 {
    g.s.player(g.me).life().into()
}

#[test]
fn only_its_controllers_creatures_with_other_names_lend() {
    let mut g = game();
    let mimic = put(&mut g, "Test Mimic");
    put(&mut g, "Test Mimic");
    put(&mut g, "Test Grower");
    g.give(g.them, "Test Once A", Zone::Battlefield);
    refresh(&mut g);
    assert_eq!(lenders(&g, mimic), ["Test Grower"]);

    // "This creature" is the one that has the ability.
    let grow = lent_by(&g, mimic, "Test Grower");
    use_it(&mut g, mimic, grow);
    assert_eq!(g.s.object(mimic).counters().plus_one, 1);
}

/// Puts a +1/+1 counter on the permanent in `slot`, or removes one, as an effect does in a game where
/// that permanent reads none itself.
fn count(g: &mut Game, slot: Slot, more: bool) {
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    if more {
        let _ =
            g.s.add_counters(object, CounterKind::PlusOne, 1, false)
                .unwrap();
    } else {
        let _ = g.s.remove_counters(object, CounterKind::PlusOne, 1, false);
    }
    refresh(g);
}

/// "Each other creature" leaves out the lender alone, whoever controls the rest: a creature of the
/// same name lends. A creature lends from the moment it has the counter, and no longer than that.
#[test]
fn each_other_creature_with_a_counter_lends() {
    let mut g = game();
    let first = put(&mut g, COLLECTOR.name);
    let second = put(&mut g, COLLECTOR.name);
    let theirs = g.give(g.them, "Test Once A", Zone::Battlefield);
    put(&mut g, "Test Grower");
    refresh(&mut g);
    assert!(lenders(&g, first).is_empty());

    count(&mut g, first, true);
    assert!(
        lenders(&g, first).is_empty(),
        "its own counter lends nothing"
    );
    assert_eq!(lenders(&g, second), [COLLECTOR.name]);
    count(&mut g, theirs, true);
    assert_eq!(lenders(&g, first), ["Test Once A"]);
    count(&mut g, theirs, false);
    assert!(lenders(&g, first).is_empty());
}

/// The mana ability of a basic land type is no written ability, so the layers give it to the
/// borrower as a keyword, which must follow the counters.
#[test]
fn a_forest_lends_its_mana_ability_while_it_has_a_counter() {
    let mut g = game();
    let collector = put(&mut g, COLLECTOR.name);
    let arbor = put(&mut g, "Test Arbor");
    refresh(&mut g);
    let green = |g: &Game| g.s.derived(collector).keywords.intrinsic_mana() != 0;
    assert!(!green(&g));
    for has in [true, false] {
        count(&mut g, arbor, has);
        assert_eq!(green(&g), has);
    }
}

/// Two with different names lend to each other, so each one's effect depends on the other's and
/// they apply in timestamp order (see CR 613.8b). The earlier has only what the later has of its
/// own. The later has all that the earlier borrowed too: its own ability back, and a second
/// instance of the one that a third creature lends them both.
#[test]
fn of_two_that_lend_to_each_other_only_the_later_has_what_the_earlier_borrows() {
    for first_is_mimic in [true, false] {
        let mut g = game();
        let mut names = ["Test Mimic", "Test Other Mimic"];
        if !first_is_mimic {
            names.reverse();
        }
        let [earlier, later] = names.map(|name| put(&mut g, name));
        put(&mut g, "Test Grower");
        refresh(&mut g);
        if first_is_mimic {
            assert_eq!(lenders(&g, earlier), ["Test Other Mimic", "Test Grower"]);
            assert_eq!(
                lenders(&g, later),
                ["Test Other Mimic", "Test Grower", "Test Grower"]
            );
        } else {
            assert_eq!(lenders(&g, earlier), ["Test Grower"]);
            assert_eq!(
                lenders(&g, later),
                ["Test Other Mimic", "Test Grower", "Test Grower"]
            );
        }
    }
}

/// Many that all lend to each other have an ability by a great many ways. The walk still ends,
/// and each lends no more than its numbering has room for.
#[test]
fn a_crowd_that_lends_to_each_other_ends() {
    let mut g = game();
    let mut last = None;
    for _ in 0..4 {
        put(&mut g, "Test Mimic");
        last = Some(put(&mut g, "Test Other Mimic"));
    }
    put(&mut g, "Test Once A");
    refresh(&mut g);
    let count = lent(&g, last.unwrap()).len();
    assert!((100..=255).contains(&count), "{count}");
}

/// The later of two that lend to each other has a donor's ability straight from the donor and
/// again through the earlier. Each is an ability of its own (see CR 602.5b), and a use stays with
/// the one that was used when the other way is gone.
#[test]
fn an_ability_lent_by_two_ways_has_a_use_for_each() {
    for uses_direct in [true, false] {
        let mut g = game();
        let earlier = put(&mut g, "Test Mimic");
        let later = put(&mut g, "Test Other Mimic");
        put(&mut g, "Test Once A");
        refresh(&mut g);
        let ways: Vec<_> = (lent(&g, later).into_iter())
            .filter(|&(_, name)| name == "Test Once A")
            .map(|(ability, _)| ability)
            .collect();
        // The earlier entered first, so what it lends comes first.
        let [through, direct] = ways[..] else {
            panic!("two ways: {ways:?}")
        };
        let (used, other) = if uses_direct {
            (direct, through)
        } else {
            (through, direct)
        };
        use_it(&mut g, later, used);
        assert!(!offers(&mut g, later, used));
        assert!(offers(&mut g, later, other));

        g.s.move_object(&mut Sink::off(), earlier, Zone::Exile, Place::Top)
            .unwrap();
        refresh(&mut g);
        let left = lent_by(&g, later, "Test Once A");
        let d = g.decide();
        let again = Opt::Activate {
            slot: later,
            ability: left,
        };
        assert_eq!(index_of(&d, again).is_none(), uses_direct);
    }
}

#[test]
fn an_ability_an_effect_granted_is_lent_and_a_lost_one_is_not() {
    let mut g = game();
    let mimic = put(&mut g, "Test Mimic");
    put(&mut g, "Test Teacher");
    put(&mut g, "Test Vanilla");
    put(&mut g, "Test Once A");
    refresh(&mut g);
    assert_eq!(lenders(&g, mimic), ["Test Teacher", "Test Once A"]);
    let granted = lent_by(&g, mimic, "Test Teacher");
    let before = life(&g);
    use_it(&mut g, mimic, granted);
    assert_eq!(life(&g), before + 4);

    put(&mut g, "Test Plain");
    refresh(&mut g);
    assert_eq!(lenders(&g, mimic), ["Test Teacher"]);
}

/// Each donor's "once each turn" is counted for the borrower by its donor, so a donor that
/// leaves or arrives doesn't move a use to another donor's ability.
#[test]
fn a_use_stays_with_its_donor_as_others_come_and_go() {
    let mut g = game();
    let mimic = put(&mut g, "Test Mimic");
    let first = put(&mut g, "Test Once A");
    let second = put(&mut g, "Test Once B");
    refresh(&mut g);
    let of_second = lent_by(&g, mimic, "Test Once B");
    use_it(&mut g, mimic, of_second);
    assert!(!offers(&mut g, mimic, of_second));
    let of_first = lent_by(&g, mimic, "Test Once A");
    assert!(offers(&mut g, mimic, of_first));
    // The donor's own use is another.
    assert!(offers(&mut g, second, ObjectAbility::own(0)));

    g.s.move_object(&mut Sink::off(), first, Zone::Exile, Place::Top)
        .unwrap();
    refresh(&mut g);
    let d = g.decide();
    let of_second = lent_by(&g, mimic, "Test Once B");
    let again = Opt::Activate {
        slot: mimic,
        ability: of_second,
    };
    assert!(index_of(&d, again).is_none(), "it was used this turn");
}

/// Two effects that each give a creature a "once each turn" ability give it two, and a use of
/// one borrowed ability leaves the other (see CR 602.5b).
#[test]
fn two_granted_abilities_of_one_donor_have_uses_of_their_own() {
    let mut g = game();
    let mimic = put(&mut g, "Test Mimic");
    put(&mut g, "Test Vanilla");
    put(&mut g, "Test Coach A");
    put(&mut g, "Test Coach B");
    refresh(&mut g);
    let first = lent_by(&g, mimic, "Test Coach A");
    let second = lent_by(&g, mimic, "Test Coach B");
    use_it(&mut g, mimic, first);
    assert!(!offers(&mut g, mimic, first));
    assert!(offers(&mut g, mimic, second));
}

/// See CR 305.6: a land creature's basic land type gives it a mana ability that no face lists.
#[test]
fn the_mana_ability_of_a_basic_land_type_is_lent() {
    let mut g = game();
    let mimic = put(&mut g, "Test Mimic");
    refresh(&mut g);
    assert_eq!(g.s.intrinsic_mana(&g.t, mimic), 0);
    let arbor = put(&mut g, "Test Arbor");
    refresh(&mut g);
    let green = g.s.intrinsic_mana(&g.t, arbor);
    assert_ne!(green, 0);
    assert_eq!(g.s.intrinsic_mana(&g.t, mimic), green);
    g.s.move_object(&mut Sink::off(), arbor, Zone::Exile, Place::Top)
        .unwrap();
    refresh(&mut g);
    assert_eq!(g.s.intrinsic_mana(&g.t, mimic), 0);
}

fn choose_on_entry(g: &mut Game, choice: Opt) -> Slot {
    let slot = g.give(g.me, "Test Chooser", Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::ChooseUpTo);
    g.pick(choice);
    refresh(g);
    slot
}

#[test]
fn declining_leaves_the_only_donor_unlocked() {
    let mut g = game();
    let donor = put(&mut g, "Test Donor");
    let chooser = choose_on_entry(&mut g, Opt::Done);
    assert!(lent(&g, chooser).is_empty());
    assert!(offers(&mut g, donor, ObjectAbility::own(0)));
}

#[test]
fn only_the_chosen_object_lends_and_only_its_nonloyalty_ability() {
    let mut g = game();
    let donor = put(&mut g, "Test Donor");
    let other = put(&mut g, "Test Donor");
    let chooser = choose_on_entry(&mut g, Opt::Object(donor));
    assert_eq!(lenders(&g, chooser), ["Test Donor"]);
    let borrowed = lent_by(&g, chooser, "Test Donor");
    assert_eq!(
        g.s.lent_spending(&g.t, borrowed),
        Some(LentSpending::AnyMana)
    );
    assert_eq!(g.s.lent_spending(&g.t, ObjectAbility::own(3)), None);
    assert!(!offers(&mut g, donor, ObjectAbility::own(0)));
    assert!(offers(&mut g, other, ObjectAbility::own(0)));
    assert!(offers(&mut g, chooser, borrowed));

    for zone in [Zone::Exile, Zone::Battlefield] {
        g.s.move_object(&mut Sink::off(), donor, zone, Place::Top)
            .unwrap();
        refresh(&mut g);
        assert!(lent(&g, chooser).is_empty());
    }
    assert!(offers(&mut g, donor, ObjectAbility::own(0)));
}

#[test]
fn only_the_borrower_can_tap_for_mana() {
    let mut g = game();
    let rock = put(&mut g, ROCK.name);
    let spell = g.give(g.me, ONE.name, Zone::Hand);
    assert!(g.offers_cast(spell));
    let chooser = choose_on_entry(&mut g, Opt::Object(rock));
    // The original is locked and the borrower is summoning sick.
    assert!(!g.offers_cast(spell));
    g.s.board().set_sick(chooser, false);
    assert!(g.offers_cast(spell));
}

/// Has `chooser` have chosen `donor` as it entered.
fn choose(g: &mut Game, chooser: Slot, donor: Slot) {
    use vellum_kernel::memos::{LinkKind, Memo};
    let link = Memo::linked(LinkKind::ChosenAsEntered, g.s.object_ref(chooser));
    g.s.remember(donor, link).unwrap();
}

/// Two that chose each other form a loop (see CR 613.8b): the earlier has the later's own
/// ability, and the later has the earlier's and, since the earlier has it, its own again.
#[test]
fn mutual_choices_apply_in_timestamp_order() {
    let mut g = game();
    let first = put(&mut g, CHOOSER.name);
    let second = put(&mut g, CHOOSER.name);
    choose(&mut g, first, second);
    choose(&mut g, second, first);
    refresh(&mut g);
    assert_eq!(lenders(&g, first), [CHOOSER.name]);
    assert_eq!(lenders(&g, second), [CHOOSER.name; 2]);
    for slot in [first, second] {
        assert!(!offers(&mut g, slot, ObjectAbility::own(3)));
    }
}

/// An effect that lends what another effect lends depends on it and applies after it, whichever
/// has the earlier timestamp (see CR 613.8a): a chooser that chose a chooser that chose an
/// artifact has the artifact's mana ability, until the artifact leaves.
#[test]
fn a_chain_of_choices_passes_a_mana_ability_on() {
    for donor_side_is_earlier in [true, false] {
        let mut g = game();
        let rock = put(&mut g, ROCK.name);
        let spell = g.give(g.me, ONE.name, Zone::Hand);
        let (a, b) = (put(&mut g, CHOOSER.name), put(&mut g, CHOOSER.name));
        let (middle, last) = if donor_side_is_earlier {
            (a, b)
        } else {
            (b, a)
        };
        choose(&mut g, middle, rock);
        choose(&mut g, last, middle);
        refresh(&mut g);
        assert_eq!(lenders(&g, middle), [ROCK.name]);
        assert_eq!(lenders(&g, last), [CHOOSER.name, ROCK.name]);
        assert_eq!(
            g.s.lent_spending(&g.t, lent_by(&g, last, ROCK.name)),
            Some(LentSpending::AnyMana)
        );
        // The artifact and the middle one were chosen, so only the last can make mana.
        assert!(g.offers_cast(spell));
        g.s.board().set_tapped(last, true);
        assert!(!g.offers_cast(spell));
        g.s.board().set_tapped(last, false);

        g.s.move_object(&mut Sink::off(), rock, Zone::Exile, Place::Top)
            .unwrap();
        refresh(&mut g);
        assert!(lent(&g, middle).is_empty());
        assert_eq!(lenders(&g, last), [CHOOSER.name]);
        assert!(!g.offers_cast(spell));
    }
}

/// The mana ability that a basic land type gives (see CR 305.6) passes along a chain as well.
#[test]
fn a_chain_passes_on_the_mana_ability_of_a_basic_land_type() {
    for donor_side_is_earlier in [true, false] {
        let mut g = game();
        let arbor = put(&mut g, "Test Arbor");
        let (a, b) = (put(&mut g, CHOOSER.name), put(&mut g, CHOOSER.name));
        let (middle, last) = if donor_side_is_earlier {
            (a, b)
        } else {
            (b, a)
        };
        choose(&mut g, middle, arbor);
        choose(&mut g, last, middle);
        refresh(&mut g);
        let green = g.s.intrinsic_mana(&g.t, arbor);
        assert_ne!(green, 0);
        assert_eq!(g.s.intrinsic_mana(&g.t, middle), green);
        assert_eq!(g.s.intrinsic_mana(&g.t, last), green);
    }
}
