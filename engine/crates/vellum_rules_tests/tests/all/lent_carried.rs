//! Activated abilities lent by the card a delayed ability triggered on the casting of
//! ([`LentFrom::Carried`]): "You may cast target creature card in a graveyard this turn. When you
//! cast it this turn, this creature gains all activated abilities of that card until end of turn."
//! The effect keeps the card, so the abilities stay wherever the spell or its permanent goes.

use vellum_card::effect::build::{
    counter, delay_with, gain_life, modify, permit_cast, sequence, target, this, you,
};
use vellum_card::prelude::{
    Ability, CardDef, CastTerms, Cost, Duration, Face, Filter, Governed, ManaCost, Players,
    RuleChange, TargetKind, TargetSpec, Trigger, Types, When, card,
};
use vellum_card::{
    LayerSpec, Lends, Lent, LentFrom, ManaColor, ManaSet, Modification, ObjectAbility, Objects,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, reference};

const fn creature(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(abilities)
}

/// "{0}: You may cast target creature card in a graveyard this turn. When you cast it this turn,
/// this creature gains all activated abilities of that card until end of turn."
static LICH: CardDef = card(
    "Test Lich",
    &[creature(&[
        Ability::activated(Cost::NONE)
            .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
            .effect(&sequence(&[
                permit_cast(you(), target(), Duration::EndOfTurn, CastTerms::PLAIN),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::CASTS_IT_THIS_TURN).effect(&modify(
            this(),
            &[Modification::Lend(&Lent {
                from: LentFrom::Carried,
                which: Lends::Activated,
            })],
            Duration::EndOfTurn,
        )),
    ])],
);

/// "{0}: You gain 2 life. Activate only once each turn." and "{T}: Add {G}."
static DONOR: CardDef = card(
    "Test Donor",
    &[creature(&[
        Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 2))
            .once_each_turn(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])],
);

/// "{0}: You gain 7 life." and "This creature has all activated abilities of all creature cards in
/// all graveyards."
static OOZE: CardDef = card(
    "Test Ooze",
    &[creature(&[
        Ability::activated(Cost::NONE).effect(&gain_life(you(), 7)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Lend(&Lent {
                from: LentFrom::Graveyards(Filter::Types(Types::CREATURE)),
                which: Lends::Activated,
            })],
        }),
    ])],
);

/// A land creature with "{0}: You gain 2 life."
static ARBOR: CardDef = card(
    "Test Arbor",
    &[
        creature(&[Ability::activated(Cost::NONE).effect(&gain_life(you(), 2))])
            .types(Types::LAND.union(Types::CREATURE)),
    ],
);

/// "You may play lands from your graveyard."
static CRUCIBLE: CardDef = card(
    "Test Crucible",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        })])],
);

/// "Counter target spell."
static COUNTER: CardDef = card(
    "Test Counter",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))])],
);

/// "Creatures lose all abilities except mana abilities."
static DULL: CardDef = card(
    "Test Dull",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::LoseNonManaAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &LICH, &DONOR, &OOZE, &ARBOR, &CRUCIBLE, &COUNTER, &DULL,
]);

const DECK: &Decklist = &[
    (24, "Test Land"),
    (4, "Test Lich"),
    (3, "Test Donor"),
    (2, "Test Ooze"),
    (2, "Test Arbor"),
    (1, "Test Crucible"),
    (2, "Test Counter"),
    (2, "Test Dull"),
];

const FIRST: ObjectAbility = ObjectAbility::Lent(0, 0);

fn refresh(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    g.s.check_invariants(&g.t).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
}

fn lent(g: &mut Game, slot: Slot) -> Vec<ObjectAbility> {
    refresh(g);
    g.s.abilities(&g.t, slot)
        .map(|(ability, _)| ability)
        .filter(|ability| matches!(ability, ObjectAbility::Lent(..)))
        .collect()
}

fn offers(g: &mut Game, slot: Slot, ability: ObjectAbility) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, Opt::Activate { slot, ability }).is_some()
}

/// Activates the ability of `lich` with `card` as its target, and resolves it.
fn target_with(g: &mut Game, lich: Slot, card: Slot) {
    g.pick(Opt::Activate {
        slot: lich,
        ability: ObjectAbility::own(0),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(card);
    }
    g.pass_both();
}

/// A game with a Lich and a card `name` in the opponent's graveyard that its ability has targeted.
fn targeted(name: &str) -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let lich = g.give(g.me, LICH.name, Zone::Battlefield);
    let card = g.give(g.them, name, Zone::Graveyard);
    refresh(&mut g);
    target_with(&mut g, lich, card);
    (g, lich, card)
}

fn life(g: &Game) -> i64 {
    g.s.player(g.me).life().into()
}

/// The ability triggers on the cast and resolves before the spell. What it lends stays as the
/// spell resolves and as the creature leaves the battlefield, until the turn ends.
#[test]
fn the_abilities_last_until_end_of_turn_though_the_card_leaves() {
    let (mut g, lich, donor) = targeted(DONOR.name);
    assert!(lent(&mut g, lich).is_empty(), "the card is not cast yet");
    g.pick(cast(donor));
    assert_eq!(g.s.stack().len(), 2);
    assert!(lent(&mut g, lich).is_empty());
    g.pass_both();
    assert_eq!(g.s.stack().len(), 1, "the creature is still a spell");
    let both = [FIRST, ObjectAbility::Lent(0, 1)];
    assert_eq!(lent(&mut g, lich), both);

    let before = life(&g);
    g.pick(Opt::Activate {
        slot: lich,
        ability: FIRST,
    });
    g.pass_both();
    assert_eq!(life(&g), before + 2);
    assert!(!offers(&mut g, lich, FIRST), "only once each turn");

    g.pass_both();
    assert_eq!(g.s.object(donor).zone(), Zone::Battlefield);
    assert_eq!(lent(&mut g, lich), both);
    g.s.move_object(&mut Sink::off(), donor, Zone::Exile, Place::Top)
        .unwrap();
    assert_eq!(lent(&mut g, lich), both);
    assert!(!offers(&mut g, lich, FIRST), "the use is remembered");

    let turn = g.s.turn().active();
    while g.s.turn().active() == turn {
        g.decide();
        g.choose(Choice(0));
    }
    assert!(lent(&mut g, lich).is_empty());
}

