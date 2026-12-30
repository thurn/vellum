//! "[Permanent] phases out. It can't phase in for as long as you control this artifact."
//! (`Governed::CantPhaseIn`): the untap step leaves it phased out ([CR 502.1]): "all phased-out
//! permanents that the active player controlled when they phased out phase in." Shown with test
//! cards. A static ability may say it of every permanent: "Permanents can't phase in."
//!
//! [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021

use vellum_card::effect::build::{
    carried_object, delay_with, permanents, phase_out, phase_out_until_this_leaves, sequence,
    target,
};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, Duration, Effect, Face, Filter, Governed, KeywordEffect,
    ObjectAbility, Players, RuleChange, SourceBound, Subject, TargetSpec, Trigger, TriggerEvent,
    Types, When,
};

use super::LAND;
use super::cast::{Game, object_index};
use crate::facade::bitboard::Bitboard;
use crate::facade::continuous::layers;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Entry, Reason, Sink};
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
/// "Permanents can't phase in."
static SEALED: CardDef = vellum_card::definition::card(
    "Test Sealed Door",
    &artifact(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantPhaseIn(permanents(Filter::Any)),
        when: When::Never,
    })]),
);
/// "{T}: Target creature phases out until this artifact leaves the battlefield."
static UNTIL: CardDef = vellum_card::definition::card(
    "Test Vault",
    &artifact(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&phase_out_until_this_leaves(target()))]),
);
/// "{T}: Target creature phases out. It can't phase in for as long as this artifact remains tapped.
/// When this artifact becomes untapped or leaves the battlefield, that creature phases in."
static WHILE_TAPPED: CardDef = vellum_card::definition::card(
    "Test Prison",
    &artifact(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                phase_out(target()),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::CantPhaseIn(target()),
                        when: When::Never,
                    },
                    duration: Duration::WhileSource(SourceBound::TAPPED),
                },
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::BecomesUntapped, Subject::This)
                .also(&Trigger::LEAVES.next())
                .next(),
        )
        .effect(&Effect::Keyword(&KeywordEffect::PhaseIn(carried_object()))),
    ]),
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
    static CARDS: CardTable = CardTable::new(&[
        &LAND,
        &AFTER,
        &BEFORE,
        &SEALED,
        &UNTIL,
        &WHILE_TAPPED,
        &BEAR,
    ]);
    let deck = &[
        (26, LAND.name),
        (2, AFTER.name),
        (2, BEFORE.name),
        (2, SEALED.name),
        (2, UNTIL.name),
        (2, WHILE_TAPPED.name),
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

/// No permanent phases in, whoever controls it and whatever phased it out, while one says so, and
/// each does in its controller's next untap step after that.
#[test]
fn no_permanent_phases_in_while_a_static_ability_says_so() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let sealed = g.give(me, SEALED.name, Zone::Battlefield);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    g.main(me);
    let both = Bitboard::single(mine) | Bitboard::single(theirs);
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.s.phase_out(&g.t, g.s.permanents_in(both)).unwrap();
    to_turn_of(&mut g, them);
    to_turn_of(&mut g, me);
    assert_eq!(g.s.phased_out(), both);
    g.s.move_object(&mut Sink::off(), sealed, Zone::Graveyard, Place::Top)
        .unwrap();
    to_turn_of(&mut g, them);
    assert_eq!(g.s.phased_out(), Bitboard::single(mine));
    to_turn_of(&mut g, me);
    assert!(g.s.phased_out().is_empty());
}

/// A creature phased out until an artifact leaves stays phased out as that artifact leaves, and
/// then phases in as any other permanent does once it can.
#[test]
fn a_permanent_released_while_none_can_phase_in_waits_for_an_untap_step() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let sealed = g.give(me, SEALED.name, Zone::Battlefield);
    let vault = g.give(me, UNTIL.name, Zone::Battlefield);
    let bear = g.give(them, BEAR.name, Zone::Battlefield);
    g.main(me);
    phase_out_with(&mut g, vault, bear);
    let (s, t, x) = (&mut g.s, &g.t, &mut g.x);
    event::move_batch(
        s,
        t,
        &mut x.events,
        Bitboard::single(vault),
        Zone::Graveyard,
        Reason::Effect,
        Entry::default(),
    )
    .unwrap();
    assert!(g.s.phased_out().contains(bear));
    g.s.move_object(&mut Sink::off(), sealed, Zone::Graveyard, Place::Top)
        .unwrap();
    assert!(g.s.phased_out().contains(bear));
    to_turn_of(&mut g, them);
    assert!(g.s.phased_out().is_empty());
}

/// Puts `slot` into its owner's graveyard, as an effect does.
fn bury(g: &mut Game, slot: Slot) {
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(slot),
        Zone::Graveyard,
        Reason::Effect,
        Entry::default(),
    )
    .unwrap();
}

/// The ability waits for the first of its two events. It uses the stack, so the creature is still
/// phased out while a player may respond, and it triggers once (see CR 603.7b).
#[test]
fn it_phases_in_once_as_the_artifact_leaves_or_untaps() {
    for untaps in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let prison = g.give(me, WHILE_TAPPED.name, Zone::Battlefield);
        let bear = g.give(them, BEAR.name, Zone::Battlefield);
        g.main(me);
        phase_out_with(&mut g, prison, bear);
        to_turn_of(&mut g, them);
        assert!(g.s.phased_out().contains(bear), "{untaps}");
        if untaps {
            to_turn_of(&mut g, me);
        } else {
            bury(&mut g, prison);
            assert!(g.s.phased_out().contains(bear));
            assert_eq!(g.s.triggers().len(), 1);
            // It goes on the stack, and then resolves.
            assert_eq!(g.current().kind, DecisionKind::TriggerOrder);
            g.choose(Choice(0));
            assert!(g.s.phased_out().contains(bear));
            g.pass_both();
        }
        assert!(g.s.phased_out().is_empty(), "{untaps}");
        assert_eq!(g.s.controller(bear), them);
        assert!(g.s.delayed().is_empty(), "{untaps}");
        if untaps {
            bury(&mut g, prison);
            assert!(g.s.triggers().is_empty());
        }
    }
}
