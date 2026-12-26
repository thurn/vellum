//! A decision built from a state is the same whether the state is in `Small` or widened to
//! `Large`. A session widens a game the moment a call runs out of `Small`'s capacity and makes
//! the same call again in `Large` with the same answer, so a candidate one layout offers and
//! the other does not ends the game with "choice out of range".

use vellum_cards::{CARDS, names};
use vellum_engine::state::Memo;
use vellum_engine::{
    Choice, Decision, GameTable, Large, Layout, Outcome, Relayout, Replay, Scratch, StallReason,
    State, Step, next,
};
use vellum_scenario::prelude::{ME, Permanent};
use vellum_scenario::{Live, P0, Scenario};

/// The open decision of `s`, as `next` builds it, or none where `s` is in `Small` and
/// `next` ran out of its capacity, as the session widens the game for.
fn decision<L: Layout>(s: &State<L>, t: &GameTable) -> Option<Decision<L>> {
    let mut s = s.clone();
    match next(&mut s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => Some(d),
        Step::Over(Outcome::Stalled(StallReason::Capacity)) => None,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

/// The candidates of `d`, each as it reads, in order.
fn candidates<L: Layout>(d: &Decision<L>) -> Vec<String> {
    (0..d.len() as u16)
        .map(|i| format!("{:?}", d.candidates.option(Choice(i))))
        .collect()
}

/// The candidates of the open decision of `s` in `Large`, asserting that `Small` offers the
/// same ones, unless it runs out of capacity first.
fn same_when_widened(s: &State, t: &GameTable) -> Vec<String> {
    let large = candidates(&decision::<Large>(&s.widen(), t).expect("Large holds the game"));
    if let Some(small) = decision(s, t) {
        assert_eq!(candidates(&small.relayout::<Large>()), large);
    }
    large
}

/// P0's priority decision with Eldrazi Obligator ({2}{R}, devoid) and Glaring Fleshraker
/// ({2}{C}) in hand and the lands of a Legacy Eldrazi deck: two Caverns of Souls naming
/// `creature_type`, the only red, three Eldrazi Temples (whose {C}{C} pays only for a colorless
/// Eldrazi spell) and two Ancient Tombs. That is five sources of restricted mana, more than a
/// `Small` payment considers.
fn eldrazi_lands(creature_type: &'static str) -> Vec<String> {
    let scenario = Scenario::new("Eldrazi lands")
        .battlefield(
            P0,
            &[
                names::ANCIENT_TOMB,
                names::ANCIENT_TOMB,
                names::CAVERN_OF_SOULS,
                names::ELDRAZI_TEMPLE,
                names::ELDRAZI_TEMPLE,
                names::ELDRAZI_TEMPLE,
            ],
        )
        .hand(
            P0,
            &[
                names::CAVERN_OF_SOULS,
                names::ELDRAZI_OBLIGATOR,
                names::GLARING_FLESHRAKER,
            ],
        );
    let mut live = Live::new(&CARDS, &scenario).unwrap();
    live.act(ME.plays(names::CAVERN_OF_SOULS)).unwrap();
    live.act(ME.chooses_named(creature_type)).unwrap();
    // The Cavern the scenario put onto the battlefield chose nothing as it entered: it names
    // what the one played did.
    let t = live.table();
    let mut s = *live.state();
    let caverns: Vec<_> = (s.battlefield().iter().copied())
        .filter(|&slot| s.copiable(slot).name(t) == names::CAVERN_OF_SOULS)
        .collect();
    let chosen = caverns.iter().find_map(|&slot| s.chosen(slot)).unwrap();
    for slot in caverns {
        if s.chosen(slot).is_none() {
            s.remember(slot, Memo::Chosen(chosen)).unwrap();
        }
    }
    same_when_widened(&s, t)
}

/// With the Caverns naming Eldrazi, their red pays for Obligator.
#[test]
fn eldrazi_obligator_is_cast_with_caverns_naming_eldrazi() {
    assert_eq!(eldrazi_lands("Eldrazi").len(), 3, "pass and both casts");
}

/// With the Caverns naming another type, no mana pays Obligator's {R}. `Small`, which can't
/// count five sources of restricted mana, once offered the cast anyway, and the session's
/// game, widened to apply it, found it no candidate of `Large`.
#[test]
fn eldrazi_obligator_is_not_cast_with_caverns_naming_another_type() {
    assert_eq!(
        eldrazi_lands("Another creature type").len(),
        2,
        "pass and the Fleshraker"
    );
}

/// Slobad, Iron Goblin's mana pays only for artifacts, so it never pays for the ability of
/// Sustenance, an enchantment. Sacrificing Rakalite would make six {R}, more mana that remembers
/// a restriction than a `Small` pool holds. `Small` once took that for a payment it could not
/// check and offered the ability anyway, without the widening that such a guess calls for.
#[test]
fn an_enchantments_ability_is_not_offered_for_mana_that_pays_for_artifacts() {
    let scenario = Scenario::new("Sustenance beside Slobad, Iron Goblin").permanents(
        P0,
        const {
            &[
                Permanent::new(names::SLOBAD_IRON_GOBLIN),
                Permanent::new(names::RAKALITE),
                Permanent::new(names::SUSTENANCE),
                Permanent::new(names::FOREST).tapped(),
            ]
        },
    );
    let live = Live::new(&CARDS, &scenario).unwrap();
    let offered = same_when_widened(live.state(), live.table());
    assert_eq!(offered.len(), 3, "pass, Rakalite and Slobad: {offered:?}");
}
