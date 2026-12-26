//! Escalate paid by tapping creatures ([CR 702.120a]) beside convoke, which taps creatures for the
//! mana first: "For each mode you choose beyond the first as you cast this spell, you pay an
//! additional [cost]."
//!
//! [CR 702.120a]: https://yawgatog.com/resources/magic-rules/#R702120a

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Opt, Profile, Replay, Scratch, Step, apply,
    next,
};
use vellum_card::effect::build::{creature, gain_life, you};
use vellum_card::{
    Ability, CardDef, CostPart, Face, Keywords, Modal, Mode, ModeCount, Purpose, Types, Zone,
};
use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId as _};
use vellum_kernel::query::Copiable;
use vellum_kernel::zone::Place;

/// "Convoke. Escalate—Tap an untapped creature you control. Choose one or more — You gain 1 life;
/// you gain 10 life; you gain 100 life."
static RALLY: CardDef = vellum_card::definition::card(
    "Test Rally",
    &[Face {
        types: Types::INSTANT,
        keywords: Keywords::CONVOKE,
        cost: vellum_card::mana("{1}"),
        has_mana_cost: true,
        abilities: &[Ability::modal_escalating(
            &Modal::choose(
                ModeCount::range(1, 3),
                &[
                    Mode::new(&gain_life(you(), 1), &[]),
                    Mode::new(&gain_life(you(), 10), &[]),
                    Mode::new(&gain_life(you(), 100), &[]),
                ],
            ),
            &CostPart::tap_n(creature(), 1),
        )],
        ..Face::EMPTY
    }],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &RALLY]);
    const DECK: &Decklist = &[(52, LAND.name), (4, BEAR.name), (4, RALLY.name)];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

/// Only the spell being cast keeps creatures for escalate. One already cast, with its two modes,
/// leaves the last untapped creature to convoke the next spell.
#[test]
fn a_spell_that_escalated_keeps_no_creature_from_the_next_spells_convoke() {
    let mut g = game();
    let [first, second] = [0; 2].map(|_| g.give(g.me, RALLY.name, Zone::Hand));
    let bears = [0; 3].map(|_| g.give(g.me, BEAR.name, Zone::Battlefield));
    // The two are alike, so one of them is offered for both.
    let (first, second) = if g.offers_cast(first) {
        (first, second)
    } else {
        (second, first)
    };
    g.pick(cast(first));
    for mode in [0, 1] {
        g.pick(Opt::Number(mode));
    }
    g.pick(Opt::Pass);
    while g.decide().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    let untapped = bears.iter().filter(|&&bear| !g.s.object(bear).is_tapped());
    assert_eq!(
        untapped.count(),
        1,
        "one convoked and one paid for escalate"
    );
    assert_eq!(g.s.stack().len(), 1, "the first spell has not resolved");
    assert!(g.offers_cast(second), "the last creature convokes it");
}

/// In the large layout, two alike tokens are one token stack. One of them pays the mana and the
/// other pays for the second mode.
#[test]
fn two_stacked_tokens_convoke_a_spell_and_pay_its_escalate() {
    let mut g = game();
    let spell = g.give(g.me, RALLY.name, Zone::Hand);
    let mut large = g.s.widen();
    let card = g.t.index_of::<LargeCardIx>(&BEAR).unwrap();
    let stack = LargeSlot::pool()
        .find(|&slot| large.object(slot).zone() == Zone::Nowhere)
        .expect("a free slot");
    large
        .make_token_stack(&g.t, stack, g.me, Copiable::of_card(card), 2)
        .unwrap();
    large
        .move_object(
            &mut vellum_kernel::event::Sink::off(),
            stack,
            Zone::Battlefield,
            Place::Top,
        )
        .unwrap();
    let mut x = Scratch::<Large>::new();
    crate::facade::continuous::layers::refresh(&mut large, &g.t, &mut x.events).unwrap();
    let life = large.player(g.me).life();
    let mut modes = 0;
    loop {
        let d = match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        };
        if modes > 0 && d.kind == DecisionKind::Priority && large.stack().is_empty() {
            break;
        }
        let casts = |opt: Opt<Large>| matches!(opt, Opt::Cast { slot, .. } if slot.index() == spell.index());
        let first = modes == 0;
        let wanted = |opt: Opt<Large>| match d.kind {
            DecisionKind::Priority if first => casts(opt),
            DecisionKind::Priority => opt == Opt::Pass,
            DecisionKind::Mode => opt != Opt::Pass,
            _ => true,
        };
        if d.kind == DecisionKind::Mode {
            assert_eq!(d.prompt.count, 2, "one token pays for one more mode");
            modes += 1;
        }
        if modes == 2 && d.kind == DecisionKind::ChooseObject {
            assert_eq!(d.prompt.purpose, Purpose::TapCost);
        }
        let c = (0..u16::try_from(d.len()).unwrap())
            .map(Choice)
            .find(|&c| d.candidates.option(c).is_none_or(wanted))
            .unwrap_or_else(|| panic!("no such option in {d:?}"));
        apply(&mut large, &g.t, &mut x, &mut Replay, c);
    }
    assert_eq!(modes, 2);
    assert_ne!(large.player(g.me).life(), life);
}
