//! Collecting evidence (CR 701.59a): "To “collect evidence N” means to exile any number of
//! cards from your graveyard with total mana value N or greater." As an activation cost
//! (Forensic Researcher's "{T}, Collect evidence 3"), as a payment offered while an effect
//! resolves (Sample Collector's "you may collect evidence 3. When you do, ..."), and as an
//! optional additional cost that "if evidence was collected" reads (CR 701.59c).
//!
//! Implements: none. Exercises a graveyard that can't reach N (CR 701.59b), a card that
//! reaches N alone, lands counting 0, a pick of the cards that reach N, a declined payment,
//! "when you do", and the additional cost and its linked condition.

use vellum_card::effect::build::{
    gain_life, if_then, if_you_do, may_pay_cost, reflexive, sequence,
};
use vellum_card::{
    Ability, CardDef, CastingKind, CastingOption, Castings, Condition, Cost, Face, FaceIx,
    ManaCost, ObjectAbility, Players, Trigger, Types,
};

use super::LAND;
use super::cast::Game;
use crate::facade::decision::Choice;
use crate::facade::ids::Slot;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Opt, Profile};

/// "{0}, Collect evidence 3: You gain 5 life." "{0}: You may collect evidence 3. If you do,
/// you gain 5 life." "{0}: You may collect evidence 3. When you do, you gain 7 life."
static RESEARCHER: CardDef = vellum_card::card(
    "Test Evidence Researcher",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::collect_evidence(3)).effect(&gain_life(Players::You, 5)),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                may_pay_cost(Players::You, Cost::collect_evidence(3)),
                if_then(if_you_do(), &gain_life(Players::You, 5)),
            ])),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                may_pay_cost(Players::You, Cost::collect_evidence(3)),
                reflexive(Condition::Did, 3),
            ])),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&gain_life(Players::You, 7)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A {0} sorcery: "As an additional cost to cast this spell, you may collect evidence 3. You
