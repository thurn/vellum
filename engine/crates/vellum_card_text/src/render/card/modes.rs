//! Rules text for modal abilities and the modes a player chooses.

use super::super::Ctx;
use super::super::abilities::{mode_of_shared, to_its_controller};
use super::super::words::{mana_text, number};
use crate::definition::{CardDef, FaceIx};
use crate::effect::{Amount, Effect, Players};
use crate::words::Words;

/// One mode as it appears on the card when the player chooses it.
pub fn render_mode(
    def: &CardDef,
    face: FaceIx,
    modal: &crate::Modal,
    mode: &crate::Mode,
    words: &Words,
) -> String {
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    ctx.of_card(def);
    let by_opponent = (def.face(face).abilities.iter()).any(|ability| {
        ability.is_mode_chosen_by_opponent()
            && ability.modes().is_some_and(|m| std::ptr::eq(m, modal))
    });
    let text = (modal
        .choose
        .together
        .then(|| ctx.target_alone(mode))
        .flatten())
    .or_else(|| mode_of_shared(mode, modal.shared.is_some()))
    .or_else(|| ctx.mode_draw_and_lose_life(mode))
    .or_else(|| {
        let trigger = (def.face(face).abilities.iter())
            .find(|ability| ability.modes().is_some_and(|m| std::ptr::eq(m, modal)))
            .and_then(crate::Ability::trigger);
        Ctx::mode_gives_the_spell(trigger, mode)
    })
    .unwrap_or_else(|| ctx.paragraph(&mode.ability()));
    let text = if by_opponent {
        to_its_controller(text)
    } else {
        text
    };
    mode_line(mode, modal.tiered, text)
}

/// A mode's name, its cost and its instructions. The named Tiered format includes the cost
/// even for {0}; a named mode of another spell has no cost to show.
pub(in crate::render) fn mode_line(mode: &crate::Mode, tiered: bool, text: String) -> String {
    if let Some(label) = mode.label
        && !tiered
        && mode.cost.is_empty()
    {
        format!("{label} — {text}")
    } else if mode.pawprints != 0 {
        format!("{} — {text}", "{P}".repeat(usize::from(mode.pawprints)))
    } else if let Some(label) = mode.label {
        format!("{label} — {} — {text}", mana_text(mode.cost))
    } else if tiered {
        format!("{} — {text}", mana_text(mode.cost))
    } else if !mode.cost.is_empty() {
        format!("+ {} — {text}", mana_text(mode.cost))
    } else {
        text
    }
}

/// The rules text of a modal spell on the stack after its choices have been announced.
pub fn render_chosen_modes(
    def: &CardDef,
    face: FaceIx,
    modal: &crate::Modal,
    picks: crate::ModePicks,
    words: &Words,
) -> String {
    if modal.choose == crate::ModeCount::ONE
        && !modal.tiered
        && !modal.spree
        && !modal.repeat
        && modal.extra.is_none()
    {
        let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
        ctx.words = *words;
        ctx.of_card(def);
        return ctx.modal(modal, modal.chosen(picks));
    }
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    let shared = ctx.shared_paragraph(modal);
    (shared.into_iter())
        .chain(
            modal
                .chosen(picks)
                .map(|mode| render_mode(def, face, modal, mode, words)),
        )
        .collect::<Vec<_>>()
        .join("\n")
}

impl Ctx {
    fn mode_draw_and_lose_life(&mut self, mode: &crate::Mode) -> Option<String> {
        // A mode that draws cards and loses life states the subject of both instructions.
        let Effect::Sequence(
            [
                Effect::Draw {
                    player: drawer,
                    count: count @ Amount::Fixed(_),
                },
                Effect::LoseLife {
                    player: loser,
                    amount: amount @ Amount::Fixed(_),
                },
            ],
        ) = mode.effect
        else {
            return None;
        };
        let subject = match (drawer, loser) {
            (Players::You, Players::You) => None,
            _ if *drawer == crate::effect::build::target_player() && drawer == loser => {
                Some("Target player")
            }
            _ => return None,
        };
        let cards = self.count_of(*count, "card", "cards");
        let life = self.quantity(*amount, "life");
        Some(match subject {
            Some(subject) => format!("{subject} draws {cards} and loses {life}."),
            None => format!("You draw {cards} and you lose {life}."),
        })
    }

