//! "Select Cost", the number prompt of how many of a cost's Phyrexian symbols are paid with
//! 2 life, answered by clicks on the symbols alone: each click switches one symbol between
//! mana and life, a symbol switches only to a count the decision offers, and the button
//! answers with the count.

use crate::play;

use play::Play;
use vellum_cards::names::{
    DISMEMBER, DREAD_SHADE, KRRIK_SON_OF_YAWGMOTH, MAHAMOTI_DJINN, SWAMP, ZHAO_RUTHLESS_ADMIRAL,
};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, Click};
use vellum_session::protocol::{Candidate, Side, ZoneName};

/// The human's main phase with Dismember to cast at the opposing Djinn, the only creature,
/// with `swamps` Swamps and `life` life.
const fn dismember(swamps: &'static [&'static str], life: i16) -> Scenario {
    Scenario::new("select cost")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[DISMEMBER])
        .battlefield(P0, swamps)
        .battlefield(P1, &[MAHAMOTI_DJINN])
        .life(P0, life)
}

/// A click on a Phyrexian symbol: the symbol at `index` of the cost, counting "{1}".
const fn symbol(index: u16) -> Click {
    Click::Entry { index }
}

/// Opens "Select Cost" by casting Dismember in `scenario`.
fn select_cost(scenario: &Scenario) -> Play {
    let mut play = Play::scenario(scenario);
    let card = play.named(DISMEMBER, ZoneName::Hand, Side::YOU)[0];
    play.on(card);
    play
}

/// The prompt as text, at `value` of `values`, with the cost after it.
fn shown(value: u8, values: &str, cost: &str) -> String {
    format!(
        "number phyrexian-cost: Select Cost\n\
         number {value} of {values} cost {{1}} {cost}\n\
         confirm[Done]* cancel[Cancel]\n"
    )
}

/// Each click switches the symbol clicked, whichever it is, and a click on the "{1}" does
/// nothing. "Done" answers with how many are paid with life, as the count picked at once
/// does: Dismember costs {1} and 4 life.
#[test]
fn each_click_switches_one_symbol_and_done_pays_the_count() {
    let swamps: &[&str] = &[SWAMP, SWAMP, SWAMP];
    let mut play = select_cost(&dismember(swamps, 20));
    assert_eq!(play.prompt(), shown(0, "0 1 2", "{B/P} {B/P}"));
    let second = shown(1, "0 1 2", "{B/P} {B/P}=life");
    assert_eq!(play.click(symbol(2)).as_deref(), Some(second.as_str()));
    let both = shown(2, "0 1 2", "{B/P}=life {B/P}=life");
    assert_eq!(play.click(symbol(1)).as_deref(), Some(both.as_str()));
    assert_eq!(play.click(symbol(0)).as_deref(), Some(both.as_str()));
    let first = shown(1, "0 1 2", "{B/P}=life {B/P}");
    assert_eq!(play.click(symbol(2)).as_deref(), Some(first.as_str()));
    assert_eq!(play.click(symbol(2)).as_deref(), Some(both.as_str()));

    let mut picked = Play::scenario(&dismember(swamps, 20));
    let card = picked.named(DISMEMBER, ZoneName::Hand, Side::YOU)[0];
    picked.on(card);
    picked.follow(|c| *c == Candidate::Number { n: 2 });
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert_eq!(play.game.state(), picked.game.state());
    assert_eq!(play.game.replay().log, picked.game.replay().log);
}

/// A symbol switches only to a count the player can pay: with 3 life, one symbol may be paid
/// with life but not both, so once one is, the other is marked as one no click switches, and a
/// click on it does nothing. With two Swamps the cost needs at least one symbol paid with life,
/// so the prompt opens with the first so paid, and that one cannot switch back while the
/// other is paid with mana.
#[test]
fn a_symbol_switches_only_to_a_count_the_player_can_pay() {
    let mut play = select_cost(&dismember(&[SWAMP, SWAMP, SWAMP], 3));
    assert_eq!(play.prompt(), shown(0, "0 1", "{B/P} {B/P}"));
    let one = shown(1, "0 1", "{B/P}=life {B/P}!");
    assert_eq!(play.click(symbol(1)).as_deref(), Some(one.as_str()));
    assert_eq!(play.click(symbol(2)).as_deref(), Some(one.as_str()));

    let mut play = select_cost(&dismember(&[SWAMP, SWAMP], 20));
    assert_eq!(play.prompt(), shown(1, "1 2", "{B/P}=life! {B/P}"));
    let both = shown(2, "1 2", "{B/P}=life {B/P}=life");
    assert_eq!(play.click(symbol(2)).as_deref(), Some(both.as_str()));
}

/// A rule that lets life pay for {B} makes a switch of each symbol with a black half, though
/// none is Phyrexian: Dread Shade's three, and Zhao's two hybrid ones but not its {2}.
#[test]
fn a_rule_about_a_color_makes_a_switch_of_each_of_its_symbols() {
    const SHADE: Scenario = Scenario::new("select cost under K'rrik")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[DREAD_SHADE, ZHAO_RUTHLESS_ADMIRAL])
        .battlefield(P0, &[KRRIK_SON_OF_YAWGMOTH, SWAMP, SWAMP, SWAMP]);
    let cast = |card| {
        let mut play = Play::scenario(&SHADE);
        let slot = play.named(card, ZoneName::Hand, Side::YOU)[0];
        play.on(slot);
        play
    };
    let shown = |value: u8, values: &str, cost: &str| {
        format!(
            "number phyrexian-cost: Select Cost\n\
             number {value} of {values} cost {cost}\n\
             confirm[Done]* cancel[Cancel]\n"
        )
    };
    let mut play = cast(DREAD_SHADE);
    assert_eq!(play.prompt(), shown(0, "0 1 2 3", "{B} {B} {B}"));
    let one = shown(1, "0 1 2 3", "{B} {B}=life {B}");
    assert_eq!(play.click(symbol(1)).as_deref(), Some(one.as_str()));

    let mut play = cast(ZHAO_RUTHLESS_ADMIRAL);
    let open = shown(1, "1 2", "{2} {B/R}=life! {B/R}");
    assert_eq!(play.prompt(), open);
    assert_eq!(play.click(symbol(0)).as_deref(), Some(open.as_str()));
}
