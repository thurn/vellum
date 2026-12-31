//! Clauses for mana that a player is made to lose and another adds later.

use super::super::filters::Kind;
use super::super::{Ctx, words};
use crate::ability::Behavior;
use crate::effect::{Amount, Condition, Effect, KeywordEffect, ManaGain, Players, PlayersEffect};

impl Ctx {
    /// "You may have defending player activate a mana ability of each land they control and lose all
    /// unspent mana. If you do, this creature assigns no combat damage this turn and at the beginning
    /// of your next main phase this turn, you add an amount of {C} equal to the amount of mana that
    /// player lost this way." The delayed ability is made first, since it reads the mana lost.
    pub(in crate::render) fn mana_drained_for_later(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::May {
                player: Players::You,
                effect:
                    Effect::Sequence(
                        [
                            Effect::Keyword(KeywordEffect::Players(
                                PlayersEffect::ActivateManaAbilityOfEach { players, among },
                            )),
                            Effect::Keyword(KeywordEffect::Players(
                                PlayersEffect::LoseUnspentMana(drained),
                            )),
                        ],
                    ),
            },
            Effect::If {
                condition: Condition::Did,
                then:
                    Effect::Sequence(
                        [
                            Effect::Delay {
                                ability,
                                carrying: Some(Amount::ThatMany),
                                object: None,
                                player: None,
                            },
                            also @ Effect::ChangeRule { .. },
                        ],
                    ),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let delayed = self.face?.abilities.get(ability.index())?;
        let trigger = delayed.trigger()?;
        let Behavior::Data(&Effect::Mana(ManaGain::OfKind {
            player: Players::You,
            kind,
            amount: Amount::Carried,
            spent_only: None,
        })) = delayed.body()
        else {
            return None;
        };
        if players != drained {
            return None;
        }
        let who = self.player(*players);
        let source = self.noun(*among, Kind::Permanent).singular(Kind::Permanent);
        let also = self.effect(also).join(" and ");
        let when = words::uncapitalized(&self.trigger_text(trigger));
        Some(vec![
            format!(
                "you may have {who} activate a mana ability of each {source} they control and lose \
                 all unspent mana"
            ),
            format!(
                "if you do, {also} and {when}, you add an amount of {} equal to the amount of mana \
                 that player lost this way",
                words::symbol(kind)
            ),
        ])
    }
}
