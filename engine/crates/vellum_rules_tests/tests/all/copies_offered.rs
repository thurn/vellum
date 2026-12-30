//! "You may instead create that many tokens that are copies of equipped creature", the first time
//! each turn, and "create a token that's a copy of one of them", of what entered together from a
//! graveyard, with test-only cards.
//!
//! Implements: none. Exercises CR 603.2c, CR 608.2h and CR 614.1a.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{CardShape, FaceIx};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const CREATURE: Face = FREE.types(Types::CREATURE);
const SPELL: Face = FREE.types(Types::SORCERY);
const BURIED: Objects = cards_in(vellum_card::Zone::Graveyard, &you(), creature());
const HELD: Objects = cards_in(vellum_card::Zone::Hand, &you(), creature());

static BIG: CardDef = card("Test Big", &[CREATURE.power_toughness(6, 6)]);
static SMALL: CardDef = card("Test Small", &[CREATURE.power_toughness(1, 1)]);
/// A flip card: 2/2, and 5/5 once it has flipped.
static TURNER: CardDef = vellum_card::card_with_shape(
    "Test Turner",
    CardShape::Flip,
    &[
        CREATURE.power_toughness(2, 2),
        CREATURE
            .power_toughness(5, 5)
            .named("Test Turned")
            .for_shape(CardShape::Flip, FaceIx::BACK),
    ],
);
static CHIP: CardDef = card("Test Chip", &[Face::EMPTY.types(Types::ARTIFACT)]);
static RELIC: CardDef = card("Test Relic", &[FREE.types(Types::ARTIFACT)]);

/// "As long as this Equipment is attached to a creature, the first time you would create one or
/// more tokens each turn, you may instead create that many tokens that are copies of equipped
/// creature."
static CROWN: CardDef = card(
    "Test Crown",
    &[FREE
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[Ability::replacing(
            &Replacement::tokens_created(
                Players::You,
                Rewrite::MayCreateCopiesOf(Objects::AttachedTo),
            )
            .first_each_turn(),
        )
        .only_if(&Condition::Is(Objects::AttachedTo, creature()))])],
);
/// "The first time you would create one or more tokens during each of your turns, you may instead
/// choose a creature other than this and create that many tokens that are copies of that creature."
static FRACTAL: CardDef = card(
    "Test Fractal",
    &[CREATURE
        .power_toughness(4, 4)
        .abilities(&[Ability::replacing(
            &Replacement::first_tokens_as_chosen_copies(&creature()),
        )])],
);
static CHIPS: CardDef = card(
    "Test Chips",
    &[SPELL.abilities(&[Ability::spell().effect(&create_tokens(you(), &CHIP, 2))])],
)
.creating(&[&CHIP]);

