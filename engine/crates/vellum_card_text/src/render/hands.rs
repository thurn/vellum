//! A player's hand revealed, and cards chosen from it.

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// A player reveals their hand, or has it looked at, then someone chooses a card to
    /// discard or exile.
    #[allow(
        clippy::too_many_lines,
        reason = "one shape of instructions and each wording of what follows the choice"
    )]
    pub(super) fn revealed_hand_choose(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            shown @ (Effect::Reveal(Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter: crate::Filter::Any,
            })
            | Effect::LookAt {
                cards:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players,
                        filter: crate::Filter::Any,
                    },
                ..
            }),
            Effect::Choose {
                player,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: from,
                        filter,
                    },
                optional,
                hidden: false,
                ..
            },
            action,
            ..,
        ] = effects
        else {
            return None;
        };
        if players == from
            && matches!(action, Effect::ExileUntilThisLeaves(Objects::Those))
            && let Effect::LookAt {
                player: looks,
                cards,
            } = *shown
        {
            return Some(self.held_until_this_leaves(
                (looks, cards),
                (*player, *optional),
                *filter,
            ));
        }
        let exile = matches!(action, Effect::Exile(Objects::Those));
        // "You may choose a nonland card from it. If you do, exile that card."
        let exile_if_chosen = *optional
            && matches!(
                action,
                Effect::If {
                    condition: Condition::Did,
                    then: Effect::Exile(Objects::Those) | Effect::ExileLinked(Objects::Those),
                    otherwise: None,
                }
            );
        // "You may choose a nonland card from it. If you do, they discard it. Otherwise, ...".
        let discard_if_chosen = if let Effect::If {
            condition: Condition::Did,
            then: Effect::DiscardCards(Objects::Those),
            otherwise,
        } = action
            && *optional
        {
            Some(*otherwise)
        } else {
            None
        };
        if players != from
            || (!exile
                && !exile_if_chosen
                && discard_if_chosen.is_none()
                && !matches!(action, Effect::DiscardCards(Objects::Those)))
        {
            return None;
        }
        let reveal = if let Effect::LookAt { player, cards } = *shown {
            self.clause(player, ("look", "looks"), |c| {
                format!("at {}", c.objects(cards))
            })
        } else {
            self.clause(**players, ("reveal", "reveals"), |c| {
                format!("{} hand", c.possessive(**players))
            })
        };
        self.may |= optional;
        let choose = self.stated(*player, ("choose", "chooses"), |c| {
            let kind = Kind::Card(Some(Zone::Hand));
            format!("{} from it", c.noun(*filter, kind).indefinite(kind))
        });
        self.plural = false;
        self.those_named = None;
        if exile {
            self.done_this_way = Some("exiled");
            return Some(vec![reveal, format!("{choose} and exile that card")]);
        }
        if exile_if_chosen {
            self.done_this_way = Some("exiled");
            return Some(vec![
                reveal,
                choose,
                "if you do, exile that card".to_owned(),
            ]);
        }
        if let Some(otherwise) = discard_if_chosen {
            return Some(self.discarded_or(vec![reveal, choose], otherwise));
        }
        let discard = self.discard_named(Objects::Those, Some(**players));
        Some(vec![reveal, choose, discard])
    }

    /// "Look at target opponent's hand. You may exile a nonland card from it until this creature
    /// leaves the battlefield": who looks at which cards, and who exiles one the filter accepts,
    /// perhaps optionally.
    fn held_until_this_leaves(
        &mut self,
        (looks, cards): (Players, Objects),
        (player, optional): (Players, bool),
        filter: Filter,
    ) -> Vec<String> {
        let look = self.clause(looks, ("look", "looks"), |c| {
            format!("at {}", c.objects(cards))
        });
        self.may |= optional;
        let exile = self.stated(player, ("exile", "exiles"), |c| {
            let kind = Kind::Card(Some(Zone::Hand));
            format!("{} from it", c.noun(filter, kind).indefinite(kind))
        });
        self.plural = false;
        self.those_named = None;
        self.done_this_way = Some("exiled");
        let until = format!("{exile} until {} leaves the battlefield", self.this);
        vec![look, until]
    }

    /// "If you do, they discard it. Otherwise, [otherwise].", after the `clauses` that reveal the
    /// hand and choose the card.
    fn discarded_or(
        &mut self,
        mut clauses: Vec<String>,
        otherwise: Option<&Effect>,
    ) -> Vec<String> {
        clauses.push("if you do, they discard it".to_owned());
        if let Some(otherwise) = otherwise {
            let mut more = self.effect(otherwise);
            super::clauses::prefix(&mut more, "otherwise, ");
            clauses.extend(more);
        }
        clauses
    }

    /// A player reveals their hand and discards every card of it a filter accepts: "target
    /// player reveals their hand and discards all cards with that name", as Cabal Therapy says.
    pub(super) fn revealed_hand_discard_all(
        &mut self,
        reveal: &Effect,
        discard: &Effect,
    ) -> Option<String> {
        let &Effect::Reveal(Objects::InZoneOf {
            zone: Zone::Hand,
            players,
            filter: crate::Filter::Any,
        }) = reveal
        else {
            return None;
        };
        let &Effect::DiscardCards(Objects::InZoneOf {
            zone: Zone::Hand,
            players: from,
            filter,
        }) = discard
        else {
            return None;
        };
        if players != from || filter == crate::Filter::Any {
            return None;
        }
        self.plural = false;
        self.those_named = None;
        let reveal = self.clause(*players, ("reveal", "reveals"), |c| {
            format!("{} hand", c.possessive(*players))
        });
        let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
        let discards = if reveal.starts_with("reveal ") {
            "discard"
        } else {
            "discards"
        };
        Some(format!("{reveal} and {discards} all {cards}"))
    }

    /// "Mill three cards. You may put a land card from among them into your hand": a pick among
    /// the cards the instruction before milled, revealed or exiled ([`Objects::Matching`] of
    /// [`Objects::Those`]), then the card picked returned to its owner's hand, said as one
    /// instruction. `None` for any other pair.
    pub(super) fn chosen_hand_from_among(
        &mut self,
        previous: Option<&Effect>,
        choose: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player,
                among: Objects::Matching(&Objects::Those, filter),
                optional,
                hidden: false,
                ..
            },
            &Effect::ReturnToHand(Objects::Those),
        ) = (choose, next)
        else {
            return None;
        };
        if !matches!(
            previous,
            Some(Effect::Mill { .. } | Effect::Reveal(_) | Effect::Exile(_))
        ) {
            return None;
        }
        self.may |= optional;
        let kind = Kind::of_matching(Objects::Those);
        let clause = self.clause(player, ("put", "puts"), |c| {
            let noun = c.noun(filter, kind).indefinite(kind);
            format!("{noun} from among them into {} hand", c.possessive(player))
        });
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.taken_this_way = true;
        Some(clause)
    }
}
