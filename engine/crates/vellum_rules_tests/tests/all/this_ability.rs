//! "This creature loses this ability" of an ability that the creature prints, was granted, was lent
//! or has from a card under it ([CR 113.10b]): "Effects that remove an ability remove all instances
//! of it."
//!
//! [CR 113.10b]: https://yawgatog.com/resources/magic-rules/#R11310b

use vellum_card::prelude::*;
use vellum_card::{AbilityKind, CastingOption, FaceIx, Lends, Lent, LentFrom};

use super::LAND;
use super::cast::{Game, ISLAND};
use super::paid_to_end::LEECH;
use crate::facade::card::ObjectAbility;
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::reference;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Duration as Lasts;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

const fn creature(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(abilities)
}

/// "{0}: You gain 1 life.", the creature's own ability.
const OWN: Ability = Ability::activated(Cost::NONE).effect(&gain_life(you(), 1));

const EVERY_PERMANENT: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::Any,
};

static IN_GRAVEYARDS: Lent = Lent {
    from: LentFrom::Graveyards(Filter::Types(Types::CREATURE)),
    which: Lends::Activated,
};

/// "{0}: You gain 1 life." and "This creature has all activated abilities of all creature cards in
/// all graveyards."
static BORROWER: CardDef = card(
    "Test Borrower",
    &[creature(&[
        OWN,
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&IN_GRAVEYARDS)],
        }),
    ])],
);
static BEAR: CardDef = card("Test Bear", &[creature(&[OWN])]);
/// An enchantment: "All permanents have all activated abilities of all creature cards in all
/// graveyards."
static LIBRARY: CardDef = card(
    "Test Library",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: EVERY_PERMANENT,
            condition: None,
            modifications: &[Modification::Lend(&IN_GRAVEYARDS)],
        })])],
);
/// An enchantment: "All permanents have '{U}, {T}: This permanent loses this ability and becomes an
/// Aura enchantment with enchant creature. ...'"
static TEACHER: CardDef = card(
    "Test Teacher",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: EVERY_PERMANENT,
            condition: None,
            modifications: &[Modification::grant(1)],
        })])
        .grants(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                    attach(this(), target()),
                    Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                        "{U}",
                    )))),
                ])),
        ])],
);
/// A creature with mutate, so that permanents of the game can merge, and an ability of its own.
static MUTANT: CardDef = card(
    "Test Mutant",
    &[creature(&[
        OWN,
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{1}"), 1)])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &ISLAND, &LEECH, &BORROWER, &BEAR, &LIBRARY, &TEACHER, &MUTANT,
]);

/// The place of the Leech's ability, and of [`OWN`], on its face.
const FIRST: ObjectAbility = ObjectAbility::own(0);

fn game() -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (20, LAND.name),
            (8, ISLAND.name),
            (3, LEECH.name),
            (2, BORROWER.name),
            (4, BEAR.name),
            (1, LIBRARY.name),
            (1, TEACHER.name),
            (1, MUTANT.name),
        ],
        Profile::EXACT,
    );
    for _ in 0..4 {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    g
}

/// The activated abilities that the permanent in `slot` has, checked against the reference.
fn has(g: &mut Game, slot: Slot) -> Vec<ObjectAbility> {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    let found: Vec<_> = (g.s.abilities(&g.t, slot))
        .filter(|(_, a)| a.kind() == AbilityKind::Activated)
        .map(|(ability, _)| ability)
        .collect();
    for &ability in &found {
        assert!(g.s.has(&g.t, slot, ability));
    }
    found
}

/// Activates `ability` of the permanent in `slot`, so that it becomes an Aura on `host`.
fn becomes_aura(g: &mut Game, slot: Slot, ability: ObjectAbility, host: Slot) {
    g.pick(Opt::Activate { slot, ability });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(host);
    }
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(slot).attached_to(), Some(host));
}

/// Pays to end the effect of [`becomes_aura`].
fn pay(g: &mut Game) {
    g.s.board().set_priority(g.me);
    let d = g.current();
    let end = (0..d.len())
        .filter_map(|i| d.candidates.option(crate::facade::Choice::at(i)))
        .find(|o| matches!(o, Opt::EndEffect(_)))
        .expect("the payment is offered");
    g.pick(end);
    g.decide();
}

/// The borrower once lost its own ability and kept the borrowed one, which it could activate again.
#[test]
fn a_borrower_loses_the_borrowed_ability_until_the_effect_ends() {
    let mut g = game();
    let host = g.give(g.them, BEAR.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, LIBRARY.name, Zone::Battlefield);
    g.give(g.me, LEECH.name, Zone::Graveyard);
    let lent = ObjectAbility::Lent(0, 0);
    assert_eq!(has(&mut g, bear), [FIRST, lent]);
    becomes_aura(&mut g, bear, lent, host);
    assert_eq!(has(&mut g, bear), [FIRST]);
    assert!(!g.s.has(&g.t, bear, lent));
    assert!(g.s.lent_ability(&g.t, bear, lent).is_none());
    g.s.board().set_tapped(bear, false);
    pay(&mut g);
    assert_eq!(has(&mut g, bear), [FIRST, lent]);
}

