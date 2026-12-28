//! "Choose exactly two creatures you control", of an effect that does nothing with fewer.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{keywords, list, number};
use crate::continuous::{Duration, Modification, PtSigns};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, PickLimit, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "Choose exactly two creatures you control. You draw X cards and the chosen creatures get
    /// +X/+X and gain trample until end of turn, where X is the difference between the chosen
    /// creatures' powers." The effect asks first whether there are that many to choose. What the
    /// chosen creatures get comes before the draw in the definition, because the instruction after
    /// a draw acts on the cards drawn, and X is found before either.
    pub(super) fn exactly_chosen(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Compare(Amount::Count(counted), Comparison::AtLeast, Amount::Fixed(least)),
            &Effect::Sequence(
                [
                    Effect::ChooseCards {
                        player: Players::You,
                        among,
                        count: Amount::Fixed(count),
                        limit: PickLimit::Exactly,
                        ..
                    },
                    Effect::WithSavedCount(
                        saved,
                        Effect::Sequence(
                            [
                                Effect::Modify {
                                    objects: Objects::Those,
                                    modifications:
                                        [
                                            Modification::ModifyPtBy {
                                                power: Amount::Carried,
                                                toughness: Amount::Carried,
                                                signs: PtSigns::Plus,
                                            },
                                            Modification::AddKeywords(gained),
                                        ],
                                    duration: Duration::EndOfTurn,
                                },
                                Effect::Draw {
                                    player: Players::You,
                                    count: Amount::Carried,
                                },
                            ],
                        ),
                    ),
                ],
            ),
            None,
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        if counted != among || least != *count {
            return None;
        }
        let kind = Kind::Permanent;
        let chosen = kind_of_objects(*among)?;
        let chosen = self.noun(chosen, kind).plural(kind);
        let gained = list(&keywords(*gained), "and");
        let x = self.amount(**saved);
        Some(vec![
            format!("choose exactly {} {chosen}", number(*count)),
            format!(
                "you draw X cards and the chosen creatures get +X/+X and gain {gained} until end \
                 of turn, where X is {x}"
            ),
        ])
    }
}

/// The filter of the permanents that `objects` are, where they are those one accepts.
const fn kind_of_objects(objects: Objects) -> Option<Filter> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter,
    } = objects
    {
        Some(filter)
    } else {
        None
    }
}
