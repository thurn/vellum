//! The rollout policy and "{3}: Untap this artifact" on an untapped Basalt Monolith, whose own
//! mana pays for it: activating it returns the game to where it was, so a policy that took it
//! would take it for ever. The engine offers it, and the policy passes.

use vellum_cards::{CARDS, names};
use vellum_engine::event::Sink;
use vellum_engine::zone::Place;
use vellum_engine::{
    Choice, DecisionKind, Decklist, Format, GameTable, Opt, Profile, Replay, Scratch, Slot, State,
    Step, Zone, ZoneKey, apply, next, observe,
};
use vellum_search::RolloutPolicy;

const DECK: &Decklist = &[(1, names::BASALT_MONOLITH), (39, names::ISLAND)];

#[test]
fn a_rollout_does_not_untap_an_untapped_monolith_with_its_own_mana() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let policy = RolloutPolicy::new(&t);
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    let d = loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended before it began");
        };
        if d.kind == DecisionKind::Priority {
            break d;
        }
        let keep = (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| d.candidates.option(c) == Some(Opt::Keep))
            .unwrap_or(Choice(0));
        apply(&mut s, &t, &mut x, &mut Replay, keep);
    };
    let me = d.player;
    let cards = s.zone(ZoneKey::Of(me, Zone::Library)) | s.zone(ZoneKey::Of(me, Zone::Hand));
    let monolith = Slot::all()
        .find(|&slot| cards.contains(slot) && s.definition_name(&t, slot) == names::BASALT_MONOLITH)
        .expect("a Monolith in the deck");
    s.move_object(&mut Sink::off(), monolith, Zone::Battlefield, Place::Top)
        .unwrap();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game ended");
    };
    assert!(
        (0..d.len()).any(|i| matches!(
            d.candidates.option(Choice(i as u16)),
            Some(Opt::Activate { slot, .. }) if slot == monolith
        )),
        "the untap is offered: {d:?}"
    );
    let choice = policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d);
    assert!(
        !matches!(d.candidates.option(choice), Some(Opt::Activate { .. })),
        "the policy activated it: {d:?}"
    );
}
