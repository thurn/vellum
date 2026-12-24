//! "Two target creatures controlled by different players", where one of the two has left or
//! phased out: the other is still compared with who controlled it last (see CR 608.2h).

use vellum_card::prelude::*;
use vellum_card::{Quality, StackEffect, TargetChange, TargetKind};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use super::events::with_game;
use crate::facade::bitboard::Bitboard;
use crate::facade::continuous;
use crate::facade::ids::Slot;
use crate::facade::state::Duration;
use crate::facade::{CardTable, Decision, Opt, Profile};

/// "Return two target creatures controlled by different players to their owners' hands."
static RETURN_APART: CardDef = card(
    "Test Return Apart",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(
                &TargetSpec::exactly(2, TargetKind::Permanent, creature())
                    .different(Quality::Controller),
            )
            .effect(&return_to_hand(target()))])],
);

/// "Return target creature to its owner's hand."
static BOUNCE: CardDef = card(
    "Test Bounce",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(creature()))
            .effect(&return_to_hand(target()))])],
);

/// "You may choose new targets for target spell."
static SWERVE: CardDef = card(
    "Test Swerve",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChooseNew,
            }))])],
);

const BODY: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::CREATURE)
    .power_toughness(1, 1);

// Distinct cards, since the engine offers one of several identical objects as one choice.
static ONE: CardDef = card("Test Apart One", &[BODY]);
static TWO: CardDef = card("Test Apart Two", &[BODY]);
static THREE: CardDef = card("Test Apart Three", &[BODY]);
static FOUR: CardDef = card("Test Apart Four", &[BODY]);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &RETURN_APART,
    &BOUNCE,
    &SWERVE,
    &ONE,
    &TWO,
    &THREE,
    &FOUR,
]);

fn game() -> Game {
    let deck = &[
        (10, LAND.name),
        (1, RETURN_APART.name),
        (1, BOUNCE.name),
        (1, SWERVE.name),
        (1, ONE.name),
        (1, TWO.name),
        (1, THREE.name),
        (1, FOUR.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.main(g.me);
    g
}

fn offers(d: &Decision, slot: Slot) -> bool {
    object_index(d, slot).is_some() || index_of(d, Opt::Object(slot)).is_some()
}

fn answer(g: &mut Game, slot: Slot) {
    let d = g.current();
    let choice = object_index(&d, slot)
        .or_else(|| index_of(&d, Opt::Object(slot)))
        .unwrap_or_else(|| panic!("{slot} not offered in {d:?}"));
    g.choose(choice);
}

#[test]
fn one_players_creatures_alone_are_no_targets() {
    let mut g = game();
    g.give(g.me, ONE.name, Zone::Battlefield);
    g.give(g.me, TWO.name, Zone::Battlefield);
    let spell = g.give(g.me, RETURN_APART.name, Zone::Hand);
    assert!(!g.offers_cast(spell));
    g.give(g.them, THREE.name, Zone::Battlefield);
    assert!(g.offers_cast(spell));
}

#[test]
fn a_new_target_is_never_of_the_player_who_last_controlled_a_departed_one() {
    let mut g = game();
    let mine = g.give(g.me, ONE.name, Zone::Battlefield);
    let mine_too = g.give(g.me, TWO.name, Zone::Battlefield);
    let theirs = g.give(g.them, THREE.name, Zone::Battlefield);
    let theirs_too = g.give(g.them, FOUR.name, Zone::Battlefield);
    let spell = g.give(g.me, RETURN_APART.name, Zone::Hand);
    let bounce = g.give(g.me, BOUNCE.name, Zone::Hand);
    let swerve = g.give(g.me, SWERVE.name, Zone::Hand);
    g.pick(cast(spell));
    answer(&mut g, mine);
    answer(&mut g, theirs);
    g.pick(cast(bounce));
    answer(&mut g, mine);
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Hand);
    // The spell is the only one on the stack, so it is the target without a question.
    g.pick(cast(swerve));
    g.pass_both();
    let mut d = g.current();
    if !offers(&d, theirs_too) {
        // The question about the departed target comes first, and keeps it.
        g.choose(crate::facade::Choice(0));
        d = g.current();
    }
    assert!(offers(&d, theirs_too), "{d:?}");
    assert!(
        !offers(&d, mine_too),
        "their target must stay apart from mine"
    );
}

#[test]
fn a_target_that_phased_out_is_compared_by_who_controlled_it() {
    let mut g = game();
    let stolen = g.give(g.me, ONE.name, Zone::Battlefield);
    let mine = g.give(g.me, TWO.name, Zone::Battlefield);
    let thief = g.give(g.them, THREE.name, Zone::Battlefield);
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let object = g.s.object_ref(stolen);
    with_game(&g.t, &mut g.s, &mut g.x, thief, |game, resolution| {
        let stolen = game.state().permanent(object).unwrap();
        continuous::gain_control(game, resolution, stolen, Duration::Indefinite).unwrap();
    });
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.controller(stolen), g.them);
    let spell = g.give(g.me, RETURN_APART.name, Zone::Hand);
    g.pick(cast(spell));
    answer(&mut g, stolen);
    // Mine is the only creature of another player, so it is chosen without a question.
    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(stolen)))
        .unwrap();
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Hand);
}
