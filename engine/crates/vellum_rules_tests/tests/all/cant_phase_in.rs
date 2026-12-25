//! "[Permanent] phases out. It can't phase in for as long as you control this artifact."
//! (`Governed::CantPhaseIn`): the untap step leaves it phased out ([CR 502.1]): "all phased-out
//! permanents that the active player controlled when they phased out phase in." Shown with test
//! cards, since no card with the clause and no other new mechanic exists for a scenario that the
//! oracles could play.
//!
//! [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021

use vellum_card::effect::build::{phase_out, sequence, target};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, Duration, Effect, Face, Governed, ObjectAbility, Players,
    RuleChange, SourceBound, TargetSpec, Types, When,
};

use super::LAND;
use super::cast::{Game, object_index};
use crate::facade::bitboard::Bitboard;
use crate::facade::continuous::layers;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

/// "It can't phase in for as long as you control this artifact."
const LOCK: Effect = Effect::ChangeRule {
    rule: &RuleChange {
        players: Players::You,
        what: Governed::CantPhaseIn(target()),
        when: When::Never,
    },
    duration: Duration::WhileSource(SourceBound::YOU_CONTROL),
};

const fn artifact(abilities: &'static [Ability]) -> [Face; 1] {
    [Face {
        types: Types::ARTIFACT,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }]
}

/// "{T}: Target creature phases out. It can't phase in for as long as you control this artifact."
static AFTER: CardDef = vellum_card::definition::card(
    "Test Rift",
    &artifact(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[phase_out(target()), LOCK]))]),
);
/// The same, with its instructions in the other order.
static BEFORE: CardDef = vellum_card::definition::card(
    "Test Seal",
    &artifact(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[LOCK, phase_out(target())]))]),
);
static BEAR: CardDef = vellum_card::definition::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &AFTER, &BEFORE, &BEAR]);
    let deck = &[
        (32, LAND.name),
        (2, AFTER.name),
        (2, BEFORE.name),
        (4, BEAR.name),
    ];
    Game::with(&CARDS, deck, Profile::EXACT)
}

/// Passes until it is `active`'s precombat main phase in a later turn than now.
fn to_turn_of(g: &mut Game, active: Seat) {
    let now = g.s.turn().number();
    loop {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            let turn = g.s.turn();
            if turn.number() > now
                && turn.active() == active
                && turn.step() == TurnStep::PrecombatMain
            {
                return;
            }
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
}

/// The player whose main phase it is phases `at` out with the artifact in `source`.
fn phase_out_with(g: &mut Game, source: Slot, at: Slot) {
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        g.choose(object_index(&d, at).expect("a target offered"));
    }
    g.pass_both();
    assert!(g.s.phased_out().contains(at));
}

#[test]
fn it_stays_phased_out_through_its_controllers_untap_steps() {
    for name in [AFTER.name, BEFORE.name] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let rift = g.give(me, name, Zone::Battlefield);
        let bear = g.give(them, BEAR.name, Zone::Battlefield);
        g.main(me);
        phase_out_with(&mut g, rift, bear);
        to_turn_of(&mut g, them);
        assert!(g.s.phased_out().contains(bear), "{name}");
        // Its controller's next untap step after the artifact has left phases it in.
        g.s.move_object(&mut Sink::off(), rift, Zone::Graveyard, Place::Top)
            .unwrap();
        assert!(g.s.phased_out().contains(bear), "{name}");
        to_turn_of(&mut g, me);
        assert!(g.s.phased_out().contains(bear), "{name}");
        to_turn_of(&mut g, them);
        assert!(g.s.phased_out().is_empty(), "{name}");
        assert_eq!(g.s.controller(bear), them, "{name}");
    }
}

/// Another permanent that phased out phases in, and what phased out indirectly with the one that
/// can't waits with it.
#[test]
fn only_what_the_effect_names_waits() {
    let mut g = game();
    let me = g.me;
    let rift = g.give(me, AFTER.name, Zone::Battlefield);
    let held = g.give(me, BEAR.name, Zone::Battlefield);
    let free = g.give(me, BEAR.name, Zone::Battlefield);
    g.main(me);
    phase_out_with(&mut g, rift, held);
    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(free)))
        .unwrap();
    to_turn_of(&mut g, me);
    assert_eq!(g.s.phased_out(), Bitboard::single(held));

    let host = g.give(me, BEAR.name, Zone::Battlefield);
    let worn = g.give(me, BEFORE.name, Zone::Battlefield);
    g.s.board().attach(worn, host);
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(host)))
        .unwrap();
    let both = Bitboard::single(host) | Bitboard::single(worn);
    assert_eq!(g.s.phasing_in_but(me, Bitboard::single(held)).slots(), both);
    let all_held = Bitboard::single(host) | Bitboard::single(held);
    assert!(g.s.phasing_in_but(me, all_held).is_empty());
}