/// The spell is countered and its card hidden in a library before the ability resolves, so its
/// slot no longer says which card it was.
#[test]
fn a_spell_that_left_the_stack_first_still_lends() {
    let (mut g, lich, donor) = targeted(DONOR.name);
    let counter = g.give(g.me, COUNTER.name, Zone::Hand);
    g.pick(cast(donor));
    g.pick(cast(counter));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(donor);
    }
    g.pass_both();
    assert_eq!(g.s.object(donor).zone(), Zone::Graveyard);
    g.s.move_object(&mut Sink::off(), donor, Zone::Library, Place::Bottom)
        .unwrap();
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(lent(&mut g, lich).len(), 2);
    let (card, ..) = g.s.lent_ability(&g.t, lich, FIRST).unwrap();
    assert_eq!(g.t.def(card).name, DONOR.name);
}

/// Two abilities that carry one card each lend its abilities, and "only once each turn" limits
/// each of them apart.
#[test]
fn two_effects_lend_one_card_twice() {
    let (mut g, lich, donor) = targeted(DONOR.name);
    target_with(&mut g, lich, donor);
    g.pick(cast(donor));
    assert_eq!(g.s.stack().len(), 3);
    g.pass_both();
    g.pass_both();
    assert_eq!(lent(&mut g, lich).len(), 4);
    let second = ObjectAbility::Lent(1, 0);
    g.pick(Opt::Activate {
        slot: lich,
        ability: FIRST,
    });
    g.pass_both();
    assert!(!offers(&mut g, lich, FIRST));
    assert!(offers(&mut g, lich, second));
    g.pick(Opt::Activate {
        slot: lich,
        ability: second,
    });
    assert!(!offers(&mut g, lich, second));
}

/// Each Lich gains the abilities only of the card its own ability carries.
#[test]
fn another_lich_gains_nothing() {
    let (mut g, lich, donor) = targeted(DONOR.name);
    let other = g.give(g.me, LICH.name, Zone::Battlefield);
    g.pick(cast(donor));
    g.pass_both();
    assert_eq!(lent(&mut g, lich).len(), 2);
    assert!(lent(&mut g, other).is_empty());
}

/// A Lich that left and returned before the ability resolves is a new object (see CR 400.7).
#[test]
fn a_lich_that_left_gains_nothing() {
    let (mut g, lich, donor) = targeted(DONOR.name);
    g.pick(cast(donor));
    for zone in [Zone::Exile, Zone::Battlefield] {
        g.s.move_object(&mut Sink::off(), lich, zone, Place::Top)
            .unwrap();
    }
    g.pass_both();
    assert!(lent(&mut g, lich).is_empty());
}

/// The card lent may itself lend from graveyards. The two effects are told apart, though both name
/// that card's first lending part, whichever of them the index reads first.
#[test]
fn a_card_that_lends_from_graveyards_is_lent_itself() {
    let (mut g, lich, ooze) = targeted(OOZE.name);
    g.give(g.me, DONOR.name, Zone::Graveyard);
    let first = g.give(g.me, OOZE.name, Zone::Battlefield);
    refresh(&mut g);
    g.pick(cast(ooze));
    g.pass_both();
    let rows = lent(&mut g, lich);
    assert_eq!(rows.len(), 1);
    let before = life(&g);
    g.pick(Opt::Activate {
        slot: lich,
        ability: rows[0],
    });
    g.pass_both();
    assert_eq!(life(&g), before + 7);
    assert_eq!(lent(&mut g, first).len(), 2, "the Donor's two abilities");
}

/// "Lose all abilities except mana abilities", which applies after the loan, leaves the mana
/// ability that was lent (see CR 613.7).
#[test]
fn losing_other_abilities_keeps_a_lent_mana_ability() {
    let (mut g, lich, donor) = targeted(DONOR.name);
    g.pick(cast(donor));
    g.pass_both();
    g.give(g.me, DULL.name, Zone::Battlefield);
    refresh(&mut g);
    let kept: Vec<_> = lent(&mut g, lich);
    assert_eq!(kept.len(), 1);
    let (.., ability) = g.s.lent_ability(&g.t, lich, kept[0]).unwrap();
    assert_eq!(ability.kind(), vellum_card::AbilityKind::Mana);
}

/// A creature card that is a land can be played from the graveyard with another permission, and
/// that is no cast.
#[test]
fn a_land_played_is_not_cast() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let lich = g.give(g.me, LICH.name, Zone::Battlefield);
    g.give(g.me, CRUCIBLE.name, Zone::Battlefield);
    let arbor = g.give(g.me, ARBOR.name, Zone::Graveyard);
    refresh(&mut g);
    target_with(&mut g, lich, arbor);
    g.pick(Opt::PlayLand(arbor));
    assert_eq!(g.s.object(arbor).zone(), Zone::Battlefield);
    assert!(g.s.stack().is_empty());
    assert!(lent(&mut g, lich).is_empty());
}
