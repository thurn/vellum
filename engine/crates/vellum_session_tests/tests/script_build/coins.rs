//! Coins of which only the face matters, as both seats see them: heads or tails, with the
//! permanent each was flipped for.

use vellum_cards::props::Prop;
use vellum_cards::{names, tokens};
use vellum_scenario::prelude::{ME, P0, P1, Permanent, Resolve, Scenario};
use vellum_session::protocol::GameEvent;
use vellum_session::script::{Act, Notice};

use crate::common;

/// Three identical tokens, which share a stack until the coins tell them apart, and a card.
const COINS_FOR_TOKENS: &Scenario =
    &Scenario::new("Rakdos flips a coin for each of three tokens and a creature card")
        .seed(1)
        .hand(P0, &[names::RAKDOS_THE_SHOWSTOPPER])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .permanents(P1, &[Permanent::token(tokens::HUMAN_TOKEN); 3])
        .battlefield(P1, &[Prop::Vanilla])
        // A deck must hold a card that makes the tokens.
        .library(P1, &[names::ADELINE_RESPLENDENT_CATHAR])
        .actions(&[ME.casts(names::RAKDOS_THE_SHOWSTOPPER), Resolve, Resolve]);

/// A token whose coin came up tails is destroyed in the same view, and the banner still names it.
#[test]
fn each_coin_of_rakdos_names_its_creature() {
    let views = common::views(COINS_FOR_TOKENS, |_, _, _| {});
    for seat in [0, 1] {
        let mut named = Vec::new();
        let (mut shown, mut told) = (Vec::new(), Vec::new());
        for view in views.iter().map(|seats| &seats[seat]) {
            let script = view.script.as_ref().expect("a view's script");
            for step in script.beats.iter().flatten() {
                match &step.act {
                    Act::Announce {
                        notice: Notice::CoinFace { heads, about, .. },
                    } => {
                        named.push(about.clone().expect("the coin is for a creature"));
                        shown.push(*heads);
                    }
                    Act::Announce {
                        notice: Notice::Coin { .. },
                    } => panic!("nobody wins or loses the flip"),
                    _ => {}
                }
            }
            told.extend(view.events.iter().filter_map(|event| match event {
                GameEvent::CoinFace { heads, about, .. } => {
                    assert!(about.is_some());
                    Some(*heads)
                }
                _ => None,
            }));
        }
        named.sort_unstable();
        let mut creatures = [tokens::HUMAN_TOKEN; 4].map(str::to_owned);
        creatures[3] = Prop::Vanilla.to_owned();
        creatures.sort_unstable();
        assert_eq!(named, creatures);
        assert_eq!(shown, told);
        assert!(shown.contains(&true) && shown.contains(&false), "{shown:?}");
    }
}
