//! What an agent that chooses between two piles may read of the face-down one
//! ([`vellum_card::Taken::FaceDownPile`]): nothing. A search deals those cards at random from the
//! ones it does not know, and the piles and the question stay the same.

use vellum_cards::CARDS;
use vellum_engine::card::Purpose;
use vellum_engine::rng::SplitMix64;
use vellum_engine::{Observation, Replay, Scratch, Slot, Step, next};

/// The player who chooses knows the three face-up cards and neither of the two face-down ones.
/// Each state dealt for them has the same slots in the face-down pile and asks the same question,
/// and some of them have another card there.
#[test]
fn a_face_down_pile_is_dealt_anew_for_the_player_who_chooses() {
    let piles = &vellum_cards::library::piles::CURATORS[0];
    let mut rng = SplitMix64::new(3);
    let (mut reached, mut other_cards) = (0, 0);
    vellum_scenario::visit(&CARDS, piles, |t, s, d| {
        if d.prompt.purpose != Purpose::ChoosePile {
            return;
        }
        reached += 1;
        let looked: Vec<Slot> = (s.library_cards_from_top(s.next_player(d.player)))
            .take(usize::from(d.prompt.count))
            .collect();
        for &slot in &looked {
            assert_eq!(s.knows(d.decider, slot), !d.about.contains(slot));
        }
        for _ in 0..16 {
            let mut dealt = Observation::new(s, d.decider).determinize(t, &mut rng);
            other_cards += (looked.iter())
                .filter(|&&slot| dealt.card_behind(slot) != s.card_behind(slot))
                .count();
            match next(&mut dealt, t, &mut Scratch::new(), &mut Replay) {
                Step::Decide(again) => assert_eq!(again, *d),
                Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
            }
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reached, 1);
    assert!(other_cards > 0, "a face-down card was never another card");
}
