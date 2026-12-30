//! Assist with three other players: who is asked, one of them leaving meanwhile, and a commander
//! whose cast is undone. Casts undone from other zones are in [`undone`].

use crate::facade::card::ManaColor;
use crate::facade::profile::Payment;
use vellum_card::effect::build::{gain_life, you};
use vellum_card::{CastingOption, mana};

use super::*;
use crate::DUAL;

mod undone;

static HELP: CardDef = card(
    "Test Help",
    &[Face {
        types: Types::SORCERY,
        cost: mana("{3}{W}"),
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        casting: &[CastingOption::Assist],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static LEADER_WITH_ASSIST: CardDef = card(
    "Test Leader",
    &[Face {
        supertypes: Supertypes::LEGENDARY,
        cost: mana("{1}{W}"),
        casting: &[CastingOption::Assist],
        ..body(Keywords::NONE, &[])
    }],
);
static HELP_CARDS: CardTable = CardTable::new(&[&LAND, &DUAL, &HELP, &LEADER_WITH_ASSIST]);
const HELP_DECK: &Decklist = &[(48, "Test Land"), (6, "Test Dual"), (6, "Test Help")];

/// P0 has `mine` lands and a spell with assist in hand, and the others the lands in `theirs`.
fn table(mine: usize, theirs: [usize; 3]) -> Table {
    let mut g = Table::with(&HELP_CARDS, HELP_DECK, TurnStep::PostcombatMain);
    empty_hands(&mut g);
    g.put(Seat::P0, "Test Help", 1, Zone::Hand);
    g.put(Seat::P0, "Test Land", mine, Zone::Battlefield);
    for (player, lands) in [Seat::P1, Seat::P2, Seat::P3].into_iter().zip(theirs) {
        g.put(player, "Test Land", lands, Zone::Battlefield);
    }
    g
}

fn empty_hands(g: &mut Table) {
    for player in [Seat::P0, Seat::P1, Seat::P2, Seat::P3] {
        let hand = g.s.zone(ZoneKey::Of(player, Zone::Hand));
        for slot in crate::fixture_slots(hand) {
            g.s.board().place(slot, Zone::Library).unwrap();
        }
    }
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
}

fn options(g: &mut Table) -> (Purpose, Seat, Vec<Opt<Large>>) {
    let d = g.decide();
    let options = d.candidates.options().collect();
    (d.prompt.purpose, d.player, options)
}

fn pick(g: &mut Table, wanted: impl Fn(Opt<Large>) -> bool) {
    let d = g.decide();
    let at = (d.candidates.options()).position(wanted);
    g.answer(u16::try_from(at.unwrap_or_else(|| panic!("not offered in {d:?}"))).unwrap());
}

fn casts(g: &mut Table) {
    pick(g, |o| matches!(o, Opt::Cast { .. }));
}

/// Whether P0, who has priority, is offered a cast. It reads the position as it is, since a player
/// with nothing to do passes unasked.
fn offers_cast(g: &mut Table) -> bool {
    let d = crate::facade::engine::decision(&g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(
        (d.kind, d.player),
        (DecisionKind::Priority, Seat::P0),
        "{d:?}"
    );
    (d.candidates.options()).any(|o| matches!(o, Opt::Cast { .. }))
}

fn tapped(g: &Table) -> [usize; 4] {
    [Seat::P0, Seat::P1, Seat::P2, Seat::P3].map(|player| {
        (g.s.battlefield().iter())
            .filter(|&&slot| g.s.controller(slot) == player && g.s.object(slot).is_tapped())
            .count()
    })
}

/// One player helps, so those who could not give enough are not offered, nor is the sum of what
/// several have.
#[test]
fn only_players_who_could_give_enough_are_offered() {
    let mut g = table(1, [3, 2, 4]);
    casts(&mut g);
    assert_eq!(
        options(&mut g),
        (
            Purpose::AssistHelper,
            Seat::P0,
            vec![Opt::Player(Seat::P1), Opt::Player(Seat::P3)]
        )
    );
    pick(&mut g, |o| o == Opt::Player(Seat::P3));
    let (purpose, player, amounts) = options(&mut g);
    assert_eq!((purpose, player), (Purpose::AssistPay, Seat::P3));
    assert_eq!(amounts, [0, 1, 2, 3].map(Opt::Number));
    pick(&mut g, |o| o == Opt::Number(3));
    assert_eq!(tapped(&g), [1, 0, 0, 3]);
    assert_eq!(g.s.stack().len(), 1);

    let mut g = table(1, [2, 2, 2]);
    assert!(!offers_cast(&mut g), "one player helps, not three");
}

/// The player asked leaves before they answer: the caster chooses among the others, or the cast is
/// undone where nobody left could help enough.
#[test]
fn a_helper_leaves_before_they_answer() {
    let mut g = table(1, [3, 3, 0]);
    casts(&mut g);
    pick(&mut g, |o| o == Opt::Player(Seat::P1));
    g.concede(Seat::P1);
    // P2 is the only one left who could help, and so is asked.
    assert_eq!(g.decide().player, Seat::P2);
    pick(&mut g, |o| o == Opt::Number(3));
    assert_eq!(g.s.stack().len(), 1);

    let mut g = table(1, [3, 0, 0]);
    casts(&mut g);
    assert_eq!(g.decide().player, Seat::P1);
    g.concede(Seat::P1);
    assert!(!offers_cast(&mut g));
    assert_eq!(g.s.zone(ZoneKey::Of(Seat::P0, Zone::Hand)).count(), 1);

    // One who could pay alone goes on alone.
    let mut g = table(4, [3, 0, 0]);
    casts(&mut g);
    pick(&mut g, |o| o == Opt::Player(Seat::P1));
    g.concede(Seat::P1);
    assert!(!offers_cast(&mut g));
    assert_eq!(g.s.stack().len(), 1);
    assert_eq!(tapped(&g), [4, 0, 0, 0]);
}

/// The player who helps leaves while they pay by hand, and what they had paid is gone.
#[test]
fn a_helper_leaves_while_they_pay() {
    let mut g = table(1, [0, 3, 0]);
    // Lands of two colors, so that each tap is a choice.
    g.put(Seat::P1, "Test Dual", 3, Zone::Battlefield);
    let mut profile = Profile::EXACT;
    profile.payment = Payment::Manual;
    g.s.set_profile(profile);
    casts(&mut g);
    pick(&mut g, |o| o == Opt::Player(Seat::P1));
    pick(&mut g, |o| o == Opt::Number(3));
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::ManaPayment, Seat::P1));
    g.answer(0);
    g.concede(Seat::P1);
    let d = g.decide();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::AssistPay, Seat::P2));
}

