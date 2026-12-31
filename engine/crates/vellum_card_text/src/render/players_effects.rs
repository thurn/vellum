//! One template per [`PlayersEffect`]: what each of some players does with their own hand,
//! graveyard, life or mana.

use super::filters::Kind;
use super::{Ctx, words};
use crate::effect::{Effect, ManaGain, Players, PlayersEffect};

impl Ctx {
    /// "Each player adds {B}{R}{G}": a mana ability says its activator's mana as an instruction of its
    /// own, which a payment plans with, and the opponents' as the next.
    pub(super) fn product_for_each_player(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        matches!(
            effects,
            [
                Effect::Mana(ManaGain::Product {
                    player: Players::You
                }),
                Effect::Mana(ManaGain::Product {
                    player: Players::EachOpponent
                }),
            ]
        )
        .then(|| self.add_product(Players::EachPlayer))
    }

    /// The clauses a [`PlayersEffect`] says.
    pub(super) fn players_effect(&mut self, effect: PlayersEffect) -> Vec<String> {
        match effect {
            PlayersEffect::ReorderGraveyard(players) => {
                vec![self.clause(players, ("reorder", "reorders"), |c| {
                    let as_chosen = if players == Players::You {
                        "as you choose"
                    } else {
                        "as they choose"
                    };
                    format!("{} graveyard {as_chosen}", c.possessive(players))
                })]
            }
            PlayersEffect::ReorderGraveyardAtRandom(players) => {
                vec![self.clause(players, ("reorder", "reorders"), |c| {
                    format!("{} graveyard at random", c.possessive(players))
                })]
            }
            PlayersEffect::PayLifeInTurns(players) => {
                let who = self.player(players);
                vec![
                    format!("starting with you, {who} may pay any amount of life"),
                    "repeat this process until no one pays life".to_owned(),
                ]
            }
            PlayersEffect::PayManaInTurns(players) => {
                let who = self.player(players);
                vec![format!("{who} may pay any amount of mana")]
            }
            PlayersEffect::KeepInHandShuffleRest { players, most } => {
                let most = words::number(most);
                vec![if players == Players::You {
                    format!(
                        "choose up to {most} cards in your hand, then shuffle the rest into your \
                         library"
                    )
                } else {
                    let who = self.player(players);
                    format!(
                        "{who} chooses up to {most} cards in their hand, then shuffles the rest \
                         into their library"
                    )
                }]
            }
            PlayersEffect::LoseUnspentMana(players) => {
                vec![self.clause(players, ("lose", "loses"), |_| {
                    "all unspent mana".to_owned()
                })]
            }
            PlayersEffect::ExileOpponentTopFaceDown(players) => {
                vec![self.clause(players, ("exile", "exiles"), |_| {
                    let their = if players == Players::You {
                        "your"
                    } else {
                        "their"
                    };
                    format!("the top card of one of {their} opponents' libraries face down")
                })]
            }
            PlayersEffect::ActivateManaAbilityOfEach { players, among } => {
                vec![self.clause(players, ("activate", "activates"), |c| {
                    let they = if players == Players::You {
                        "you"
                    } else {
                        "they"
                    };
                    format!(
                        "a mana ability of each {} {they} control",
                        c.noun(among, Kind::Permanent).singular(Kind::Permanent)
                    )
                })]
            }
            PlayersEffect::TakeUnspentMana(players) => {
                let who = self.player(players);
                vec![format!(
                    "{who} loses all unspent mana and you add the mana lost this way"
                )]
            }
        }
    }
}
