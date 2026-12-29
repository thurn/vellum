//! One template per [`AnteEffect`]: the instructions of a game played for ante.

use super::Ctx;
use super::filters::Kind;
use crate::effect::{AnteEffect, Effect, KeywordEffect, Objects, Players};
use crate::ids::Zone;

/// Whether the first two instructions each give a card another owner, which one sentence says:
/// "that player owns this card and you own the other exiled card".
pub(super) const fn both_own(effects: &[Effect]) -> bool {
    matches!(
        effects,
        [
            Effect::Keyword(KeywordEffect::Ante(AnteEffect::BecomeOwner { .. })),
            Effect::Keyword(KeywordEffect::Ante(AnteEffect::BecomeOwner { .. })),
            ..
        ]
    )
}

impl Ctx {
    /// "Each player antes the top card of their library", "ante this artifact", "put all other
    /// cards you own from the ante into your graveyard", "you own target card in the ante", and
    /// "exchange that card with the top card of your library", and "exchange ownership of that
    /// artifact and this creature", with where the two cards go.
    pub(super) fn ante_effect(&mut self, effect: &AnteEffect) -> String {
        match *effect {
            AnteEffect::Ante(objects) => {
                let Objects::LibraryTop { players, .. } = objects else {
                    return self.acts(("ante", "antes"), objects, "");
                };
                let clause = self.clause(*players, ("ante", "antes"), |c| c.objects(objects));
                self.plural = self.is_plural(objects);
                clause
            }
            AnteEffect::ReturnFromAnte { .. } => self.clause(Players::You, ("put", "puts"), |_| {
                "all other cards you own from the ante into your graveyard".to_owned()
            }),
            AnteEffect::BecomeOwner { player, cards } => {
                self.stated(player, ("own", "owns"), |c| c.objects(cards))
            }
            AnteEffect::ExchangeWithLibraryTop(card) => {
                self.clause(Players::You, ("exchange", "exchanges"), |c| {
                    let card = match card {
                        Objects::Target(_) => "that card".to_owned(),
                        _ => c.objects(card),
                    };
                    format!("{card} with the top card of your library")
                })
            }
            AnteEffect::ExchangeOwnership { with, to } => {
                let (card, moved) = self.exchanged_card(with);
                let to = if to == Zone::Hand {
                    "hand"
                } else {
                    "graveyard"
                };
                let this = self.this.clone();
                format!(
                    "exchange ownership of {card} and {this}. Put {moved} into your {to} and \
                     {this} from anywhere into that player's graveyard. This change in ownership is \
                     permanent"
                )
            }
        }
    }

    /// The card that a card's owner exchanges for this one, and what it is called as it is put
    /// into a zone: "the revealed card" twice, or "that artifact" and "the artifact card".
    fn exchanged_card(&mut self, with: Objects) -> (String, String) {
        if let Objects::Target(target) = with
            && let Some(spec) = self.targets.get(target.index())
        {
            let noun = self.noun(super::conditions::kind_of(spec.filter), Kind::Permanent);
            let noun = noun.singular(Kind::Permanent);
            return (format!("that {noun}"), format!("the {noun} card"));
        }
        let card = if with == Objects::Those {
            "the revealed card".to_owned()
        } else {
            self.objects(with)
        };
        (card.clone(), card)
    }

    /// "They reveal a card at random from their hand": the choice at random and the instruction
    /// that reveals the card are one sentence.
    pub(super) fn revealed_at_random(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::ChooseAtRandom(Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter,
            }),
            Effect::Reveal(Objects::Those),
        ) = (choose, next)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(*players, ("reveal", "reveals"), |c| {
            let kind = Kind::Card(None);
            let card = c.noun(filter, kind).indefinite(kind);
            format!("{card} at random from {} hand", c.possessive(*players))
        }))
    }

    /// "Look at a card at random in target player's hand": the choice at random and the look
    /// are one sentence.
    pub(super) fn looked_at_random(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::ChooseAtRandom(Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter,
            }),
            Effect::LookAt {
                player: Players::You,
                cards: Objects::Those,
            },
        ) = (choose, next)
        else {
            return None;
        };
        self.those_named = None;
        self.plural = false;
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        let whose = self.possessive(*players);
        Some(format!("look at {card} at random in {whose} hand"))
    }
}