/// A creature that lends itself the ability keeps its own too, and has the borrowed one again at
/// once. It gets a new timestamp as it becomes attached ([CR 613.7e]), and its static ability with
/// it (see CR 613.7a), so what lends the ability is later than what took it ([CR 113.10c]): "If two
/// or more effects add and remove the same ability, in general the most recent one prevails."
///
/// [CR 613.7e]: https://yawgatog.com/resources/magic-rules/#R6137e
/// [CR 113.10c]: https://yawgatog.com/resources/magic-rules/#R11310c
#[test]
fn a_creature_that_lends_itself_the_ability_has_it_again_once_attached() {
    let mut g = game();
    let host = g.give(g.them, BEAR.name, Zone::Battlefield);
    let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
    g.give(g.me, LEECH.name, Zone::Graveyard);
    let [own, lent] = has(&mut g, borrower)[..] else {
        panic!("its own ability and the borrowed one");
    };
    becomes_aura(&mut g, borrower, lent, host);
    let [kept, again] = has(&mut g, borrower)[..] else {
        panic!("both abilities");
    };
    assert_eq!(kept, own);
    let (card, ..) = g.s.lent_ability(&g.t, borrower, again).unwrap();
    assert_eq!(g.t.def(card).name, LEECH.name);
}

/// Two cards of one name lend two instances of the ability, and a card of another name another.
#[test]
fn every_instance_is_lost_and_other_loans_stay() {
    let mut g = game();
    let host = g.give(g.them, BEAR.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, LIBRARY.name, Zone::Battlefield);
    g.give(g.me, LEECH.name, Zone::Graveyard);
    g.give(g.me, LEECH.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Graveyard);
    let lends = |g: &Game, ability, name| {
        (g.s.lent_ability(&g.t, bear, ability)).is_some_and(|(card, ..)| g.t.def(card).name == name)
    };
    let before = has(&mut g, bear);
    let leeches: Vec<_> = (before.iter().copied())
        .filter(|&ability| lends(&g, ability, LEECH.name))
        .collect();
    assert_eq!((before.len(), leeches.len()), (4, 2));
    becomes_aura(&mut g, bear, leeches[0], host);
    let after = has(&mut g, bear);
    assert_eq!(after.len(), 2);
    assert!(lends(&g, after[1], BEAR.name));
    // The ability that stays has the number it had.
    assert!(before.contains(&after[1]));
}

/// One effect lends the ability to every permanent, and only the one that says so loses it.
#[test]
fn the_others_that_borrow_the_ability_keep_it() {
    let mut g = game();
    let host = g.give(g.them, BEAR.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let other = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, LIBRARY.name, Zone::Battlefield);
    g.give(g.me, LEECH.name, Zone::Graveyard);
    let lent = ObjectAbility::Lent(0, 0);
    assert_eq!(has(&mut g, bear), [FIRST, lent]);
    becomes_aura(&mut g, bear, lent, host);
    assert_eq!(has(&mut g, bear), [FIRST]);
    assert_eq!(has(&mut g, other), [FIRST, lent]);
    assert_eq!(has(&mut g, host), [FIRST, lent]);
}

#[test]
fn a_granted_ability_is_lost_and_the_printed_one_stays() {
    let mut g = game();
    let host = g.give(g.them, BEAR.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, TEACHER.name, Zone::Battlefield);
    let granted = ObjectAbility::Granted(0);
    assert_eq!(has(&mut g, bear), [FIRST, granted]);
    becomes_aura(&mut g, bear, granted, host);
    assert_eq!(has(&mut g, bear), [FIRST]);
    assert_eq!(has(&mut g, host), [FIRST, granted]);
    pay(&mut g);
    assert_eq!(has(&mut g, bear), [FIRST, granted]);
}

/// The effect lasts longer than the copy effect that gave the ability, and the creature's own first
/// ability stands where the Leech's stood.
#[test]
fn a_creature_that_was_a_copy_keeps_its_own_ability() {
    let mut g = game();
    let host = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = g.give(g.them, LEECH.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let (card, values) = (g.s.card_really_is(bear), g.s.copiable(leech));
    let permanent = g.s.permanent_at(bear).unwrap();
    g.s.become_copy(&g.t, card, permanent, values, Lasts::EndOfTurn)
        .unwrap();
    becomes_aura(&mut g, bear, FIRST, host);
    assert_eq!(has(&mut g, bear), []);
    g.s.board().end_effects_from(card);
    assert_eq!(has(&mut g, bear), [FIRST]);
    assert_eq!(g.s.object(bear).attached_to(), Some(host));
}

#[test]
fn a_merged_permanent_loses_the_ability_of_the_card_under_it() {
    let mut g = game();
    let host = g.give(g.them, BEAR.name, Zone::Battlefield);
    let leech = g.give(g.me, LEECH.name, Zone::Battlefield);
    let top = g.give(g.me, MUTANT.name, Zone::Hand);
    g.s.board().place(top, Zone::Stack).unwrap();
    let spell = g.s.spell(g.s.object_ref(top)).unwrap();
    let onto = g.s.permanent_at(leech).unwrap();
    g.s.merge(&mut Sink::off(), spell, FaceIx::FRONT, onto, true)
        .unwrap();
    let under = ObjectAbility::Merged(0, AbilityIx::new(0));
    assert_eq!(has(&mut g, leech), [FIRST, under]);
    becomes_aura(&mut g, leech, under, host);
    assert_eq!(has(&mut g, leech), [FIRST]);
    assert!(!g.s.has(&g.t, leech, under));
    pay(&mut g);
    assert_eq!(has(&mut g, leech), [FIRST, under]);
}
