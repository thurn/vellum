//! A player's hand revealed, and cards chosen from it.

use super::filters::Kind;
use super::{Ctx, words};
use crate::effect::build::onto_battlefield_under;
use crate::effect::{
    Amount, Attacking, Condition, Defenders, Effect, Objects, PickLimit, Players, PutOnto,
};
use crate::filter::Filter;
use crate::ids::Zone;

/// The card just chosen enters under your control, tapped and attacking the defending player or a
/// planeswalker they control.
const ATTACKING_THE_HOLDER: PutOnto = PutOnto {
    tapped: true,
    attacking: Some(Attacking::Players(Defenders::DefendingPlayer)),
    ..onto_battlefield_under(Objects::Those, Players::You)
};

impl Ctx {
    /// The sentences of the first instructions that reveal a player's hand and choose from it, and
    /// how many instructions they say.
    pub(super) fn hand_revealed_first(
        &mut self,
        effects: &[Effect],
    ) -> Option<(Vec<String>, usize)> {
        if let Some(clauses) = self.some_of_hand_revealed_then_discarded(effects) {
            return Some((clauses, 4));
        }
        if let Some(clauses) = self.may_have_hand_revealed_then_exile(effects) {
            return Some((clauses, 2));
        }
        Some((self.revealed_hand_choose(effects)?, 3))
    }

