//! Which exiled prepare spell copies a view marks for a hand row.

use vellum_cards::names::{ISLAND, SWAMP};
use vellum_engine::TurnStep;
use vellum_protocol::protocol::{Side, ZoneName};
use vellum_scenario::prelude::{P0, P1, Resolve, Scenario, advance_to};

use crate::common::views;

/// No cast permission covers a prepare spell copy, so its mark has to follow the control of the
/// permanent it belongs to, for the hand row of each seat.
#[test]
fn each_prepare_spell_copy_follows_the_controller_of_its_creature() {
    use vellum_cards::names::{ADVENTUROUS_EATER_HAVE_A_BITE, OKO_THIEF_OF_CROWNS};
    use vellum_cards::props::Prop;
    use vellum_scenario::prelude::{CounterKind, ME, Permanent, THEM};

    const BOARD: Scenario = Scenario::new("two prepared creatures, one of them stolen")
        .hand(P0, &[ADVENTUROUS_EATER_HAVE_A_BITE; 2])
        .battlefield(P0, &[SWAMP; 6])
        .permanents(
            P1,
            &[Permanent::new(OKO_THIEF_OF_CROWNS).counters(CounterKind::Loyalty, 6)],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[SWAMP; 2])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.casts("Adventurous Eater"),
            Resolve,
            ME.casts("Adventurous Eater"),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(OKO_THIEF_OF_CROWNS, 2),
            THEM.targets("Adventurous Eater"),
            Resolve,
            THEM.controls("Adventurous Eater", 1),
        ]);
    let frames = views(&BOARD, |_, _, _| {});
    let view = frames.last().unwrap();
    let marks = |seat: usize| {
        let mut marks: Vec<_> = (view[seat].objects.iter())
            .filter(|o| o.zone == ZoneName::Exile)
            .map(|o| (o.castable_from_exile, o.opponent_exile_player))
            .collect();
        marks.sort_by_key(|&(mine, _)| mine);
        marks
    };
    let theirs = (false, Some(Side::OPPONENT));
    assert_eq!(marks(0), [theirs, (true, None)]);
    assert_eq!(marks(1), [theirs, (true, None)]);
}
