//! "The next time you cast an instant or sorcery spell from your hand this turn, put that card into
//! your hand instead of into your graveyard as it resolves", with test-only cards: which cast it
//! waits for, what ends it, and what else may say where the spell goes.

use vellum_card::definition::{Shape, card, card_with_shape};
use vellum_card::effect::build::{counter, destroy, exile, gain_life, sequence, target, you};
use vellum_card::prelude::{Cost, Effect, KeywordEffect, Objects, Players, Replacement};
use vellum_card::{Malformed, Zone as CardZone};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, ManaCost, ObjectAbility, Purpose,
    TargetKind, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const NOTHING: Face = Face::EMPTY.cost(ManaCost::NONE);
const SPELLS: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

const fn promise(player: Players) -> KeywordEffect {
    KeywordEffect::NextResolveToHand {
        player,
        spells: SPELLS,
        from: CardZone::Hand,
    }
}
static YOURS: KeywordEffect = promise(Players::You);
static EACH: KeywordEffect = promise(Players::EachPlayer);

/// "{0}: The next time you cast an instant or sorcery spell from your hand this turn, put that card
/// into your hand instead of into your graveyard as it resolves."
static MASTER: CardDef = card(
    "Test Master",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Keyword(&YOURS))])],
);
/// The same for each player.
static SHARED: CardDef = card(
    "Test Shared Master",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Keyword(&EACH))])],
);
/// "If a card would be put into a graveyard from anywhere, exile it instead."
static EXILER: CardDef = card(
    "Test Exiler",
    &[NOTHING
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            CardZone::Graveyard,
            CardZone::Exile,
        ))])],
);

const GAIN: Ability = Ability::spell().effect(&gain_life(Players::You, 1));

