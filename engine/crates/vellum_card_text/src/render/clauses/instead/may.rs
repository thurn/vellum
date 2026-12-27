//! "[Instruction]. If [condition], you may [alternative] instead." of a sequence that offers the
//! alternative first and the instruction when the alternative was not done.

use crate::effect::{Condition, Effect, KeywordEffect, Objects, Players};
use crate::render::Ctx;

impl Ctx {
    /// After a won clash, "you may [alternative] instead": the sequence "clash, if you win
    /// you may [alternative], if you didn't [instruction]" (Whirlpool Whelm) reads as
    /// "Clash with an opponent, then [instruction]. If you win, you may [alternative]
    /// instead." The instruction is written first so that it introduces the target and the
    /// alternative says "that creature".
    pub(in crate::render) fn may_instead_after_clash(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            clash @ Effect::Keyword(KeywordEffect::Clash { .. }),
            Effect::If {
                condition: Condition::WonClash,
                then:
                    alternative @ Effect::May {
                        player: Players::You,
                        ..
                    },
                otherwise: None,
            },
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then: instruction,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let clash = self.effect(clash).join(" ");
        let instruction_text = self.effect(instruction).join(" ");
        let Effect::ReturnToHand(Objects::Target(spec)) = instruction else {
            return None;
        };
        // The alternative names the object again, "that creature", not "it".
        let spec = *self.targets.get(spec.index())?;
        let noun = self.target_phrase(spec);
        let noun = noun.strip_prefix("target ").unwrap_or(&noun).to_owned();
        let mut alternative = self.conditional(Condition::WonClash, alternative, None, None);
        let last = alternative.last_mut()?;
        *last = last.replacen(" it ", &format!(" that {noun} "), 1);
        last.push_str(" instead");
        let mut clauses = vec![format!("{clash}, then {instruction_text}")];
        clauses.extend(alternative);
        Some(clauses)
    }

    /// "You may return target card from your graveyard to your hand. If [condition], you may
    /// return that card to the battlefield instead." (Emeria Shepherd): "you may" of the
    /// sequence "if [condition], you may [alternative], if you didn't, [instruction]", where
    /// both move the same target.
    pub(in crate::render) fn may_return_elsewhere_instead(
        &mut self,
        player: Players,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let (
            Players::You,
            Effect::Sequence(
                [
                    Effect::If {
                        condition,
                        then:
                            alternative @ Effect::May {
                                player: Players::You,
                                ..
                            },
                        otherwise: None,
                    },
                    Effect::If {
                        condition: Condition::Not(Condition::Did),
                        then: instruction @ Effect::ReturnToHand(Objects::Target(spec)),
                        otherwise: None,
                    },
                ],
            ),
        ) = (player, effect)
        else {
            return None;
        };
        let target = *self.targets.get(spec.index())?;
        let mut clauses = self.may(player, instruction);
        let noun = self.target_phrase(target);
        let noun = noun.strip_prefix("target ").unwrap_or(&noun);
        let noun = noun.split(" in ").next()?.to_owned();
        let mut alternative = self.conditional(*condition, alternative, None, None);
        // "Return that nonland permanent card", where the clause says "it".
        let last = alternative.last_mut()?;
        let start = last.find("return ")? + "return ".len();
        let end = last.find(" to the battlefield")?;
        last.replace_range(start..end, &format!("that {noun}"));
        last.push_str(" instead");
        clauses.extend(alternative);
        Some(clauses)
    }
}
