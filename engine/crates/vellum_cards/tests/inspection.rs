//! What the engine says about an object's characteristics and about why an action can't be taken,
//! asked of real cards.

use vellum_card::{AbilityIx, Keywords, Layer, ObjectAbility};
use vellum_cards::{CARDS, names};
use vellum_engine::inspect::{
    Action, AppliedLayer, Characteristic, Failure, Source, object_layers, why,
};
use vellum_engine::{Format, GameTable, Profile, Seat, Slot, State, TurnStep, Zone, rederive};

fn game() -> (State, GameTable) {
    let deck = &[
        (1, names::SERRA_ANGEL),
        (1, names::GLORIOUS_ANTHEM),
        (1, names::HUMILITY),
        (1, names::NULL_ROD),
        (1, names::TORMODS_CRYPT),
        (1, names::PONDER),
        (1, names::COUNTERSPELL),
        (1, names::DEFIANT_STAND),
        (1, names::TEFERI_TIME_RAVELER),
        (1, names::AGGRESSIVE_MINING),
        (12, names::ISLAND),
    ];
    let t = GameTable::new(Format::constructed(), &CARDS, [deck, deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    (s, t)
}

fn place(s: &mut State, t: &GameTable, card: &str, zone: Zone) -> Slot {
    let slot = s
        .library(Seat::P0)
        .iter()
        .copied()
        .find(|&i| s.definition_name(t, i) == card)
        .unwrap();
    s.board().place(slot, zone).unwrap();
    rederive(s, t).unwrap();
    slot
}

#[test]
fn inspection_attributes_actual_changes_in_layer_order() {
    let (mut s, t) = game();
    let angel = place(&mut s, &t, names::SERRA_ANGEL, Zone::Battlefield);
    let anthem = place(&mut s, &t, names::GLORIOUS_ANTHEM, Zone::Battlefield);
    let humility = place(&mut s, &t, names::HUMILITY, Zone::Battlefield);
    let before = s;
    let report = object_layers(&s, &t, angel).unwrap();
    assert_eq!(s, before);
    assert_eq!(report.current, *s.derived(angel));
    assert!({ report.printed.keywords }.contains(Keywords::FLYING));
    assert_eq!((report.printed.power, report.current.power), (4, 2));
    assert_eq!(report.changes.len(), 3);
    for (change, (slot, layer, field)) in report.changes.iter().zip([
        (humility, Layer::Ability, Characteristic::Keywords),
        (humility, Layer::PtSetting, Characteristic::Power),
        (anthem, Layer::PtModifying, Characteristic::Toughness),
    ]) {
        assert_eq!(change.layer, AppliedLayer::Effect(layer));
        assert!(change.changed.contains(&field));
        assert_eq!(
            change.source,
            Source::Card {
                card: s.card_really_is(slot),
                permanent: Some(slot)
            }
        );
    }
}

#[test]
fn inspection_cast_checks_timing_then_payment_then_targets() {
    let (mut s, t) = game();
    let ponder = place(&mut s, &t, names::PONDER, Zone::Hand);
    let counter = place(&mut s, &t, names::COUNTERSPELL, Zone::Hand);
    let check = |s: &State, slot, reason| {
        assert_eq!(why(s, &t, slot).unwrap(), [(Action::Cast, reason)]);
    };
    s.board().set_step(TurnStep::BeginningOfCombat);
    check(&s, ponder, Some(Failure::Timing));
    check(&s, counter, Some(Failure::Mana));
    place(&mut s, &t, names::ISLAND, Zone::Battlefield);
    place(&mut s, &t, names::ISLAND, Zone::Battlefield);
    check(&s, counter, Some(Failure::Target));
    s.board().set_step(TurnStep::PrecombatMain);
    check(&s, ponder, None);
}

#[test]
fn inspection_only_blames_a_rule_change_if_the_face_allows_the_cast() {
    let (mut s, t) = game();
    let stand = place(&mut s, &t, names::DEFIANT_STAND, Zone::Hand);
    let counter = place(&mut s, &t, names::COUNTERSPELL, Zone::Hand);
    let teferi = place(&mut s, &t, names::TEFERI_TIME_RAVELER, Zone::Battlefield);
    let opponent = s.next_player(Seat::P0);
    s.board().set_controller(teferi, opponent);
    s.board().set_step(TurnStep::BeginningOfCombat);
    rederive(&mut s, &t).unwrap();

    // Defiant Stand has to wait for attackers even without Teferi.
    assert_eq!(
        why(&s, &t, stand).unwrap(),
        [(Action::Cast, Some(Failure::Timing))]
    );
    assert_eq!(
        why(&s, &t, counter).unwrap(),
        [(Action::Cast, Some(Failure::RuleChange))]
    );
}

#[test]
fn inspection_distinguishes_an_activation_lock_from_a_tap_cost() {
    let (mut s, t) = game();
    let crypt = place(&mut s, &t, names::TORMODS_CRYPT, Zone::Battlefield);
    let check = |s: &State, reason| {
        let action = Action::Activate(ObjectAbility::Own(AbilityIx::new(0)));
        assert_eq!(why(s, &t, crypt).unwrap(), [(action, reason)]);
    };
    check(&s, None);
    s.board().set_tapped(crypt, true);
    rederive(&mut s, &t).unwrap();
    check(&s, Some(Failure::Tapped));
    place(&mut s, &t, names::NULL_ROD, Zone::Battlefield);
    check(&s, Some(Failure::RuleChange));
}

#[test]
fn inspection_distinguishes_land_timing_limit_and_permission() {
    let (mut s, t) = game();
    let island = place(&mut s, &t, names::ISLAND, Zone::Hand);
    let check = |s: &State, reason| {
        assert!(
            why(s, &t, island)
                .unwrap()
                .contains(&(Action::PlayLand, reason))
        );
    };
    check(&s, None);
    s.board().set_lands_played(Seat::P0, 1);
    check(&s, Some(Failure::LandPlayed));
    s.board().set_step(TurnStep::BeginningOfCombat);
    check(&s, Some(Failure::Timing));
    s.board().set_step(TurnStep::PrecombatMain);
    s.board().set_lands_played(Seat::P0, 0);
    let mining = place(&mut s, &t, names::AGGRESSIVE_MINING, Zone::Battlefield);
    check(&s, Some(Failure::RuleChange));
    s.board().place(mining, Zone::Graveyard).unwrap();
    s.board().place(island, Zone::Graveyard).unwrap();
    rederive(&mut s, &t).unwrap();
    check(&s, Some(Failure::Zone));
}
