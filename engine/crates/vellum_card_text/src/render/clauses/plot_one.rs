//! "Look at the top three cards of your library. You may exile a nonland card from among them.
//! If you do, it becomes plotted. Put the rest into your hand."

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::number;
use crate::effect::{Amount, Condition, Effect, Objects, Players};

impl Ctx {
    /// The look, the choice and the two ways the rest reach the hand, one card fewer of the
    /// top of the library where one was exiled (CR 702.170a: a plotted card is in exile).
    pub(in crate::render) fn plot_one_of_top(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::LookAt {
                player: Players::You,
                cards,
            },
            Effect::Choose {
                player: Players::You,
                among: Objects::Matching(among, filter),
                optional: true,
                ..
            },
            Effect::If {
                condition: Condition::Did,
                then:
                    Effect::Sequence(
                        [
                            Effect::Exile(Objects::Those),
                            permit @ Effect::PermitCast { .. },
                            Effect::ReturnToHand(fewer),
                        ],
                    ),
                otherwise: Some(Effect::ReturnToHand(all)),
            },
        ] = effects
        else {
            return None;
        };
        let Objects::LibraryTop {
            count: &Amount::Fixed(looked),
            ..
        } = *cards
        else {
            return None;
        };
        let Objects::LibraryTop {
            count: &Amount::Fixed(rest),
            ..
        } = *fewer
        else {
            return None;
        };
        if **among != *cards || *all != *cards || Some(rest) != looked.checked_sub(1) {
            return None;
        }
        let one = self
            .noun(*filter, Kind::Card(None))
            .indefinite(Kind::Card(None));
        let mut clauses = vec![
            format!("look at the top {} cards of your library", number(looked)),
            format!("you may exile {one} from among them"),
        ];
        let mut then = self.effect(permit);
        super::super::clauses::prefix(&mut then, "if you do, ");
        clauses.extend(then);
        clauses.push("put the rest into your hand".to_owned());
        self.may = true;
        Some(clauses)
    }
}
