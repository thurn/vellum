//! Runs of instructions that Oracle text says in one clause, with their shared subject said once.

use super::super::Ctx;
use super::super::clauses::subject_of;
use super::super::filters::Kind;
use super::super::words::list;
use super::joined_by_then;
use crate::effect::{Amount, Effect, KeywordEffect, NextSpellEffect, Objects, Players};
use crate::{Duration, Governed, RuleChange, When};
use crate::{Keywords, Modification, TargetSpec};
use vellum_card::ManaGain;

impl Ctx {
    /// Joins a target player's sacrifice, discard and life loss, or the controller's draw
    /// and the life change or opponent draws that follow. A shared subject is said once.
    pub(in crate::render) fn join_player_instructions(
        &mut self,
        previous: Option<&Effect>,
        effects: &[Effect],
    ) -> Option<(String, usize)> {
        if self.may || super::super::clauses::pairs::draws_kept_on_top(effects) {
            return None;
        }
        if let Some(clause) = self.you_and_target_draw(effects) {
            return Some((clause, 2));
        }
        if let [
            Effect::Keyword(KeywordEffect::NextSpell(NextSpellEffect::NextSpellCascade(first))),
            Effect::Keyword(KeywordEffect::NextSpell(NextSpellEffect::NextSpellCascade(second))),
            ..,
        ] = effects
        {
            let a = self.noun(*first, Kind::Spell).singular(Kind::Spell);
            let b = self.noun(*second, Kind::Spell).singular(Kind::Spell);
            return Some((
                format!("the next {a} and the next {b} you cast this turn each have cascade"),
                2,
            ));
        }
        if let [
            Effect::Keyword(KeywordEffect::NextSpell(NextSpellEffect::NextSpellCascade(spells))),
            Effect::Keyword(KeywordEffect::MayPlaneswalk(Players::You)),
            ..,
        ] = effects
        {
            let spell = self.noun(*spells, Kind::Spell).singular(Kind::Spell);
            return Some((
                format!("the next {spell} you cast this turn has cascade and you may planeswalk"),
                2,
            ));
        }
        let (first, rest, join) = match effects {
            [
                sacrifice @ Effect::SacrificeChosen {
                    player: Players::Target(_),
                    ..
                },
                discard @ Effect::Discard { .. },
                lose @ Effect::LoseLife { .. },
                ..,
            ] if subject_of(sacrifice) == subject_of(discard)
                && subject_of(sacrifice) == subject_of(lose) =>
            {
                (sacrifice, &effects[1..3], "and")
            }
            // "You draw two cards, lose 2 life, then mill two cards."
            [
                draw @ Effect::Draw {
                    player: Players::You,
                    ..
                },
                Effect::LoseLife {
                    player: Players::You,
                    ..
                },
                Effect::Mill {
                    player: Players::You,
                    ..
                },
            ] if previous.is_none() => (draw, &effects[1..], "then"),
            [
                draw @ Effect::Draw {
                    player: Players::You,
                    ..
                },
                Effect::GainLife {
                    player: Players::You,
                    ..
                },
                ..,
            ] => (draw, &effects[1..2], "and"),
            // In "Scry 2, then draw two cards. You lose 2 life.", the draw already
            // belongs to the preceding instruction's sentence.
            [
                draw @ Effect::Draw {
                    player: Players::You,
                    ..
                },
                Effect::LoseLife {
                    player: Players::You,
                    ..
                }
                | Effect::Draw {
                    player: Players::EachOpponent,
                    ..
                },
            ] if previous.is_none_or(|before| !joined_by_then(before, draw)) => {
                (draw, &effects[1..], "and")
            }
            _ if super::super::ante::both_own(effects) => (&effects[0], &effects[1..2], "and"),
            _ => return None,
        };
        self.state_you = subject_of(first) == Some(Players::You);
        let mut parts = self.effect(first);
        for effect in rest {
            self.continued = subject_of(first) == subject_of(effect)
                && !(self.names_you() && subject_of(effect) == Some(Players::You));
            parts.extend(self.effect(effect));
        }
        Some((list(&parts, join), 1 + rest.len()))
    }

    /// "Add {W}{U}{B}{R}{G}": one addition of mana of each of several kinds is said as one.
    pub(in crate::render) fn add_each_kind(&mut self, effects: &[Effect]) -> Option<String> {
        if effects.len() < 2 {
            return None;
        }
        if let Some(restricted) = self.add_restricted_kinds(effects) {
            return Some(restricted);
        }
        let mut mana = String::new();
        for effect in effects {
            let &Effect::Mana(ManaGain::OfKind {
                player: Players::You,
                kind,
                amount: Amount::Fixed(n),
                spent_only: None,
            }) = effect
            else {
                return None;
            };
            mana.push_str(&super::super::words::symbol(kind).repeat(usize::from(n)));
        }
        Some(self.clause(Players::You, ("add", "adds"), |_| mana))
    }

