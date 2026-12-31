//! What the players see while one of them chooses a sticker and pays tickets for it, and after the
//! object with the sticker leaves.

use vellum_card::{CounterKind, Purpose, SheetId, TurnStep};
use vellum_cards::names::{
    GRIZZLY_BEARS, HILL_GIANT, ISLAND, MOUNTAIN, SHOCK, TICKETOMATON, UNSUMMON,
};
use vellum_scenario::Counters;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario};
use vellum_session::prompt::{ButtonId, Click, ModeOption, ShapeBody};
use vellum_session::protocol::{Candidate, DesignationView, PlayerView, Side, StackItem, ZoneName};

use crate::common::{english, views};
use crate::play::{Play, card};

/// "Eldrazi Guacamole Tightrope", "Trendy Circus Pirate" and "Night Brushwagg Ringmaster".
const SHEETS: &[SheetId] = &[SheetId::new(1), SheetId::new(2), SheetId::new(3)];
const TICKET: &[Counters] = &[Counters {
    kind: CounterKind::Ticket,
    count: 1,
}];
/// Sheet 2's 5/1, for two tickets.
const FIVE_ONE: (u8, u8) = (2, 8);

fn tickets(view: &PlayerView, side: Side) -> i64 {
    (view.players.at(side).named_counters.iter())
        .find(|counter| counter.name == "ticket")
        .map_or(0, |counter| counter.count)
}

/// The number of the sheet and the slot of every sticker on an object in `view`.
fn placed(view: &PlayerView) -> Vec<(u8, u8)> {
    (view.objects.iter())
        .flat_map(|object| &object.designations)
        .filter_map(|designation| match *designation {
            DesignationView::Sticker { sheet, slot } => Some((sheet, slot)),
            _ => None,
        })
        .collect()
}

fn options(play: &Play) -> &[ModeOption] {
    let prompt = &play.decision().prompt;
    assert_eq!(prompt.purpose, Purpose::ChooseSticker);
    let ShapeBody::Mode { selection, .. } = &prompt.body else {
        panic!("a sticker is chosen from modes: {:?}", prompt.body);
    };
    &selection.as_ref().expect("the stickers").options
}

/// Whether the sticker in `slot` of sheet `number` can be chosen, and whether it is used.
fn offered(play: &Play, (number, slot): (u8, u8)) -> (bool, bool) {
    let option = (options(play).iter())
        .find(|option| {
            option
                .sticker
                .is_some_and(|s| (s.sheet, s.slot) == (number, slot))
        })
        .expect("every sticker of the sheet is shown");
    (option.candidate.is_some(), option.sticker.unwrap().used)
}

/// Casts the Ticketomaton in hand, answers its ability's first question with the Grizzly Bears.
fn cast_and_pick_bears(play: &mut Play) {
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert_eq!(play.decision().prompt.purpose, Purpose::StickerObject);
    pick_bears(play);
}

fn pick_bears(play: &mut Play) {
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::YOU)[0];
    play.click(Click::On { on: card(bears) });
    if play.decision().prompt.purpose == Purpose::StickerObject {
        play.press(ButtonId::Confirm);
    }
}

fn press_sticker(play: &mut Play, (number, slot): (u8, u8)) {
    let index = (options(play).iter())
        .find(|option| {
            option
                .sticker
                .is_some_and(|s| (s.sheet, s.slot) == (number, slot))
        })
        .and_then(|option| option.candidate)
        .expect("the sticker is offered");
    play.press(ButtonId::Option { index });
}