/// "You gain 1 life."
static PLAIN: CardDef = card(
    "Test Plain",
    &[NOTHING
        .types(Types::INSTANT)
        .abilities(&[GAIN])
        .casting(&[CastingOption::Flashback {
            cost: ManaCost::NONE,
            parts: &[],
        }])],
);
/// "You gain 1 life. Exile this spell."
static SELF_EXILE: CardDef = card(
    "Test Self Exile",
    &[NOTHING.types(Types::SORCERY).abilities(&[
        Ability::spell().effect(&sequence(&[gain_life(you(), 1), exile(Objects::This)]))
    ])],
);
/// "You gain 1 life. Rebound."
static REBOUND: CardDef = card(
    "Test Rebound",
    &[NOTHING
        .types(Types::SORCERY)
        .abilities(&[GAIN, Ability::rebound()])],
);
/// "You gain 1 life. Buyback {0}"
static BUYBACK: CardDef = card(
    "Test Buyback",
    &[Face {
        casting: &[CastingOption::Buyback(ManaCost::NONE)],
        ..NOTHING.types(Types::SORCERY).abilities(&[GAIN])
    }],
);
/// "Counter target spell."
static COUNTER: CardDef = card(
    "Test Counter",
    &[NOTHING.types(Types::INSTANT).abilities(&[Ability::spell()
        .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
        .effect(&counter(target()))])],
);
/// "Destroy target artifact."
static SHATTER: CardDef = card(
    "Test Shatter",
    &[NOTHING.types(Types::INSTANT).abilities(&[Ability::spell()
        .targeting(&[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))])
        .effect(&destroy(target()))])],
);
/// A creature with an Adventure that has its controller gain 1 life.
static ADVENTURE: CardDef = card_with_shape(
    "Test Adventurer",
    Shape::Adventure,
    &[
        Face {
            power: Some(2),
            toughness: Some(2),
            ..NOTHING
                .types(Types::CREATURE)
                .for_shape(Shape::Adventure, FaceIx::FRONT)
        },
        NOTHING
            .named("Test Errand")
            .types(Types::SORCERY)
            .abilities(&[GAIN])
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);

/// "The next instant or sorcery spell you cast this turn can't be countered."
static SHIELD: CardDef = card(
    "Test Shield",
    &[NOTHING
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::Keyword(
            &KeywordEffect::NextSpellOfKindCantBeCountered {
                player: Players::You,
                spells: SPELLS,
            },
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &MASTER,
    &SHARED,
    &EXILER,
    &PLAIN,
    &SELF_EXILE,
    &REBOUND,
    &BUYBACK,
    &COUNTER,
    &SHIELD,
    &SHATTER,
    &ADVENTURE,
]);
const DECK: &Decklist = &[
    (18, "Test Land"),
    (1, "Test Shield"),
    (2, "Test Master"),
    (1, "Test Shared Master"),
    (1, "Test Exiler"),
    (3, "Test Plain"),
    (1, "Test Self Exile"),
    (1, "Test Rebound"),
    (1, "Test Buyback"),
    (2, "Test Counter"),
    (2, "Test Shatter"),
    (1, "Test Adventurer"),
];

/// A game whose starting player has `permanent`, activated `times` times and resolved.
fn promised(permanent: &str, times: usize) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let master = g.give(g.me, permanent, Zone::Battlefield);
    for _ in 0..times {
        activate(&mut g, master);
    }
    (g, master)
}

fn activate(g: &mut Game, master: Slot) {
    g.pick(Opt::Activate {
        slot: master,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
}

fn with_costs(slot: Slot, face: FaceIx, costs: Castings) -> Opt {
    Opt::Cast { slot, face, costs }
}

/// Casts the card in `slot` for nothing and lets it resolve.
fn resolve(g: &mut Game, slot: Slot) {
    g.pick(cast(slot));
    g.pass_both();
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

fn waiting(g: &Game) -> usize {
    g.s.lasting_replacements().count()
}

#[test]
fn only_the_next_spell_goes_to_the_hand_and_once() {
    let (mut g, _) = promised(MASTER.name, 1);
    let card = g.give(g.me, PLAIN.name, Zone::Hand);
    assert_eq!(waiting(&g), 1);
    resolve(&mut g, card);
    assert_eq!(zone(&g, card), Zone::Hand);
    assert_eq!(waiting(&g), 0);
    resolve(&mut g, card);
    assert_eq!(zone(&g, card), Zone::Graveyard);
}

/// Each activation is about the next cast, so one spell uses up both. Cast again, the card is a new
/// object that neither is about (see CR 400.7), though `XMage` and Forge return it a second time.
#[test]
fn two_activations_wait_for_the_same_spell() {
    let (mut g, _) = promised(MASTER.name, 2);
    let card = g.give(g.me, PLAIN.name, Zone::Hand);
    assert_eq!(waiting(&g), 2);
    resolve(&mut g, card);
    assert_eq!((zone(&g, card), waiting(&g)), (Zone::Hand, 0));
    resolve(&mut g, card);
    assert_eq!(zone(&g, card), Zone::Graveyard);
}

/// A second activation, made while the first spell is on the stack, is about the one after it.
#[test]
fn an_activation_after_the_cast_waits_for_a_later_spell() {
    let (mut g, master) = promised(MASTER.name, 1);
    let first = g.give(g.me, PLAIN.name, Zone::Hand);
    // Of two cards that are the same, a decision offers one.
    let second = g.give(g.me, BUYBACK.name, Zone::Hand);
    g.pick(cast(first));
    activate(&mut g, master);
    assert_eq!(waiting(&g), 1);
    g.pass_both();
    assert_eq!((zone(&g, first), waiting(&g)), (Zone::Hand, 1));
    resolve(&mut g, second);
    assert_eq!((zone(&g, second), waiting(&g)), (Zone::Hand, 0));
}

#[test]
fn a_spell_cast_from_a_graveyard_and_a_creature_spell_are_not_waited_for() {
    let (mut g, _) = promised(MASTER.name, 1);
    let flashed = g.give(g.me, PLAIN.name, Zone::Graveyard);
    g.pick(with_costs(flashed, FaceIx::FRONT, Castings::only(0)));
    g.pass_both();
    assert_eq!((zone(&g, flashed), waiting(&g)), (Zone::Exile, 1));
    let creature = g.give(g.me, ADVENTURE.name, Zone::Hand);
    resolve(&mut g, creature);
    assert_eq!((zone(&g, creature), waiting(&g)), (Zone::Battlefield, 1));
    let card = g.give(g.me, PLAIN.name, Zone::Hand);
    resolve(&mut g, card);
    assert_eq!((zone(&g, card), waiting(&g)), (Zone::Hand, 0));
}

/// The effect is on the spell from its cast, whatever becomes of what granted it.
#[test]
fn it_survives_the_permanent_that_granted_it() {
    for before_the_cast in [true, false] {
        let (mut g, master) = promised(MASTER.name, 1);
        let card = g.give(g.me, PLAIN.name, Zone::Hand);
        if !before_the_cast {
            g.pick(cast(card));
        }
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            master,
            Zone::Exile,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
        if before_the_cast {
            g.pick(cast(card));
        }
        g.pass_both();
        assert_eq!(zone(&g, card), Zone::Hand);
    }
}

/// Another player's spell is not "you cast", and an effect for each player waits for each one's.
#[test]
fn each_caster_has_their_own_next_spell() {
    let (mut g, _) = promised(MASTER.name, 1);
    let theirs = g.give(g.them, PLAIN.name, Zone::Hand);
    g.main(g.them);
    resolve(&mut g, theirs);
    assert_eq!((zone(&g, theirs), waiting(&g)), (Zone::Graveyard, 1));

    let (mut g, _) = promised(SHARED.name, 1);
    assert_eq!(waiting(&g), 2);
    for (left, player) in [(1, g.them), (0, g.me)] {
        let card = g.give(player, PLAIN.name, Zone::Hand);
        g.main(player);
        resolve(&mut g, card);
        assert_eq!((zone(&g, card), waiting(&g)), (Zone::Hand, left));
    }
}

/// Casts `name`, aimed at the first object offered, and answers with `response` aimed at
/// `at_spell`: the spell or, if it is false, the artifact the spell targets.
fn answered(name: &str, response: &str, at_spell: bool) -> (Game, Slot) {
    let (mut g, _) = promised(MASTER.name, 1);
    let artifact = g.give(g.them, MASTER.name, Zone::Battlefield);
    let card = g.give(g.me, name, Zone::Hand);
    let answer = g.give(g.them, response, Zone::Hand);
    g.pick(cast(card));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(artifact);
    }
    assert_eq!(waiting(&g), 0, "the cast uses it up");
    g.s.board().set_priority(g.them);
    g.pick(cast(answer));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(if at_spell { card } else { artifact });
    }
    g.pass_both();
    (g, card)
}

/// It is only about the spell resolving: "as it resolves".
#[test]
fn a_countered_spell_and_one_with_no_legal_target_go_to_the_graveyard() {
    let (g, card) = answered(PLAIN.name, COUNTER.name, true);
    assert_eq!((zone(&g, card), waiting(&g)), (Zone::Graveyard, 0));

    // CR 608.2b: "the spell or ability doesn't resolve", so it is put into the graveyard.
    let (mut g, card) = answered(SHATTER.name, SHATTER.name, false);
    assert_eq!(zone(&g, card), Zone::Stack);
    g.pass_both();
    assert_eq!((zone(&g, card), waiting(&g)), (Zone::Graveyard, 0));
}

#[test]
fn a_spell_that_exiles_itself_stays_exiled() {
    let (mut g, _) = promised(MASTER.name, 1);
    let card = g.give(g.me, SELF_EXILE.name, Zone::Hand);
    resolve(&mut g, card);
    assert_eq!(zone(&g, card), Zone::Exile);
}

/// CR 616.1: the spell's controller chooses which of two replacements says where it goes.
#[test]
fn the_controller_chooses_between_the_hand_and_another_replacement() {
    let cases = [
        (REBOUND.name, FaceIx::FRONT, false),
        (ADVENTURE.name, FaceIx::BACK, false),
        (PLAIN.name, FaceIx::FRONT, true),
    ];
    for (name, face, exiler) in cases {
        for hand in [false, true] {
            let (mut g, master) = promised(MASTER.name, 1);
            if exiler {
                g.give(g.me, EXILER.name, Zone::Battlefield);
            }
            let card = g.give(g.me, name, Zone::Hand);
            g.pick(with_costs(card, face, Castings::NONE));
            g.pass_both();
            let d = g.decide();
            assert_eq!(d.prompt.purpose, Purpose::Replace, "{name}: {d:?}");
            assert_eq!((d.player, d.len()), (g.me, 2));
            let shown = if hand { master } else { card };
            let choice = object_index(&d, shown)
                .or_else(|| index_of(&d, Opt::Object(shown)))
                .unwrap();
            g.choose(choice);
            let expected = if hand { Zone::Hand } else { Zone::Exile };
            assert_eq!(zone(&g, card), expected, "{name}");
        }
    }
}

/// A paid buyback cost puts the spell into the same hand, so nothing is asked.
#[test]
fn buyback_and_the_effect_agree() {
    let (mut g, _) = promised(MASTER.name, 1);
    let card = g.give(g.me, BUYBACK.name, Zone::Hand);
    g.pick(with_costs(card, FaceIx::FRONT, Castings::only(0)));
    g.pass_both();
    assert_eq!((zone(&g, card), waiting(&g)), (Zone::Hand, 0));
}

#[test]
fn it_ends_with_the_turn() {
    let (mut g, _) = promised(MASTER.name, 1);
    let me: Seat = g.me;
    g.at(me, TurnStep::End);
    for _ in 0..20 {
        if waiting(&g) == 0 {
            break;
        }
        let d = g.current();
        let last = Choice(0);
        assert!(!d.is_empty());
        g.choose(last);
    }
    assert_eq!(waiting(&g), 0);
}

/// The definition check refuses an effect that could not tell which cast it waits for.
#[test]
fn the_check_refuses_a_zone_nothing_is_cast_from() {
    for zone in [CardZone::Battlefield, CardZone::Stack] {
        let effect = KeywordEffect::NextResolveToHand {
            player: Players::You,
            spells: SPELLS,
            from: zone,
        };
        assert!(matches!(effect.check(), Err(Malformed::NotYet(_))));
    }
    assert!(YOURS.check().is_ok());
}

/// "The next instant or sorcery spell you cast this turn can't be countered" waits past a creature
/// spell, stays with the spell that takes it, and leaves the one after it alone.
#[test]
fn the_next_spell_of_the_kind_alone_cannot_be_countered() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shield = g.give(g.me, SHIELD.name, Zone::Hand);
    resolve(&mut g, shield);
    assert_eq!(waiting(&g), 1);
    let creature = g.give(g.me, ADVENTURE.name, Zone::Hand);
    resolve(&mut g, creature);
    assert_eq!((zone(&g, creature), waiting(&g)), (Zone::Battlefield, 1));
    let life = g.s.player(g.me).life();
    for (card, countered) in [(PLAIN.name, false), (SELF_EXILE.name, true)] {
        let spell = g.give(g.me, card, Zone::Hand);
        g.pick(cast(spell));
        assert_eq!(waiting(&g), 0);
        let counter = g.give(g.me, COUNTER.name, Zone::Hand);
        g.pick(cast(counter));
        g.pass_both();
        assert_eq!(zone(&g, spell) == Zone::Graveyard, countered, "{card}");
        if !countered {
            g.pass_both();
            assert_eq!(g.s.player(g.me).life(), life + 1);
        }
    }
}
