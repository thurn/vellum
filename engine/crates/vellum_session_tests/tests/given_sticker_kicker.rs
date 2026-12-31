//! What the player is shown of a sticker kicker that a permanent gives their spells: the ways to cast
//! that name it, the question of the sticker, and the whole position that comes back when the cast is
//! taken back there.

use vellum_card::{CounterKind, Purpose, SheetId, StickerId};
use vellum_cards::names::{FOREST, GRIZZLY_BEARS, PLAINS, WICKER_PICKER};
use vellum_engine::TurnStep;
use vellum_scenario::{Counters, P0, P1, Scenario};
use vellum_session::protocol::{Candidate, PaidCost, StackItem};

use crate::common::english;
use crate::play::Play;

const START: Scenario = Scenario::new("two Wicker Pickers and a creature to kick")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[GRIZZLY_BEARS])
    .battlefield(
        P0,
        &[WICKER_PICKER, WICKER_PICKER, FOREST, FOREST, FOREST, FOREST],
    )
    .player_counters(
        P0,
        &[Counters {
            kind: CounterKind::Ticket,
            count: 2,
        }],
    )
    .sticker_sheets(P0, &[SheetId::new(1)])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

fn labels(play: &Play) -> Vec<String> {
    (play.decision().candidates.iter())
        .map(|candidate| english(&candidate.label))
        .collect()
}

fn begin(costs: &[u8]) -> Play {
    let mut play = Play::scenario(&START);
    play.choose(|c| matches!(c, Candidate::Cast { costs: paid, .. } if paid == costs));
    play
}

#[test]
fn each_way_to_cast_names_the_sticker_kickers_it_pays() {
    let play = Play::scenario(&START);
    let casts: Vec<_> = (labels(&play).into_iter())
        .filter(|label| label.starts_with("Cast"))
        .collect();
    assert_eq!(
        casts,
        [
            "Cast Grizzly Bears",
            "Cast Grizzly Bears with sticker kicker {1}",
            "Cast Grizzly Bears with sticker kicker {1} with sticker kicker {1}",
        ]
    );
}

#[test]
fn a_spell_with_sticker_kicker_has_one_tag() {
    let play = begin(&[0, 1]);
    let tagged = (play.view.stack.iter()).any(
        |item| matches!(item, StackItem::Spell { paid, .. } if paid == &[PaidCost::StickerKicker]),
    );
    assert!(tagged);
}

/// CR 601.2: "the game returns to the moment before the casting of that spell was proposed". The
/// mana, the ticket of each payment and a sticker already bought all come back.
#[test]
fn cancelling_at_the_second_sticker_restores_the_whole_position() {
    let before = Play::scenario(&START).view;
    let mut play = begin(&[0, 1]);
    // The last sticker of the sheet that three tickets buy.
    let last = u64::from(Purpose::sticker_option(StickerId { sheet: 0, slot: 9 }));
    play.choose(|c| matches!(c, Candidate::Number { n } if *n == last));
    assert_ne!(play.view.players, before.players, "a ticket was spent");
    assert_eq!(play.view.stack.len(), 1);
    play.view = play.game.cancel().expect("the cast is not finished");
    assert_eq!(play.view.players, before.players);
    assert_eq!(play.view.objects, before.objects);
    assert!(play.view.stack.is_empty());
    assert_eq!(labels(&play), labels(&Play::scenario(&START)));
}

/// CR 123.8: a sticker sets the power and toughness of a creature spell too, so the card on the stack
/// must not show the numbers it prints.
#[test]
fn a_stickered_spell_shows_the_size_of_its_sticker_on_the_stack() {
    let mut play = begin(&[0, 1]);
    let large = u64::from(Purpose::sticker_option(StickerId { sheet: 0, slot: 9 }));
    play.choose(|c| matches!(c, Candidate::Number { n } if *n == large));
    let StackItem::Spell { slot, .. } = play.view.stack[0] else {
        panic!("the spell is on the stack");
    };
    let spell = (play.view.objects.iter())
        .find(|object| object.slot == slot)
        .expect("the view has the spell");
    let size = spell.pt.expect("a sticker sets its size");
    assert_eq!((size.power, size.toughness), (5, 3));
}