    /// "Target player reveals three cards from their hand. You choose two of them. That player
    /// discards those cards.": the player picks which cards of their hand to reveal, and someone
    /// else picks from those.
    fn some_of_hand_revealed_then_discarded(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::ChooseCards {
                player: owner,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: from,
                        filter: Filter::Any,
                    },
                count: Amount::Fixed(shown @ 2..),
                limit: PickLimit::Exactly,
                ..
            },
            Effect::Reveal(Objects::Those),
            Effect::ChooseCards {
                player: picker,
                among: Objects::Those,
                count: Amount::Fixed(picks @ 2..),
                limit: PickLimit::Exactly,
                ..
            },
            Effect::DiscardCards(Objects::Those),
            ..,
        ] = effects
        else {
            return None;
        };
        if owner != *from || picker == owner {
            return None;
        }
        let first = self.clause(owner, ("reveal", "reveals"), |c| {
            format!(
                "{} cards from {} hand",
                words::number(shown),
                c.possessive(owner)
            )
        });
        // A sentence that follows another player's names you: "You choose two of them."
        let second = if picker == Players::You {
            format!("you choose {} of them", words::number(picks))
        } else {
            self.clause(picker, ("choose", "chooses"), |_| {
                format!("{} of them", words::number(picks))
            })
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(vec![
            first,
            second,
            "that player discards those cards".to_owned(),
        ])
    }

    /// A player reveals their hand, or has it looked at, then someone chooses a card to
    /// discard or exile.
    #[allow(
        clippy::too_many_lines,
        reason = "one shape of instructions and each wording of what follows the choice"
    )]
    fn revealed_hand_choose(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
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
            && *player == Players::You
            && *optional
            && let Effect::PutOntoBattlefield(put) = action
            && **put == ATTACKING_THE_HOLDER
        {
            return Some(self.put_attacking_the_holder(shown, *filter));
        }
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
        // "Look at target opponent's hand and choose a card from it. You control that player until
        // Word of Command finishes resolving."
        let controlled = match action {
            Effect::ControlPlayer(controlled, span @ crate::ControlSpan::ThisResolution) => {
                Some((*controlled, *span))
            }
            _ => None,
        };
        // "You choose a card from it. Exile that card until this creature leaves the
        // battlefield."
        let held = matches!(action, Effect::ExileUntilThisLeaves(Objects::Those));
        if players != from
            || (!exile
                && !held
                && controlled.is_none()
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
            let mut noun = c.noun(*filter, kind);
            // "A card from it with mana value 3 or greater": the hand is named before
            // the mana value.
            if noun.asks_mana_value() {
                noun.prepend_suffix("from it".to_owned());
                return noun.indefinite(kind);
            }
            format!("{} from it", noun.indefinite(kind))
        });
        self.plural = false;
        self.those_named = None;
        if exile {
            self.done_this_way = Some("exiled");
            return Some(vec![reveal, format!("{choose} and exile that card")]);
        }
        if let Some((controlled, span)) = controlled {
            let choose = choose.strip_prefix("you ").unwrap_or(&choose);
            let mut said = vec![format!("{reveal} and {choose}")];
            said.extend(self.control_player(controlled, span));
            return Some(said);
        }
        if held {
            self.done_this_way = Some("exiled");
            let until = format!("exile that card until {} leaves the battlefield", self.this);
            return Some(vec![reveal, choose, until]);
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

    /// "You may have target player reveal their hand. If you do, choose a nonland card from it and
    /// exile that card": the controller decides whether the hand is revealed, and then has to
    /// choose.
    fn may_have_hand_revealed_then_exile(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::May {
                player: Players::You,
                effect:
                    Effect::Reveal(Objects::InZoneOf {
                        zone: Zone::Hand,
                        players,
                        filter: Filter::Any,
                    }),
            },
            Effect::If {
                condition: Condition::Did,
                then:
                    Effect::Sequence(
                        [
                            Effect::Choose {
                                player: Players::You,
                                among:
                                    Objects::InZoneOf {
                                        zone: Zone::Hand,
                                        players: from,
                                        filter,
                                    },
                                optional: false,
                                hidden: false,
                                ..
                            },
                            Effect::Exile(Objects::Those) | Effect::ExileLinked(Objects::Those),
                        ],
                    ),
                otherwise: None,
            },
            ..,
        ] = effects
        else {
            return None;
        };
        if players != from || **players == Players::You {
            return None;
        }
        let reveal = self.clause(**players, ("reveal", "reveal"), |c| {
            format!("{} hand", c.possessive(**players))
        });
        let kind = Kind::Card(Some(Zone::Hand));
        let card = self.noun(*filter, kind).indefinite(kind);
        self.plural = false;
        self.those_named = None;
        self.done_this_way = Some("exiled");
        Some(vec![
            format!("you may have {reveal}"),
            format!("if you do, choose {card} from it and exile that card"),
        ])
    }

    /// "Look at defending player's hand. You may put a creature card from it onto the battlefield
    /// under your control tapped and attacking that player or a planeswalker they control", from
    /// the instruction that shows the hand and the filter of the card chosen.
    fn put_attacking_the_holder(&mut self, shown: &Effect, filter: Filter) -> Vec<String> {
        let mut clauses = self.effect(shown);
        let kind = Kind::Card(Some(Zone::Hand));
        let chosen = self.noun(filter, kind).indefinite(kind);
        self.plural = false;
        self.those_named = None;
        clauses.push(format!(
            "you may put {chosen} from it onto the battlefield under your control tapped and \
             attacking that player or a planeswalker they control"
        ));
        clauses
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
        // "All cards of each of the sacrificed creature's colors": a card with any of them.
        let cards = if filter
            == crate::Filter::SharesColorWithObjects(&Objects::Paid(crate::CostAction::Sacrifice))
        {
            let whose = self.objects_possessive(Objects::Paid(crate::CostAction::Sacrifice));
            format!("cards of each of {whose} colors")
        } else {
            self.noun(filter, Kind::Card(None)).plural(Kind::Card(None))
        };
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
    /// instruction. A player may also put up to a fixed number of their own milled cards into
    /// their hand. `None` for any other pair.
    pub(super) fn chosen_hand_from_among(
        &mut self,
        previous: Option<&Effect>,
        choose: &Effect,
        next: &Effect,
    ) -> Option<String> {
        if !matches!(next, Effect::ReturnToHand(Objects::Those)) {
            return None;
        }
        let (player, filter, optional, maximum) = match (*choose, previous) {
            (
                Effect::Choose {
                    player,
                    among: Objects::Matching(&Objects::Those, filter),
                    optional,
                    hidden: false,
                    ..
                },
                Some(Effect::Mill { .. } | Effect::Reveal(_) | Effect::Exile(_)),
            ) => (player, filter, optional, None),
            (
                Effect::ChooseCards {
                    player: Players::You,
                    among: Objects::Matching(&Objects::Those, filter),
                    count: Amount::Fixed(maximum @ 1..=254),
                    limit: PickLimit::UpTo,
                    ..
                },
                Some(Effect::Mill {
                    player: Players::You,
                    ..
                }),
            ) => (Players::You, filter, true, Some(maximum)),
            _ => return None,
        };
        let milled_one = matches!(
            previous,
            Some(Effect::Mill {
                count: Amount::Fixed(1),
                ..
            })
        );
        self.may |= optional;
        let kind = Kind::of_matching(Objects::Those);
        let clause = self.clause(player, ("put", "puts"), |c| {
            let noun = c.noun(filter, kind);
            let (cards, source) = match maximum {
                None if milled_one => {
                    return format!(
                        "{} milled this way into {} hand",
                        noun.indefinite(kind),
                        c.possessive(player)
                    );
                }
                None => (noun.indefinite(kind), "them"),
                Some(maximum) => {
                    let picked = if maximum == 1 {
                        noun.singular(kind)
                    } else {
                        noun.some_of_each(kind)
                    };
                    (
                        format!("up to {} {picked}", words::number(maximum)),
                        "the milled cards",
                    )
                }
            };
            format!(
                "{cards} from among {source} into {} hand",
                c.possessive(player)
            )
        });
        self.discarded = None;
        self.those_named = None;
        self.plural = maximum.is_some_and(|maximum| maximum > 1);
        self.taken_this_way = true;
        Some(clause)
    }
}