/// "Whenever one or more other creatures you control enter, if they entered or were cast from a
/// graveyard, create a token that's a copy of one of them. This ability triggers only once each
/// turn."
static SEER: CardDef = card(
    "Test Seer",
    &[CREATURE
        .power_toughness(3, 3)
        .abilities(&[Ability::triggered(
            &Trigger::of(
                TriggerEvent::EntersFromOrCastFrom(vellum_card::Zone::Graveyard),
                vellum_card::Subject::Another(creature_you_control()),
            )
            .batched(),
        )
        .effect(&create_copy_of_one(Objects::Carried))
        .triggers_once_each_turn()])],
);
static RETURN: CardDef = card(
    "Test Return",
    &[SPELL.abilities(&[Ability::spell().effect(&return_to_battlefield(BURIED))])],
);
/// It puts the creature cards of two zones onto the battlefield at the same time.
static MUSTER: CardDef = card(
    "Test Muster",
    &[SPELL.abilities(&[
        Ability::spell().effect(&return_to_battlefield(Objects::And(&BURIED, &HELD)))
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BIG, &SMALL, &TURNER, &RELIC, &CROWN, &CHIPS, &SEER, &RETURN, &MUSTER, &FRACTAL,
]);
const DECK: &Decklist = &[
    (25, LAND.name),
    (1, TURNER.name),
    (2, BIG.name),
    (2, SMALL.name),
    (1, RELIC.name),
    (2, CROWN.name),
    (2, CHIPS.name),
    (2, SEER.name),
    (2, RETURN.name),
    (1, MUSTER.name),
    (2, FRACTAL.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The starting player casts the card named `name`, and it resolves as far as it can.
fn casts(g: &mut Game, name: &str) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
}

/// How many tokens named `name` are on the battlefield.
fn tokens(g: &Game, name: &str) -> u64 {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_token_permanent())
        .filter(|&&slot| g.t.def(g.s.definition(slot).record(&g.t).0).name == name)
        .map(|&slot| g.s.multiplicity(slot))
        .sum()
}

/// A crown of the starting player, attached to `host`.
fn crown_on(g: &mut Game, host: Slot) -> Slot {
    let crown = g.give(g.me, CROWN.name, Zone::Battlefield);
    g.s.board().attach(crown, host);
    crown
}

fn assert_asks_nothing(g: &mut Game) {
    assert_eq!(g.current().kind, DecisionKind::Priority);
}

#[test]
fn two_tokens_are_replaced_together_once_each_turn() {
    let mut g = game();
    let big = g.give(g.me, BIG.name, Zone::Battlefield);
    crown_on(&mut g, big);
    casts(&mut g, CHIPS.name);
    assert_eq!(g.current().kind, DecisionKind::YesNo);
    g.pick(Opt::Yes);
    assert_eq!((tokens(&g, BIG.name), tokens(&g, CHIP.name)), (2, 0));
    casts(&mut g, CHIPS.name);
    assert_asks_nothing(&mut g);
    assert_eq!((tokens(&g, BIG.name), tokens(&g, CHIP.name)), (2, 2));
}

#[test]
fn declining_uses_up_the_first_time() {
    let mut g = game();
    let big = g.give(g.me, BIG.name, Zone::Battlefield);
    crown_on(&mut g, big);
    casts(&mut g, CHIPS.name);
    g.pick(Opt::No);
    casts(&mut g, CHIPS.name);
    assert_asks_nothing(&mut g);
    assert_eq!((tokens(&g, BIG.name), tokens(&g, CHIP.name)), (0, 4));
}

/// Whether a permanent is flipped is its status and no copiable value (see CR 707.2), so the copies
/// of a flipped creature are its unflipped half.
#[test]
fn copies_of_a_flipped_creature_are_not_flipped() {
    let mut g = game();
    let turner = g.give(g.me, TURNER.name, Zone::Battlefield);
    let object = g.s.permanent(g.s.object_ref(turner)).unwrap();
    g.s.flip_permanent(object, true);
    crown_on(&mut g, turner);
    casts(&mut g, CHIPS.name);
    g.pick(Opt::Yes);
    let mut powers = Vec::new();
    for &slot in g.s.battlefield() {
        if g.s.object(slot).is_token_permanent() {
            powers.push(i64::from(g.s.power(&g.t, slot)));
        }
    }
    assert!(
        !powers.is_empty() && powers.iter().all(|&power| power == 2),
        "{powers:?}"
    );
}

/// The first time each turn is counted while the crown is attached to nothing too.
#[test]
fn a_crown_attached_to_no_creature_offers_nothing() {
    let mut g = game();
    let big = g.give(g.me, BIG.name, Zone::Battlefield);
    let crown = g.give(g.me, CROWN.name, Zone::Battlefield);
    casts(&mut g, CHIPS.name);
    assert_asks_nothing(&mut g);
    g.s.board().attach(crown, big);
    casts(&mut g, CHIPS.name);
    assert_asks_nothing(&mut g);
    assert_eq!((tokens(&g, BIG.name), tokens(&g, CHIP.name)), (0, 4));
}

/// Each crown applies once to the event (see CR 614.5), so the tokens are copies of whichever
/// creature the player takes last.
#[test]
fn two_crowns_are_two_offers() {
    for (answers, big, small) in [
        ([Opt::Yes, Opt::No], 2, 0),
        ([Opt::No, Opt::Yes], 0, 2),
        ([Opt::Yes, Opt::Yes], 0, 2),
        ([Opt::No, Opt::No], 0, 0),
    ] {
        let mut g = game();
        for name in [BIG.name, SMALL.name] {
            let host = g.give(g.me, name, Zone::Battlefield);
            crown_on(&mut g, host);
        }
        casts(&mut g, CHIPS.name);
        for answer in answers {
            assert_eq!(g.current().kind, DecisionKind::YesNo);
            g.pick(answer);
        }
        assert_asks_nothing(&mut g);
        assert_eq!((tokens(&g, BIG.name), tokens(&g, SMALL.name)), (big, small));
        assert_eq!(tokens(&g, CHIP.name), 2 - big - small);
    }
}

/// It is another effect than the crown's, so each is offered once, the earlier permanent's first.
#[test]
fn a_creature_is_chosen_beside_a_crowns_offer() {
    for (chosen, crowned, big, small) in [
        (Some(()), Opt::No, 0, 2),
        (Some(()), Opt::Yes, 2, 0),
        (None, Opt::Yes, 2, 0),
        (None, Opt::No, 0, 0),
    ] {
        let mut g = game();
        g.give(g.me, FRACTAL.name, Zone::Battlefield);
        let small_one = g.give(g.me, SMALL.name, Zone::Battlefield);
        let big_one = g.give(g.me, BIG.name, Zone::Battlefield);
        crown_on(&mut g, big_one);
        casts(&mut g, CHIPS.name);
        assert_eq!(g.current().kind, DecisionKind::ChooseUpTo);
        // Declining, or the two creatures other than the one that offers.
        assert_eq!(g.current().len(), 3);
        g.pick(chosen.map_or(Opt::Done, |()| Opt::Object(small_one)));
        assert_eq!(g.current().kind, DecisionKind::YesNo);
        g.pick(crowned);
        assert_asks_nothing(&mut g);
        assert_eq!((tokens(&g, BIG.name), tokens(&g, SMALL.name)), (big, small));
    }
}

/// Two of them may each be chosen for the other's tokens, and the last choice is what is made.
#[test]
fn two_that_offer_a_choice_are_two_choices() {
    let mut g = game();
    let first = g.give(g.me, FRACTAL.name, Zone::Battlefield);
    let second = g.give(g.me, FRACTAL.name, Zone::Battlefield);
    casts(&mut g, CHIPS.name);
    g.pick(Opt::Object(second));
    assert_eq!(g.current().len(), 2, "itself is not offered");
    g.pick(Opt::Object(first));
    assert_asks_nothing(&mut g);
    assert_eq!(tokens(&g, FRACTAL.name), 2);
    casts(&mut g, CHIPS.name);
    assert_asks_nothing(&mut g);
    assert_eq!((tokens(&g, FRACTAL.name), tokens(&g, CHIP.name)), (2, 2));
}

/// Tokens created with nothing to choose are the first of the turn all the same.
#[test]
fn a_time_with_nothing_to_choose_is_used_up() {
    let mut g = game();
    g.give(g.me, FRACTAL.name, Zone::Battlefield);
    casts(&mut g, CHIPS.name);
    assert_asks_nothing(&mut g);
    g.give(g.me, BIG.name, Zone::Battlefield);
    casts(&mut g, CHIPS.name);
    assert_asks_nothing(&mut g);
    assert_eq!((tokens(&g, BIG.name), tokens(&g, CHIP.name)), (0, 4));
}

#[test]
fn one_of_two_that_return_together_is_copied() {
    let mut g = game();
    g.give(g.me, SEER.name, Zone::Battlefield);
    let big = g.give(g.me, BIG.name, Zone::Graveyard);
    let small = g.give(g.me, SMALL.name, Zone::Graveyard);
    casts(&mut g, RETURN.name);
    assert_eq!(g.s.stack().len(), 1, "one trigger for both");
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick(Opt::Object(small));
    assert_eq!((tokens(&g, BIG.name), tokens(&g, SMALL.name)), (0, 1));
    // A second group in the same turn makes nothing trigger.
    g.s.board().place(big, Zone::Graveyard).unwrap();
    casts(&mut g, RETURN.name);
    assert!(g.s.stack().is_empty());
    assert_asks_nothing(&mut g);
}

/// "They" are those that came from the graveyard: one put onto the battlefield from a hand at the
/// same time is never offered, and a group from a hand alone does not use up the turn's trigger.
#[test]
fn only_those_from_the_graveyard_are_offered() {
    let mut g = game();
    g.give(g.me, SEER.name, Zone::Battlefield);
    casts(&mut g, BIG.name);
    assert!(g.s.stack().is_empty(), "cast from a hand");
    g.give(g.me, BIG.name, Zone::Hand);
    g.give(g.me, SMALL.name, Zone::Graveyard);
    casts(&mut g, MUSTER.name);
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_asks_nothing(&mut g);
    assert_eq!((tokens(&g, BIG.name), tokens(&g, SMALL.name)), (0, 1));
}

/// See CR 608.2h: one that has left since is offered beside the other, by number, and copied as it
/// last was. With only that one, nobody is asked.
#[test]
fn one_that_left_can_still_be_copied() {
    for both_left in [false, true] {
        let mut g = game();
        g.give(g.me, SEER.name, Zone::Battlefield);
        let big = g.give(g.me, BIG.name, Zone::Graveyard);
        if !both_left {
            g.give(g.me, SMALL.name, Zone::Graveyard);
        }
        casts(&mut g, RETURN.name);
        let leaving = [big].into_iter();
        g.s.record_departing_sources(&g.t, leaving).unwrap();
        g.s.board().place(big, Zone::Library).unwrap();
        g.pass_both();
        if !both_left {
            assert_eq!(g.current().kind, DecisionKind::ChooseObject);
            g.pick(Opt::Number(1));
        }
        assert_asks_nothing(&mut g);
        assert_eq!((tokens(&g, BIG.name), tokens(&g, SMALL.name)), (1, 0));
    }
}