/// Another player leaves meanwhile: the question stays open.
#[test]
fn a_question_stays_when_another_player_leaves() {
    let mut g = table(1, [3, 0, 3]);
    casts(&mut g);
    pick(&mut g, |o| o == Opt::Player(Seat::P1));
    g.concede(Seat::P3);
    assert_eq!(g.decide().player, Seat::P1);
    // The caster leaves with the spell.
    g.concede(Seat::P0);
    assert!(g.s.stack().is_empty());
    assert_ne!(g.decide().prompt.purpose, Purpose::AssistPay);
}

/// A commander goes back to the command zone, and costs no more the next time: the cast that was
/// undone is not counted (see CR 903.8).
#[test]
fn an_undone_commander_returns_to_the_command_zone() {
    const LEADER: &Decklist = &[(1, "Test Leader")];
    const LIBRARY: &Decklist = &[(93, "Test Land"), (6, "Test Help")];
    let t = GameTable::with_commanders(
        COMMANDER_FORMAT,
        &HELP_CARDS,
        &[LIBRARY; 4],
        &[LEADER; 4],
        &[],
    )
    .unwrap();
    let mut g = Table::deal(t, TurnStep::PostcombatMain);
    empty_hands(&mut g);
    g.put(Seat::P0, "Test Land", 1, Zone::Battlefield);
    g.put(Seat::P1, "Test Land", 1, Zone::Battlefield);
    let commander = |g: &Table| {
        crate::fixture_slots(g.s.in_zone(Zone::Command))
            .find(|&slot| g.s.object(slot).owner() == Some(Seat::P0))
    };
    let was = commander(&g).expect("in the command zone");
    casts(&mut g);
    pick(&mut g, |o| o == Opt::Number(0));
    assert_eq!(commander(&g), Some(was));
    assert!(!offers_cast(&mut g), "just undone");
    let _ = g.s.add_mana(Seat::P0, None, ManaColor::White, 1).unwrap();
    casts(&mut g);
    assert_eq!(g.s.stack().len(), 1, "for {{1}}{{W}} still");
}