/// gain 1 life. If evidence was collected, you gain 5 life."
static INQUIRY: CardDef = vellum_card::card(
    "Test Evidence Inquiry",
    &[Face {
        types: Types::SORCERY,
        casting: &[CastingOption::Evidence(3)],
        abilities: &[Ability::spell().effect(&sequence(&[
            gain_life(Players::You, 1),
            if_then(
                Condition::Paid(CastingKind::Evidence),
                &gain_life(Players::You, 5),
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static ONE: CardDef = vellum_card::card(
    "Test Evidence One",
    &[Face::EMPTY.cost(ManaCost::generic(1)).types(Types::SORCERY)],
);
static TWO: CardDef = vellum_card::card(
    "Test Evidence Two",
    &[Face::EMPTY.cost(ManaCost::generic(2)).types(Types::SORCERY)],
);
static FIVE: CardDef = vellum_card::card(
    "Test Evidence Five",
    &[Face::EMPTY.cost(ManaCost::generic(5)).types(Types::SORCERY)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &RESEARCHER, &INQUIRY, &ONE, &TWO, &FIVE]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (2, RESEARCHER.name),
    (2, INQUIRY.name),
    (4, ONE.name),
    (4, TWO.name),
    (4, FIVE.name),
];

/// A game with the researcher on the battlefield and `graveyard` in its controller's
/// graveyard, bottom first.
fn board(graveyard: &[&str]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let researcher = g.give(g.me, RESEARCHER.name, Zone::Battlefield);
    let cards = graveyard
        .iter()
        .map(|name| g.give(g.me, name, Zone::Graveyard))
        .collect();
    (g, researcher, cards)
}

fn activate(researcher: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot: researcher,
        ability: ObjectAbility::own(index),
    }
}

fn options(d: &Decision) -> Vec<Opt> {
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .collect()
}

fn exiled(g: &Game) -> u32 {
    g.s.zone(ZoneKey::Of(g.me, Zone::Exile)).count()
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

/// A graveyard whose cards total 2 can't collect evidence 3 (CR 701.59b), so the ability
/// isn't offered.
#[test]
fn a_graveyard_short_of_n_does_not_offer_the_cost() {
    let (mut g, researcher, _) = board(&[TWO.name, LAND.name, LAND.name]);
    let d = g.decide();
    assert!(!options(&d).contains(&activate(researcher, 0)));
}

/// One card of mana value 5 reaches 3 alone. It is the only card that adds to the total, so
/// the first pick asks nothing: the land below it, of mana value 0, is never offered.
#[test]
fn one_large_card_pays_alone_and_lands_count_zero() {
    let (mut g, researcher, cards) = board(&[LAND.name, FIVE.name, LAND.name]);
    g.pick(activate(researcher, 0));
    // The 5-drop reaches 3, and any number of cards above it may still be added: the end
    // comes first.
    let d = g.current();
    assert_eq!(options(&d), [Opt::Done, Opt::Object(cards[2])]);
    g.pick(Opt::Done);
    assert_eq!(exiled(&g), 1);
    assert_eq!(g.s.object(cards[1]).zone(), Zone::Exile);
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(life(&g), 25);
}

/// Two 1-drops below a 2-drop. Cards are picked bottom up, each above the last, and only a
/// card from which the cards above can still reach 3 is offered: the bottom 1-drop is the only
/// start (the 2-drop on top would leave nothing to add), so it is taken without a question.
/// Then the other 1-drop or the 2-drop, with no end offered until the cards reach 3.
#[test]
fn the_pick_ends_once_the_cards_reach_n() {
    let (mut g, researcher, cards) = board(&[ONE.name, ONE.name, TWO.name]);
    g.pick(activate(researcher, 0));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseUpTo);
    assert_eq!(options(&d), [Opt::Object(cards[1]), Opt::Object(cards[2])]);
    g.pick(Opt::Object(cards[2]));
    assert_eq!(exiled(&g), 2, "1 and 2 reach 3");
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Exile);
    assert_eq!(g.s.object(cards[1]).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(life(&g), 25);
}

/// The resolving form: the first pick offers the end, which declines. Nothing is exiled and
/// "if you do" does nothing.
#[test]
fn a_declined_resolution_payment_exiles_nothing() {
    let (mut g, researcher, _) = board(&[FIVE.name]);
    g.pick(activate(researcher, 1));
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseUpTo);
    assert_eq!(options(&d)[0], Opt::Done);
    g.pick(Opt::Done);
    assert_eq!(exiled(&g), 0);
    assert_eq!(life(&g), 20);
}

#[test]
fn a_resolution_payment_exiles_the_cards_and_if_you_do_happens() {
    let (mut g, researcher, cards) = board(&[FIVE.name]);
    g.pick(activate(researcher, 1));
    g.pass_both();
    g.pick(Opt::Object(cards[0]));
    assert_eq!(exiled(&g), 1);
    assert_eq!(life(&g), 25);
}

/// A player who can't reach N is not asked as the effect resolves (CR 701.59b).
#[test]
fn a_player_short_of_n_is_not_asked_as_it_resolves() {
    let (mut g, researcher, _) = board(&[ONE.name, ONE.name]);
    g.pick(activate(researcher, 1));
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(exiled(&g), 0);
    assert_eq!(life(&g), 20);
}

/// "When you do": a decline triggers nothing, and a payment triggers the reflexive ability
/// (CR 603.12).
#[test]
fn when_you_do_triggers_only_when_evidence_is_collected() {
    let (mut g, researcher, cards) = board(&[FIVE.name, FIVE.name]);
    g.pick(activate(researcher, 2));
    g.pass_both();
    g.pick(Opt::Done);
    assert!(g.s.stack().is_empty());
    assert_eq!(life(&g), 20);
    g.pick(activate(researcher, 2));
    g.pass_both();
    g.pick(Opt::Object(cards[0]));
    // The first 5-drop reaches 3; the second may still be added, and isn't.
    g.pick(Opt::Done);
    assert_eq!(exiled(&g), 1);
    assert!(
        !g.s.stack().is_empty(),
        "the reflexive ability waits on the stack"
    );
    g.pass_both();
    assert_eq!(life(&g), 27);
}

fn cast(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// The optional additional cost (CR 701.59c): cast with it, the cards are exiled as the cost
/// is paid and "if evidence was collected" reads it; cast without, it doesn't.
#[test]
fn evidence_collected_as_an_additional_cost_is_read_as_the_spell_resolves() {
    let (mut g, _, cards) = board(&[FIVE.name]);
    let inquiry = g.give(g.me, INQUIRY.name, Zone::Hand);
    let d = g.decide();
    assert!(options(&d).contains(&cast(inquiry, Castings::only(0))));
    g.pick(cast(inquiry, Castings::only(0)));
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Exile);
    g.pass_both();
    assert_eq!(life(&g), 26);
    let other = g.give(g.me, INQUIRY.name, Zone::Hand);
    g.pick(cast(other, Castings::NONE));
    g.pass_both();
    assert_eq!(life(&g), 27);
}

/// The additional cost isn't offered to a player whose graveyard can't reach N (CR 701.59b).
#[test]
fn the_additional_cost_is_not_offered_short_of_n() {
    let (mut g, _, _) = board(&[TWO.name]);
    let inquiry = g.give(g.me, INQUIRY.name, Zone::Hand);
    let d = g.decide();
    assert!(options(&d).contains(&cast(inquiry, Castings::NONE)));
    assert!(!options(&d).contains(&cast(inquiry, Castings::only(0))));
}
