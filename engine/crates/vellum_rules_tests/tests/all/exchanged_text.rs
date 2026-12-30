//! Exchanging the text boxes of two creatures (`Effect::ExchangeRulesText`, CR 612.5): what each
//! creature has while the exchange lasts, when another copy, text change or exchange meets it, and
//! once the source is gone. The test cards have Exchange of Words' ability, activated.

use vellum_card::effect::build::{become_copy, exchange_rules_text, nth_target};
use vellum_card::{
    Ability, CardDef, Colors, Cost, Duration, Effect, Face, Filter, Keywords, LayerSpec,
    Modification, Objects, Protection, Replacement, SourceBound, Subtype, SubtypeWords, Subtypes,
    TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

const TWO: &[TargetSpec] = &[TargetSpec::creature(), TargetSpec::creature()];

const fn permanent(name: &'static str, face: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces: face,
        tokens: &[],
    }
}

const DEVICE: Face = Face {
    types: Types::ARTIFACT,
    has_mana_cost: true,
    ..Face::EMPTY
};

const BODY: Face = Face {
    types: Types::CREATURE,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "{T}: For as long as this artifact remains on the battlefield, exchange the text boxes of
/// target creature and another target creature."
static EXCHANGER: CardDef = permanent(
    "Test Exchanger",
    &[Face {
        abilities: &[Ability::activated(Cost::TAP).targeting(TWO).effect(
            &const {
                exchange_rules_text(
                    nth_target(0),
                    nth_target(1),
                    Duration::WhileSource(SourceBound::REMAINS),
                )
            },
        )],
        ..DEVICE
    }],
);

/// "{T}: Target creature becomes a copy of target creature."
static COPIER: CardDef = permanent(
    "Test Copier",
    &[Face {
        abilities: &[Ability::activated(Cost::TAP)
            .targeting(TWO)
            .effect(&const { become_copy(nth_target(0), nth_target(1), Duration::Indefinite) })],
        ..DEVICE
    }],
);

/// A 1/1 with flying and "{T}: Target creature gets +1/+1 until end of turn."
static BIRD: CardDef = permanent(
    "Test Bird",
    &[Face {
        power: Some(1),
        toughness: Some(1),
        colors: Colors::BLUE,
        keywords: Keywords::FLYING,
        abilities: &[Ability::activated(Cost::TAP)
            .targeting(&[TargetSpec::creature()])
            .effect(&Effect::Modify {
                objects: nth_target(0),
                modifications: &[Modification::ModifyPt(1, 1)],
                duration: Duration::EndOfTurn,
            })],
        ..BODY
    }],
);

/// A 4/4 with trample.
static BEAST: CardDef = permanent(
    "Test Beast",
    &[Face {
        power: Some(4),
        toughness: Some(4),
        colors: Colors::GREEN,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Beast])),
        keywords: Keywords::TRAMPLE,
        ..BODY
    }],
);

/// A 2/2 with devoid and "Protection from multicolored".
static WARD: CardDef = permanent(
    "Test Ward",
    &[Face {
        power: Some(2),
        toughness: Some(2),
        colors: Colors::RED,
        keywords: Keywords::DEVOID,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
        })],
        ..BODY
    }],
);

/// A 2/2 of two colors with no text.
static GOLD: CardDef = permanent(
    "Test Gold",
    &[Face {
        power: Some(2),
        toughness: Some(2),
        colors: Colors::WHITE.union(Colors::BLUE),
        ..BODY
    }],
);

/// A 3/3 with changeling.
static SHIFTER: CardDef = permanent(
    "Test Shifter",
    &[Face {
        power: Some(3),
        toughness: Some(3),
        subtypes: SubtypeWords::new(Subtypes::every(Types::CREATURE)),
        keywords: Keywords::CHANGELING,
        ..BODY
    }],
);