#[test]
fn back_changes_the_object_and_only_a_chosen_sticker_is_paid_for() {
    const BOARD: Scenario = Scenario::new("Two robots, two tickets in all for the first")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[TICKETOMATON, TICKETOMATON])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .player_counters(P0, TICKET)
        .sticker_sheets(P0, SHEETS)
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4]);
    let mut play = Play::scenario(&BOARD);
    cast_and_pick_bears(&mut play);

    let prompt = &play.decision().prompt;
    assert_eq!(english(&prompt.subtitle), "You have 2 tickets.");
    let buttons: Vec<_> = (prompt.buttons.iter())
        .filter(|button| !matches!(button.id, ButtonId::Option { .. }))
        .map(|button| (button.id, english(&button.label)))
        .collect();
    assert_eq!(
        buttons,
        [
            (ButtonId::Back, "Back".to_owned()),
            (ButtonId::Confirm, "Done".to_owned())
        ]
    );
    // Two tickets pay for a 5/1 but not for sheet 3's 10/10, which stays in its place.
    assert_eq!(offered(&play, FIVE_ONE), (true, false));
    assert_eq!(offered(&play, (3, 9)), (false, false));

    play.view = play
        .game
        .undo()
        .expect("the choice of the object is taken back");
    assert_eq!(play.decision().prompt.purpose, Purpose::StickerObject);
    assert_eq!(
        (tickets(&play.view, Side::YOU), placed(&play.view)),
        (2, vec![])
    );

    pick_bears(&mut play);
    press_sticker(&mut play, FIVE_ONE);
    assert_eq!(tickets(&play.view, Side::YOU), 0);
    assert_eq!(placed(&play.view), [FIVE_ONE]);

    // The sticker on the Bears stays in its place in the next question, and nobody can choose it.
    cast_and_pick_bears(&mut play);
    assert_eq!(
        english(&play.decision().prompt.subtitle),
        "You have 1 ticket."
    );
    assert_eq!(offered(&play, FIVE_ONE), (false, true));
    play.press(ButtonId::Confirm);
    assert_eq!(tickets(&play.view, Side::YOU), 1);
    assert_eq!(placed(&play.view), [FIVE_ONE]);
}

/// Both see the sheets, the tickets and the sticker, which is on no object once its creature is in
/// a hand.
#[test]
fn both_seats_see_the_sheets_and_a_sticker_until_its_creature_is_in_a_hand() {
    const PLAYED: Scenario = Scenario::new("A stickered creature goes to its owner's hand")
        .hand(P0, &[TICKETOMATON, UNSUMMON])
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND])
        .player_counters(P0, TICKET)
        .sticker_sheets(P0, SHEETS)
        .actions(&[
            ME.casts(TICKETOMATON),
            Resolve,
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.puts_sticker(1, FIVE_ONE.1),
            ME.casts(UNSUMMON),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
        ]);
    for seat in [0, 1] {
        let whose = Side::new(seat);
        let mut seen: Vec<(i64, Vec<(u8, u8)>)> = Vec::new();
        for pair in &views(&PLAYED, |_, _, _| {}) {
            let view = &pair[usize::from(seat)];
            assert_eq!(view.players.at(whose).sticker_sheets, [1, 2, 3]);
            seen.push((tickets(view, whose), placed(view)));
        }
        seen.dedup();
        assert_eq!(seen, [(1, vec![]), (0, vec![FIVE_ONE]), (0, vec![])]);
    }
}

/// The ability of a sticker on a creature that died is shown as that creature's, not as an ability
/// of a card named after the sheet.
#[test]
fn both_seats_see_a_dead_creatures_sticker_ability_as_the_creatures() {
    const PLAYED: Scenario = Scenario::new("A creature with sheet 25's second ability dies")
        .hand(P0, &[TICKETOMATON, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .player_counters(
            P0,
            &[Counters {
                kind: CounterKind::Ticket,
                count: 8,
            }],
        )
        .sticker_sheets(P0, &[SheetId::new(25)])
        .actions(&[
            ME.casts(TICKETOMATON),
            Resolve,
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.puts_sticker(0, 7),
            ME.casts(SHOCK),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            ME.targets(HILL_GIANT),
        ]);
    let history = views(&PLAYED, |_, _, _| {});
    for view in history.last().expect("the last action's views") {
        let names: Vec<_> = (view.stack.iter())
            .map(|item| match item {
                StackItem::Ability { name, .. } => name.as_str(),
                other @ StackItem::Spell { .. } => {
                    panic!("only the sticker's ability is on the stack: {other:?}")
                }
            })
            .collect();
        assert_eq!(names, [GRIZZLY_BEARS]);
    }
}