    /// "Choose one. If [a condition], choose [more] instead." ([`crate::ExtraModes`]).
    fn extra_modes(&mut self, modal: &crate::Modal, extra: &crate::ExtraModes) -> String {
        let count = number(modal.choose.min);
        let condition = self.condition(extra.condition);
        let max_word = if modal.modes.len() == 2 && extra.max == 2 {
            "both".to_owned()
        } else {
            number(extra.max)
        };
        // With more than two modes, any number of them is "one or more".
        let any_number = extra.optional
            && count == "one"
            && modal.modes.len() > 2
            && usize::from(extra.max) == modal.modes.len();
        let choose = if modal.any_number_if_kicked() {
            "choose any number instead".to_owned()
        } else if any_number {
            "choose one or more instead".to_owned()
        } else if extra.optional {
            format!("you may choose {max_word} instead")
        } else {
            format!("choose {max_word} instead")
        };
        // A triggered ability's modes are chosen as it is put on the stack.
        // Whether you descended this turn can't stop being true, so no card says when.
        let descended = matches!(
            extra.condition,
            crate::Condition::Compare(Amount::Tally(_, crate::Tally::Descended, _), _, _)
        );
        // A cost is paid only as the spell is cast, so "if this spell's additional cost was paid"
        // and "if this spell was cast using teamwork" don't say when.
        let paid = matches!(extra.condition, crate::Condition::Paid(_));
        let when = if self.trigger.is_some() || descended || paid {
            ""
        } else {
            " as you cast this spell"
        };
        format!("Choose {count}. If {condition}{when}, {choose}.")
    }

    pub(in crate::render) fn modal(
        &mut self,
        modal: &crate::Modal,
        modes: impl IntoIterator<Item = &'static crate::Mode>,
    ) -> String {
        let count = number(modal.choose.min);
        if modal.choose.random {
            return self.random_modes(modal);
        }
        let mut text = if modal.choose.budget != 0 {
            format!(
                "Choose up to {} {{P}} worth of modes. You may choose the same mode more than once.",
                number(modal.choose.budget)
            )
        } else if modal.tiered {
            "Tiered".to_owned()
        } else if modal.spree {
            "Spree".to_owned()
        } else if let Some(&amount) = modal.choose.up_to
            && modal.extra.is_none()
        {
            if matches!(amount, Amount::Fixed(n) if usize::from(n) == modal.modes.len()) {
                "Choose any number —".to_owned()
            } else if let Amount::Fixed(n) = amount {
                format!("Choose up to {} —", number(n))
            } else if matches!(amount, Amount::Carried) {
                "Choose up to that many —".to_owned()
            } else {
                format!("Choose up to X, where X is {} —", self.amount(amount))
            }
        } else if modal.choose.unchosen {
            let when = if modal.choose.this_turn {
                " this turn"
            } else {
                ""
            };
            format!("Choose {count} that hasn't been chosen{when} —")
        } else if modal.choose.x {
            "Choose X. You may choose the same mode more than once.".to_owned()
        } else if modal.repeat && modal.choose.min == 0 {
            let most = number(modal.choose.max);
            format!("Choose up to {most}. You may choose the same mode more than once.")
        } else if modal.choose.is_range() {
            // The two ranges `Malformed::ModeRange` admits: "one or both" of two modes and
            // "one or more" of more.
            let most = if modal.modes.len() == 2 {
                "both"
            } else {
                "more"
            };
            format!("Choose {count} or {most} —")
        } else if let Some(extra) = modal.extra {
            self.extra_modes(modal, extra)
        } else if modal.choose.or_none {
            format!("You may choose {count}.")
        } else if modal.repeat {
            format!("Choose {count}. You may choose the same mode more than once.")
        } else {
            format!("Choose {count} —")
        };
        if modal.choose.together {
            // "Choose up to two. Return those cards from your graveyard to your hand."
            let count = text.trim_end_matches(" —").to_owned();
            text = format!("{count}. {}", self.returned_together(modal));
        }
        if modal.choose.distinct_targets {
            text.push_str(" Each mode must target a different player.");
        }
        if modal.escalates() {
            text = format!(
                "Escalate {} (Pay this cost for each mode chosen beyond the first.)\n{text}",
                mana_text(modal.escalate)
            );
        }
        if let Some(shared) = self.shared_paragraph(modal) {
            text.push('\n');
            text.push_str(&shared);
        }
        // Spree's modes are printed with a plus sign before each cost instead of a bullet, and
        // modes chosen within a budget with their pawprints.
        let bullet = if modal.spree || modal.choose.budget != 0 {
            "\n"
        } else {
            "\n• "
        };
        let trigger = self.trigger;
        for mode in modes {
            text.push_str(bullet);
            let paragraph = (modal
                .choose
                .together
                .then(|| self.target_alone(mode))
                .flatten())
            .or_else(|| mode_of_shared(mode, modal.shared.is_some()))
            .or_else(|| self.mode_draw_and_lose_life(mode))
            .or_else(|| Self::mode_gives_the_spell(trigger, mode))
            .unwrap_or_else(|| self.paragraph_here(&mode.ability()));
            text.push_str(&mode_line(mode, modal.tiered, paragraph));
        }
        text
    }
}