/// A 5/3 with vigilance and "As this creature enters, you may exchange its text box and another
/// creature's."
static TRADER: CardDef = permanent(
    "Test Trader",
    &[Face {
        power: Some(5),
        toughness: Some(3),
        keywords: Keywords::VIGILANCE,
        abilities: &[Ability::replacing(
            &Replacement::exchange_rules_text_as_enters(&Filter::Types(Types::CREATURE)),
        )],
        ..BODY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &EXCHANGER, &COPIER, &BIRD, &BEAST, &SHIFTER, &WARD, &GOLD, &TRADER,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (14, LAND.name),
            (3, TRADER.name),
            (3, EXCHANGER.name),
            (2, COPIER.name),
            (3, BIRD.name),
            (3, BEAST.name),
            (4, SHIFTER.name),
            (2, WARD.name),
            (2, GOLD.name),
        ],
        Profile::EXACT,
    )
}

/// Player 0 activates `source`, choosing `targets` in order, and `respond` runs before it resolves.
fn activate_with(g: &mut Game, source: Slot, targets: [Slot; 2], respond: impl FnOnce(&mut Game)) {
    let d = g.current();
    let choice = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == source)
        })
        .unwrap_or_else(|| panic!("no activation in {d:?}"));
    g.choose(choice);
    for target in targets {
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::Target);
        g.choose(object_index(&d, target).expect("the target is offered"));
    }
    respond(g);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    check(g);
}

fn activate(g: &mut Game, source: Slot, targets: [Slot; 2]) {
    activate_with(g, source, targets, |_| {});
}

fn check(g: &Game) {
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}

/// Moves the permanent in `slot` to its owner's graveyard, as a removal spell would.
fn remove(g: &mut Game, slot: Slot) {
    g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
    g.decide();
    check(g);
}

fn has(g: &Game, slot: Slot, keywords: Keywords) -> bool {
    g.s.keywords(&g.t, slot).contains(keywords)
}

/// How many abilities the object has besides keywords.
fn abilities(g: &Game, slot: Slot) -> usize {
    g.s.abilities(&g.t, slot).count()
}

fn is(g: &Game, slot: Slot, subtype: Subtype) -> bool {
    (g.s.derived(slot).subtypes).contains(g.t.subtypes(), subtype)
}

#[test]
fn an_exchange_moves_abilities_and_keywords_and_nothing_else() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let device = g.give(me, EXCHANGER.name, Zone::Battlefield);
    let bird = g.give(me, BIRD.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    g.main(me);
    activate(&mut g, device, [bird, beast]);
    assert!(has(&g, bird, Keywords::TRAMPLE) && !has(&g, bird, Keywords::FLYING));
    assert!(has(&g, beast, Keywords::FLYING) && !has(&g, beast, Keywords::TRAMPLE));
    assert_eq!((abilities(&g, bird), abilities(&g, beast)), (0, 1));
    let d = g.s.derived(beast);
    assert_eq!(
        ({ d.power }, { d.toughness }, { d.colors }),
        (4, 4, Colors::GREEN)
    );
    assert_eq!(g.s.permanent_name(&g.t, beast), BEAST.name);
    assert_eq!(g.s.controller(beast), them);
    assert!(is(&g, beast, Subtype::Beast) && !is(&g, bird, Subtype::Beast));
    remove(&mut g, device);
    assert!(has(&g, bird, Keywords::FLYING) && has(&g, beast, Keywords::TRAMPLE));
    assert_eq!((abilities(&g, bird), abilities(&g, beast)), (1, 0));
    assert!(g.s.effects().is_empty());
}

#[test]
fn one_creature_leaving_does_not_end_the_exchange_on_the_other() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let device = g.give(me, EXCHANGER.name, Zone::Battlefield);
    let bird = g.give(me, BIRD.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    g.main(me);
    activate(&mut g, device, [bird, beast]);
    remove(&mut g, bird);
    assert!(has(&g, beast, Keywords::FLYING));
    assert_eq!(
        abilities(&g, bird),
        1,
        "the card in the graveyard has its own text"
    );
    remove(&mut g, device);
    assert!(has(&g, beast, Keywords::TRAMPLE) && !has(&g, beast, Keywords::FLYING));
}