    /// Joins "put a counter on this creature and draw a card" as a complete instruction.
    /// In a longer sequence, the draw may begin its own sentence, as in "Draw a card, then
    /// discard a card."
    pub(in crate::render) fn self_counter_and_draw(
        &mut self,
        effects: &[Effect],
    ) -> Option<String> {
        let [
            counter @ Effect::AddCounters {
                objects: Objects::This,
                count: Amount::Fixed(1),
                ..
            },
            draw @ Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(1),
            },
        ] = effects
        else {
            return None;
        };
        let counter = self.effect(counter).join(" ");
        let draw = self.effect(draw).join(" ");
        Some(format!("{counter} and {draw}"))
    }

    /// Joins a control change, untap and haste grant for one target creature, in a triggered
    /// ability. A spell says them as three sentences.
    pub(in crate::render) fn control_and_haste(&mut self, effects: &[Effect]) -> Option<String> {
        self.trigger?;
        let [
            gain @ Effect::Modify {
                objects: Objects::Target(spec),
                modifications: [Modification::Control],
                ..
            },
            Effect::Untap(untapped),
            grant @ Effect::Modify {
                objects: granted,
                modifications: [Modification::AddKeywords(Keywords::HASTE)],
                ..
            },
        ] = effects
        else {
            return None;
        };
        if *untapped != Objects::Target(*spec)
            || *untapped != *granted
            || self.targets.get(spec.index()) != Some(&TargetSpec::creature())
        {
            return None;
        }
        let gain = self.effect(gain).join(" ");
        let grant = self.effect(grant).join(" ");
        Some(format!("{gain}, untap that creature, and {grant}"))
    }
}

impl Ctx {
    /// "Transform this enchantment, then attach it to a creature you control", whose host is
    /// chosen as the ability resolves.
    pub(in crate::render) fn transform_and_attach(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            transform @ Effect::Transform(Objects::This),
            Effect::Choose {
                player: Players::You,
                among: Objects::All { filter, .. },
                optional: false,
                ..
            },
            Effect::Attach {
                objects: Objects::This,
                to: Objects::Those,
            },
        ] = effects
        else {
            return None;
        };
        let transform = self.effect(transform).join(" ");
        let host = self
            .noun(*filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        Some(format!("{transform}, then attach it to {host}"))
    }
}

impl Ctx {
    /// Joins creating one token, giving it haste and requiring it to attack, as Legion Warboss
    /// and Goblin Rabblemaster say: "Create a 1/1 red Goblin creature token. That token gains
    /// haste until end of turn and attacks this combat if able."
    pub(in crate::render) fn token_hastes_and_attacks(
        &mut self,
        effects: &[Effect],
    ) -> Option<String> {
        let [
            create @ Effect::CreateTokens {
                count: Amount::Fixed(1),
                ..
            },
            Effect::Modify {
                objects: Objects::Those,
                modifications: [Modification::AddKeywords(Keywords::HASTE)],
                duration: Duration::EndOfTurn,
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::MustAttack(Objects::Those),
                        when: When::AsUsual,
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
        ] = effects
        else {
            return None;
        };
        let create = self.effect(create).join(" ");
        Some(format!(
            "{create}. that token gains haste until end of turn and attacks this combat if able"
        ))
    }
}

impl Ctx {
    /// "Create a 1/1 red Goblin creature token. That token attacks this combat if able."
    pub(in crate::render) fn token_attacks_this_combat(
        &mut self,
        effects: &[Effect],
    ) -> Option<String> {
        let [
            create @ Effect::CreateTokens {
                count: Amount::Fixed(1),
                ..
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::MustAttack(Objects::Those),
                        when: When::AsUsual,
                        ..
                    },
                duration: Duration::EndOfCombat,
            },
        ] = effects
        else {
            return None;
        };
        let create = self.effect(create).join(" ");
        Some(format!("{create}. that token attacks this combat if able"))
    }
}

impl Ctx {
    /// Joins tapping several targets and putting counters on them: "tap up to that many target
    /// creatures and put a stun counter on each of them", as Seasoned Cryomancer says. One
    /// target keeps two sentences, as Kaito, Bane of Nightmares's "Tap target creature. Put two
    /// stun counters on it."
    pub(in crate::render) fn tap_and_counters(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            tap @ Effect::Tap(Objects::Target(spec)),
            Effect::AddCounters {
                objects: Objects::Target(on),
                kind,
                count,
            },
        ] = effects
        else {
            return None;
        };
        if on != spec || !self.targets.get(spec.index()).is_some_and(|t| t.several()) {
            return None;
        }
        let tap = self.effect(tap).join(" ");
        let name = kind.name();
        let counters = self.count_of(
            *count,
            &format!("{name} counter"),
            &format!("{name} counters"),
        );
        Some(format!("{tap} and put {counters} on each of them"))
    }

    /// "Tap that creature and it doesn't untap during its controller's next untap step": a tap
    /// and a skipped untap of the one object a trigger names (Kashi-Tribe Warriors, Kashi-Tribe
    /// Elite). A target is said in two sentences instead ("Tap target permanent. It doesn't
    /// untap ...", Frost Titan), which [`Ctx::skip_next_untap`] writes.
    pub(in crate::render) fn tap_and_freeze(&mut self, effects: &[Effect]) -> Option<String> {
        let [tap @ Effect::Tap(tapped), Effect::SkipNextUntap(frozen)] = effects else {
            return None;
        };
        if tapped != frozen {
            return None;
        }
        // "Tap all creatures that blocked this creature this turn. They don't untap during their
        // controller's next untap step."
        let blockers = matches!(
            *tapped,
            Objects::Matching(&Objects::BlockedOrWasBlockedByThisTurn(_), _)
        );
        if !blockers && !matches!(tapped, Objects::TriggeredOn) {
            return None;
        }
        let tap = self.effect(tap).join(" ");
        if blockers {
            return Some(format!(
                "{tap}. They don't untap during their controller's next untap step"
            ));
        }
        Some(format!(
            "{tap} and it doesn't untap during its controller's next untap step"
        ))
    }
}
