//! Clauses that return cards chosen as the instruction is followed, untargeted: "return up to two
//! creature cards with total mana value 4 or less from your graveyard to the battlefield".

use super::super::Ctx;
use super::super::filters::Kind;
use crate::effect::{Amount, Effect, Objects, PickLimit, Players};
use crate::{ChosenKind, Filter, Zone};

impl Ctx {
    /// "Mill that many cards. You may put a Saga card and/or a land card from among them onto
    /// the battlefield."
    pub(super) fn one_of_each_from_milled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            mill @ Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::ChooseCards {
                player: Players::You,
                among: Objects::Matching(&Objects::Those, Filter::AnyOf(kinds)),
                limit: PickLimit::OneOfEach,
                ..
            },
            Effect::ReturnToBattlefield(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(&mill);
        let cards = self.one_of_each_kind(kinds, "and/or");
        clauses.push(format!(
            "you may put {cards} from among them onto the battlefield"
        ));
        Some(clauses)
    }

    /// "Return a nonland card of an opponent's choice from your graveyard to your hand": the
    /// controller chooses the opponent, and that player chooses the card, as the instruction is
    /// followed.
    pub(super) fn opponents_choice_returned(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            mill @ Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Opponent,
                among: None,
            },
            Effect::Choose {
                player: Players::Chosen,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &Players::You,
                        filter,
                    },
                optional: false,
                hidden: false,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(&mill);
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        clauses.push(format!(
            "return {card} of an opponent's choice from your graveyard to your hand"
        ));
        Some(clauses)
    }

    /// "Return a creature card and a land card from your graveyard to your hand": one card of
    /// each kind, as many as there are, chosen as the instruction is followed.
    pub(super) fn most_of_each_returned(
        &mut self,
        choose: &Effect,
        act: &Effect,
    ) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::Matching(
                        &Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            players: &Players::You,
                            filter: Filter::Any,
                        },
                        Filter::AnyOf(kinds),
                    ),
                limit: PickLimit::MostOfEach,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
        ) = (choose, act)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(Players::You, ("return", "returns"), |c| {
            let cards = c.one_of_each_kind(kinds, "and");
            format!("{cards} from your graveyard to your hand")
        }))
    }

    /// What a total of [`PickLimit::UpToTotal`] is said as: its number, or "X" and the clause
    /// that says what X is.
    pub(in crate::render) fn total_bound(&mut self, total: Amount) -> (String, String) {
        match total {
            Amount::Fixed(n) => (n.to_string(), String::new()),
            _ => (
                "X".to_owned(),
                format!(", where X is {}", self.amount(total)),
            ),
        }
    }

    /// "Return up to two creature cards with total mana value 4 or less from your graveyard to the
    /// battlefield": cards of your own graveyard chosen as the instruction is followed.
    pub(super) fn up_to_total_returned(&mut self, choose: &Effect, act: &Effect) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &Players::You,
                        filter,
                    },
                count,
                limit: PickLimit::UpToTotal(stat, total),
                ..
            },
            act,
        ) = (choose, act)
        else {
            return None;
        };
        let to = match act {
            Effect::ReturnToBattlefield(Objects::Those) => "the battlefield",
            Effect::ReturnToHand(Objects::Those) => "your hand",
            _ => return None,
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(Players::You, ("return", "returns"), |c| {
            let kind = Kind::Card(None);
            let noun = c.noun(filter, kind);
            // The most there can be is no limit at all: "any number of".
            let cards = if count == crate::Amount::Fixed(u8::MAX) {
                format!("any number of {}", noun.plural(kind))
            } else {
                let counted = c.count_of(count, &noun.singular(kind), &noun.plural(kind));
                format!("up to {counted}")
            };
            let (bound, where_x) = c.total_bound(*total);
            let stat = stat.name();
            format!(
                "{cards} with total {stat} {bound} or less from your graveyard to {to}{where_x}"
            )
        }))
    }

    /// "Return any number of cards with different mana values from your graveyard to your hand":
    /// cards of your own graveyard chosen with pairwise distinct values of a quality.
    pub(super) fn distinct_returned(&mut self, choose: &Effect, act: &Effect) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &Players::You,
                        filter,
                    },
                limit: PickLimit::Distinct(quality),
                ..
            },
            Effect::ReturnToHand(Objects::Those),
        ) = (choose, act)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        let quality = quality.singular();
        Some(format!(
            "return any number of {cards} with different {quality}s from your graveyard to your \
             hand"
        ))
    }
}