#[test]
fn nothing_is_exchanged_without_the_source_or_with_a_target_gone() {
    for leaves_first in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let device = g.give(me, EXCHANGER.name, Zone::Battlefield);
        let bird = g.give(me, BIRD.name, Zone::Battlefield);
        let beast = g.give(them, BEAST.name, Zone::Battlefield);
        g.main(me);
        let gone = if leaves_first { device } else { bird };
        activate_with(&mut g, device, [bird, beast], |g| {
            g.s.move_object(&mut Sink::off(), gone, Zone::Graveyard, Place::Top)
                .unwrap();
        });
        assert!(has(&g, beast, Keywords::TRAMPLE) && !has(&g, beast, Keywords::FLYING));
        assert!(g.s.effects().is_empty());
    }
}

/// A copy effect applies in layer 1 and the exchange in layer 3 (CR 613.1), so a creature that
/// becomes a copy keeps the text it took, and a copy of it has the text it was printed with.
#[test]
fn a_later_copy_keeps_the_exchanged_text_and_copies_the_printed_one() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let device = g.give(me, EXCHANGER.name, Zone::Battlefield);
    let copier = g.give(me, COPIER.name, Zone::Battlefield);
    let bird = g.give(me, BIRD.name, Zone::Battlefield);
    let shifter = g.give(me, SHIFTER.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    g.main(me);
    activate(&mut g, device, [bird, beast]);
    // The Beast, with the Bird's text, becomes a copy of the Bird, which has the Beast's.
    activate(&mut g, copier, [shifter, beast]);
    assert_eq!(g.s.permanent_name(&g.t, shifter), BEAST.name);
    assert!(has(&g, shifter, Keywords::TRAMPLE) && !has(&g, shifter, Keywords::FLYING));
    let second = g.give(me, COPIER.name, Zone::Battlefield);
    let other = g.give(me, SHIFTER.name, Zone::Battlefield);
    g.main(me);
    activate(&mut g, second, [beast, other]);
    assert_eq!(g.s.permanent_name(&g.t, beast), SHIFTER.name);
    assert!(has(&g, beast, Keywords::FLYING) && !has(&g, beast, Keywords::CHANGELING));
    assert_eq!(abilities(&g, beast), 1);
    remove(&mut g, device);
    assert!(has(&g, beast, Keywords::CHANGELING) && !has(&g, beast, Keywords::FLYING));
    assert_eq!(abilities(&g, beast), 0);
}

/// Each exchange moves the text a creature has as it happens, and the end of the first changes
/// nothing that the second moved.
#[test]
fn a_second_exchange_moves_the_text_the_first_gave() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = g.give(me, EXCHANGER.name, Zone::Battlefield);
    let bird = g.give(me, BIRD.name, Zone::Battlefield);
    let shifter = g.give(me, SHIFTER.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    g.main(me);
    activate(&mut g, first, [bird, beast]);
    let second = g.give(me, EXCHANGER.name, Zone::Battlefield);
    g.main(me);
    activate(&mut g, second, [beast, shifter]);
    assert!(has(&g, bird, Keywords::TRAMPLE));
    assert!(has(&g, beast, Keywords::CHANGELING) && !has(&g, beast, Keywords::FLYING));
    assert!(has(&g, shifter, Keywords::FLYING) && !has(&g, shifter, Keywords::CHANGELING));
    assert_eq!((abilities(&g, beast), abilities(&g, shifter)), (0, 1));
    remove(&mut g, first);
    assert!(
        has(&g, bird, Keywords::FLYING),
        "the Bird has its own text again"
    );
    assert!(
        has(&g, beast, Keywords::CHANGELING),
        "the later exchange still applies"
    );
    assert!(has(&g, shifter, Keywords::FLYING));
    remove(&mut g, second);
    assert!(has(&g, beast, Keywords::TRAMPLE) && has(&g, shifter, Keywords::CHANGELING));
}

