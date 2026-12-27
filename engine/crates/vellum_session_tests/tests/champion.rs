//! Champion asks once, over the permanents that may be exiled. Its question names them, and the
//! ability that says what declining does stays in view beside it.

use crate::play::Play;
use vellum_cards::names::{
    GRIZZLY_BEARS, LIGHTNING_CRAFTER, MOGG_FANATIC, MOUNTAIN, PLAINS, RAGING_GOBLIN,
    SWORDS_TO_PLOWSHARES, UNSTOPPABLE_ASH,
};
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Kind, Side, StackItem, ZoneName};

const CHAMPION: Scenario = Scenario::new("champion with two Goblins and a Bear")
    .hand(P0, &[LIGHTNING_CRAFTER])
    .battlefield(
        P0,
        &[
            RAGING_GOBLIN,
            MOGG_FANATIC,
            GRIZZLY_BEARS,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
        ],
    )
    .library(P0, &[MOUNTAIN, MOUNTAIN])
    .library(P1, &[MOUNTAIN, MOUNTAIN]);

fn asked() -> Play {
    let mut play = Play::scenario(&CHAMPION);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    assert!(play.decision().prompt.is(Purpose::ExileCost));
    play
}

#[test]
fn the_question_names_what_may_be_exiled_and_declining_sacrifices_the_champion() {
    let mut play = asked();
    let open = play.prompt();
    assert!(open.contains("Exile a Goblin or Shaman?"), "{open}");
    assert!(open.contains("decline[Decline]"), "{open}");
    let Some(StackItem::Ability { text, .. }) = &play.decision().resolving else {
        panic!("the ability that asks is shown");
    };
    assert_eq!(
        text.as_deref(),
        Some(
            "When this enters, sacrifice it unless you exile another Goblin or Shaman you control."
        )
    );
    // Neither a creature of another type nor the champion itself is lit.
    for name in [GRIZZLY_BEARS, LIGHTNING_CRAFTER] {
        let other = play.named(name, ZoneName::Battlefield, Side::YOU)[0];
        assert_eq!(play.on(other).as_deref(), Some(open.as_str()), "{name}");
    }
    let champion = play.named(LIGHTNING_CRAFTER, ZoneName::Battlefield, Side::YOU)[0];
    assert_eq!(play.press(ButtonId::Decline), None);
    assert_eq!(play.object(champion).zone, ZoneName::Graveyard);
}

#[test]
fn one_of_the_permanents_is_picked_on_the_table_and_exiled() {
    let mut play = asked();
    let goblin = play.named(RAGING_GOBLIN, ZoneName::Battlefield, Side::YOU)[0];
    let picked = play.on(goblin).expect("selection waits for Submit");
    assert!(picked.contains("confirm[Submit 1]"), "{picked}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert_eq!(play.object(goblin).zone, ZoneName::Exile);
    let champion = play.named(LIGHTNING_CRAFTER, ZoneName::Battlefield, Side::YOU);
    assert_eq!(champion.len(), 1);
}

/// Champion's one paragraph says both of its abilities, so the ability that returns the card
/// belongs to it and not to the paragraph after it, "Whenever a creature you control becomes
/// blocked". Its own words are shown, because the card has them only in reminder text.
#[test]
fn the_ability_that_returns_the_card_says_so() {
    use vellum_scenario::prelude::{ME, Resolve};
    use vellum_session::script::Act;

    const LEAVES: Scenario = Scenario::new("a champion with another trigger leaves")
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[UNSTOPPABLE_ASH, PLAINS])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[ME.casts(SWORDS_TO_PLOWSHARES), Resolve, Resolve]);
    let frames = crate::common::views(&LEAVES, |_, _, _| {});
    let shown: Vec<_> = (frames.iter())
        .filter_map(|frame| frame[0].script.as_ref())
        .flat_map(|script| script.beats.iter().flatten())
        .filter_map(|step| match &step.act {
            Act::Emerge {
                item: StackItem::Ability { nth, text, .. },
                ..
            } => Some((*nth, text.clone())),
            _ => None,
        })
        .collect();
    let returns = "When this leaves the battlefield, return the exiled card to the battlefield \
                   under its owner's control.";
    assert_eq!(shown, [(0, Some(returns.to_owned()))]);
}
