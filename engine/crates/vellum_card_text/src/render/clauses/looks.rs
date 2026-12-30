//! Clauses about cards an ability looks at or has had discarded, and what follows of them.

use super::super::Ctx;
use crate::effect::{Amount, Condition, Effect, LibraryPosition, Objects, Players};

impl Ctx {
    pub(in crate::render) fn look_at_clause(&mut self, player: Players, cards: Objects) -> String {
        self.looked_library = match cards {
            Objects::LibraryTop { players, .. }
            | Objects::LibraryBottom { players, .. }
            | Objects::AllButLibraryBottom { players, .. }
            | Objects::InZoneOf {
                zone: crate::ids::Zone::Library,
                players,
                ..
            } => Some(*players),
            _ => None,
        };
        self.clause(player, ("look", "looks"), |ctx| {
            format!("at {}", ctx.objects(cards))
        })
    }

    /// "Any number of target opponents each discard a card. For each of those opponents who
    /// didn't discard a card with mana value 4 or greater, draw a card."
    pub(super) fn draw_for_each_who_did_not_discard(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            ref discard @ Effect::Discard {
                player: Players::Target(_),
                ..
            },
            Effect::Draw {
                player: Players::You,
                count:
                    Amount::Difference(
                        &Amount::PlayersWho(Players::Target(_), &Condition::All(&[])),
                        &Amount::Count(&Objects::Matching(&Objects::Those, filter)),
                    ),
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(discard);
        if let Some(first) = clauses.first_mut() {
            *first = first.replacen(" discards ", " each discard ", 1);
        }
        let kind = super::super::filters::Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        clauses.push(format!(
            "for each of those opponents who didn't discard {card}, draw a card"
        ));
        Some(clauses)
    }

    /// "Look at the top card of your library. If it's a land card, you may reveal it and put
    /// it into your hand. If you don't put the card into your hand, you may put it into your
    /// graveyard."
    pub(super) fn look_then_may_take(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            look @ Effect::LookAt {
                player: Players::You,
                cards:
                    Objects::LibraryTop {
                        players: Players::You,
                        count: Amount::Fixed(1),
                    },
            },
            Effect::Choose {
                player: Players::You,
                among: Objects::Matching(Objects::Those, filter),
                optional: true,
                ..
            },
            Effect::Reveal(Objects::Those),
            Effect::ReturnToHand(Objects::Those),
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then:
                    Effect::May {
                        player: Players::You,
                        effect: otherwise,
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let top = Objects::LibraryTop {
            players: &Players::You,
            count: &Amount::Fixed(1),
        };
        let elsewhere = if matches!(**otherwise, Effect::PutIntoGraveyard(objects) if objects == top)
        {
            "into your graveyard"
        } else if matches!(
            **otherwise,
            Effect::PutIntoLibrary {
                objects,
                position: LibraryPosition::Bottom,
            } if objects == top
        ) {
            "on the bottom of your library"
        } else {
            return None;
        };
        let mut clauses = self.effect(look);
        let kind = super::super::filters::Kind::Card(None);
        let card = self.noun(*filter, kind).indefinite(kind);
        clauses.push(format!(
            "if it's {card}, you may reveal it and put it into your hand"
        ));
        // "Put it into your hand" after the first clause, "the card" for a graveyard.
        let card = if elsewhere == "into your graveyard" {
            "the card"
        } else {
            "it"
        };
        clauses.push(format!(
            "if you don't put {card} into your hand, you may put it {elsewhere}"
        ));
        Some(clauses)
    }

    /// "Look at the top card of your library. If it's a Serpent creature card, you may put it onto
    /// the battlefield. If you don't put the card onto the battlefield, you may put it on the bottom
    /// of your library."
    pub(super) fn look_then_may_put(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let top = Objects::LibraryTop {
            players: &Players::You,
            count: &Amount::Fixed(1),
        };
        let [
            look @ Effect::LookAt {
                player: Players::You,
                cards,
            },
            Effect::Choose {
                player: Players::You,
                among: Objects::Matching(Objects::Those, filter),
                optional: true,
                ..
            },
            Effect::PutOntoBattlefield(onto),
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then:
                    Effect::May {
                        player: Players::You,
                        effect:
                            Effect::PutIntoLibrary {
                                objects: Objects::LookedAt,
                                position: LibraryPosition::Bottom,
                            },
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let plain = crate::effect::build::onto_battlefield(Objects::Those);
        if *cards != top || **onto != plain {
            return None;
        }
        let mut clauses = self.effect(look);
        let kind = super::super::filters::Kind::Card(None);
        let card = self.noun(*filter, kind).indefinite(kind);
        clauses.push(format!(
            "if it's {card}, you may put it onto the battlefield"
        ));
        clauses.push(
            "if you don't put the card onto the battlefield, you may put it on the bottom of your \
             library"
                .to_owned(),
        );
        Some(clauses)
    }

    /// "Return a land you control to its owner's hand. If another Desert was returned this
    /// way, surveil 1": the definition asks about the chosen permanent before returning it,
    /// and returns it either way.
    pub(super) fn return_then_if_another(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            ref choose,
            Effect::If {
                condition: condition @ Condition::Is(Objects::Other(&Objects::Those), _),
                then: &Effect::Sequence(then),
                otherwise: Some(otherwise),
            },
        ] = effects
        else {
            return None;
        };
        let [first, rest @ ..] = then else {
            return None;
        };
        if !matches!(first, Effect::ReturnToHand(Objects::Those))
            || !matches!(otherwise, Effect::ReturnToHand(Objects::Those))
        {
            return None;
        }
        let returned = self.chosen_return_to_hand(choose, first)?;
        self.done_this_way = Some("returned");
        let condition = self.condition(condition);
        let mut more = self.sequence(rest);
        super::prefix(&mut more, &format!("if {condition}, "));
        let mut clauses = vec![returned];
        clauses.extend(more);
        Some(clauses)
    }
}