/// Changeling is an ability of the rules text (CR 702.73a), so every creature type goes with it, and
/// the types in the type line stay.
#[test]
fn changeling_takes_every_creature_type_with_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let device = g.give(me, EXCHANGER.name, Zone::Battlefield);
    let shifter = g.give(me, SHIFTER.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    g.main(me);
    g.decide();
    assert!(is(&g, shifter, Subtype::Beast));
    activate(&mut g, device, [shifter, beast]);
    assert!(!is(&g, shifter, Subtype::Beast));
    assert!(is(&g, beast, Subtype::Beast) && is(&g, beast, Subtype::Goblin));
    remove(&mut g, device);
    assert!(is(&g, shifter, Subtype::Beast) && !is(&g, beast, Subtype::Goblin));
}

/// Devoid defines a color in layer 5 (CR 604.3), and a protection that no bit of the layer results
/// can say is read from the ability that gives it. Both go with the text.
#[test]
fn devoid_and_protection_go_with_the_text() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let device = g.give(me, EXCHANGER.name, Zone::Battlefield);
    let ward = g.give(me, WARD.name, Zone::Battlefield);
    let beast = g.give(me, BEAST.name, Zone::Battlefield);
    let gold = g.give(them, GOLD.name, Zone::Battlefield);
    g.main(me);
    let blocks = |g: &mut Game, attacker: Slot| {
        g.s.declare_attacker(g.s.permanent_at(attacker).unwrap(), them);
        layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
        crate::facade::combat::can_block(&g.s, &g.t, gold, attacker)
    };
    activate(&mut g, device, [ward, beast]);
    assert_eq!({ g.s.derived(ward).colors }, Colors::RED);
    assert_eq!({ g.s.derived(beast).colors }, Colors::NONE);
    assert!(blocks(&mut g, ward), "the Ward gave its protection away");
    assert!(!blocks(&mut g, beast), "the Beast has it now");
}

/// The first player casts Test Trader, which exchanges its text box with `other`'s as it enters, or
/// with none.
fn trade(g: &mut Game, other: Option<Slot>) -> Slot {
    let trader = g.give(g.me, TRADER.name, Zone::Hand);
    g.pick(cast(trader));
    g.pass_both();
    match other {
        Some(other) => g.pick(Opt::Object(other)),
        None => g.pick(Opt::Done),
    }
    g.decide();
    check(g);
    g.main(g.me);
    trader
}

/// The exchange has no duration, so each creature keeps the other's text once the other has left
/// (CR 611.2a). A second one that enters may take the text that the first one now has.
#[test]
fn an_exchange_made_as_a_creature_enters_outlasts_it() {
    let mut g = game();
    let bird = g.give(g.them, BIRD.name, Zone::Battlefield);
    g.main(g.me);
    let first = trade(&mut g, Some(bird));
    assert!(has(&g, first, Keywords::FLYING) && !has(&g, first, Keywords::VIGILANCE));
    assert!(has(&g, bird, Keywords::VIGILANCE) && !has(&g, bird, Keywords::FLYING));
    let second = trade(&mut g, Some(first));
    assert!(has(&g, second, Keywords::FLYING) && !has(&g, second, Keywords::VIGILANCE));
    assert!(has(&g, first, Keywords::VIGILANCE) && !has(&g, first, Keywords::FLYING));
    remove(&mut g, first);
    remove(&mut g, second);
    assert!(has(&g, bird, Keywords::VIGILANCE) && !has(&g, bird, Keywords::FLYING));
}

/// "You may": a player who exchanges nothing leaves both text boxes as they are, and the choice is of
/// another creature, so with no other there is none.
#[test]
fn a_creature_that_enters_need_not_exchange_its_text() {
    let mut g = game();
    let bird = g.give(g.them, BIRD.name, Zone::Battlefield);
    g.main(g.me);
    let trader = trade(&mut g, None);
    assert!(has(&g, trader, Keywords::VIGILANCE) && has(&g, bird, Keywords::FLYING));
    let mut g = game();
    let trader = g.give(g.me, TRADER.name, Zone::Hand);
    g.pick(cast(trader));
    g.pass_both();
    assert_ne!(g.current().kind, DecisionKind::ChooseObject);
    assert!(has(&g, trader, Keywords::VIGILANCE));
}
