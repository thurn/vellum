//! The paragraph of a modal ability, activated or triggered (CR 700.2).

use super::{Ability, AbilityKind, Ctx};
use crate::effect::{Amount, Effect};
use crate::render::card::{dashed_cost, mode_line};
use crate::render::words::{capitalized, colors_in_pair_order, keywords, list, uncapitalized};

impl Ctx {
    /// "That spell gains deathtouch and lifelink.": a mode of a cast trigger that gives the
    /// triggering spell keywords names the spell, since no sentence before it does.
    pub(in crate::render) fn mode_gives_the_spell(
        trigger: Option<&crate::Trigger>,
        mode: &crate::Mode,
    ) -> Option<String> {
        if trigger?.event != crate::TriggerEvent::Casts {
            return None;
        }
        let &Effect::Modify {
            objects: crate::Objects::TriggeredOn,
            modifications: &[crate::Modification::AddKeywords(set)],
            duration: crate::Duration::Indefinite,
        } = mode.effect
        else {
            return None;
        };
        let gained = list(&keywords(set), "and");
        Some(format!("That spell gains {gained}."))
    }

    /// A modal ability's paragraph: "Choose one —" and its modes, after the cost of an
    /// activated one ("{2}, Sacrifice this artifact: Choose one —").
    pub(super) fn modal_paragraph(&mut self, ability: &Ability, modal: &crate::Modal) -> String {
        if ability.kind() == AbilityKind::Activated {
            let cost = self.cost_text(ability.cost());
            let mut modes = self.modal(modal, modal.modes.iter());
            // "Spend only white mana on X." is said in each mode, of the X that the mode reads.
            if let Some(color) = ability.cost().spend_only_on_x() {
                let only = super::super::words::x_spending_restriction(color);
                modes = modes.replace("\n•", &format!(" {only}\n•"));
                modes = modes.replacen(&format!(" {only}"), "", 1);
                modes.push(' ');
                modes.push_str(&only);
            }
            // "Choose one. Activate only as a sorcery." is said before the modes.
            let mut when = String::new();
            self.activation_instructions(ability, &mut when);
            // "X can't be 0." is said in each mode, of the X that the mode reads.
            let refuses_zero = " X can't be 0.";
            if when.contains(refuses_zero) {
                when = when.replacen(refuses_zero, "", 1);
                modes = modes.replace("\n\u{2022}", &format!("{refuses_zero}\n\u{2022}"));
                modes = modes.replacen(refuses_zero, "", 1);
                modes.push_str(refuses_zero);
            }
            let modes = if when.is_empty() {
                modes
            } else {
                modes.replacen(" —", &format!(".{when}"), 1)
            };
            format!("{cost}: {modes}")
        } else if let Some((first, last)) = ability.chapter_numbers() {
            self.begin(&[], ability.trigger());
            let chapters = (first..=last)
                .map(crate::render::designations::roman)
                .collect::<Vec<_>>()
                .join(", ");
            let modes = self.modal(modal, modal.modes.iter());
            format!("{chapters} — {modes}")
        } else if let Some(trigger) = ability.trigger() {
            self.begin(&[], ability.trigger());
            // The event's words may depend on the condition that follows them.
            let outer = self.ability.replace(*ability);
            let lead = self.trigger_lead(trigger, ability);
            self.ability = outer;
            self.modal_after(&lead, ability, modal)
        } else {
            let modes = self.modal(modal, modal.modes.iter());
            let modes = if ability.is_mode_chosen_by_opponent() {
                let mut lines = modes.split("\n• ");
                let first = lines.next().unwrap_or_default();
                let first = first.replacen("Choose one", "An opponent chooses one", 1);
                lines.fold(first, |text, mode| {
                    format!("{text}\n• {}", to_its_controller(mode.to_owned()))
                })
            } else {
                modes
            };
            let modes = match ability.escalation_part() {
                Some(part) => format!("{}\n{modes}", self.escalate_line(part)),
                None => modes,
            };
            if ability.refuses_copies() {
                format!("This spell can't be copied. {modes}")
            } else {
                modes
            }
        }
    }

    /// "Escalate—Discard a card." and its reminder, of an escalate cost that is not mana
    /// ([`Ability::modal_escalating`]).
    fn escalate_line(&mut self, part: &'static crate::CostPart) -> String {
        let cost = dashed_cost(self, crate::ManaCost::NONE, std::slice::from_ref(part));
        format!("Escalate\u{2014}{cost}. (Pay this cost for each mode chosen beyond the first.)")
    }

    /// "Choose one at random" and the modes: by the characteristics of the tokens they create
    /// where each creates one ([`Ctx::random_tokens`]), and otherwise a bullet for each.
    pub(in crate::render) fn random_modes(&mut self, modal: &crate::Modal) -> String {
        if modal.extra.is_none()
            && let Some(text) = self.random_tokens(modal)
        {
            return text;
        }
        let mut text = match modal.extra {
            Some(extra) => format!(
                "Choose one at random. If {}, you choose one instead.",
                self.condition(extra.condition)
            ),
            None => "Choose one at random —".to_owned(),
        };
        for mode in modal.modes {
            text.push_str("\n• ");
            let paragraph = self.paragraph_here(&mode.ability());
            text.push_str(&mode_line(mode, modal.tiered, paragraph));
        }
        text
    }

    /// "Choose one at random. Create a red and white creature token with those
    /// characteristics.", and a line of characteristics for each mode, where every mode of
    /// `modal` creates one creature token of the same colors.
    fn random_tokens(&mut self, modal: &crate::Modal) -> Option<String> {
        let tokens = modal.modes.iter().map(|mode| match mode.effect {
            Effect::CreateTokens {
                token,
                count: Amount::Fixed(1),
                ..
            } => Some(*token),
            _ => None,
        });
        let tokens = tokens.collect::<Option<Vec<_>>>()?;
        let colors = tokens.first()?.front().colors;
        if tokens.iter().any(|token| token.front().colors != colors) {
            return None;
        }
        let colored = format!("{} ", list(&colors_in_pair_order(colors), "and"));
        let mut text = format!(
            "Choose one at random. Create a {colored}creature token with those characteristics."
        );
        for token in tokens {
            let said = self.created_tokens(token, Amount::Fixed(1), crate::Arrival::NONE);
            let said = said.strip_prefix("a ")?.replacen(&colored, "", 1);
            let said = said.replacen(" creature token", "", 1);
            text.push_str("\n• ");
            text.push_str(said.trim_end_matches('.'));
            text.push('.');
        }
        Some(text)
    }

    /// The instruction the modes of `modal` share ([`crate::Modal::shared`]), said before them:
    /// "Until end of turn, target creature you control gains [an ability] and has the chosen
    /// base power and toughness."
    pub(in crate::render) fn shared_paragraph(&mut self, modal: &crate::Modal) -> Option<String> {
        let shared = modal.shared?;
        let targets = modal.modes.first().map_or(&[][..], |mode| mode.targets);
        self.begin(targets, None);
        if let Effect::Modify {
            objects,
            modifications,
            duration,
        } = *shared
            && modal.modes.iter().all(|mode| base_pt_of(mode).is_some())
        {
            let prefix = self.duration_prefix(duration);
            let said = self.modify(objects, modifications);
            let said = format!("{prefix}{said} and has the chosen base power and toughness.");
            return Some(capitalized(&said));
        }
        let clauses = self.body(crate::Behavior::Data(shared));
        Some(super::sentences(&clauses))
    }

    /// "Return those cards from your graveyard to your hand.", the one instruction that modes
    /// carried out together say ([`crate::Modal::together`]).
    pub(in crate::render) fn returned_together(&mut self, modal: &crate::Modal) -> String {
        let Some(mode) = modal.modes.first() else {
            return String::new();
        };
        let said = self.paragraph_here(&mode.ability());
        let Some(card) = self.target_alone(mode) else {
            return said;
        };
        said.replacen(&uncapitalized(card.trim_end_matches('.')), "those cards", 1)
    }

    /// "Target artifact card.", all that such a mode says for itself: its instruction and the zone
    /// it takes the card from are said before the list.
    pub(in crate::render) fn target_alone(&mut self, mode: &crate::Mode) -> Option<String> {
        let phrase = self.target_phrase(*mode.targets.first()?);
        let card = (phrase
            .split_once(" from ")
            .or_else(|| phrase.split_once(" in ")))
        .map_or(phrase.as_str(), |(card, _)| card);
        Some(format!("{}.", capitalized(card)))
    }

    /// A modal triggered ability's paragraph after its trigger condition, `lead`.
    pub(in crate::render) fn modal_after(
        &mut self,
        lead: &str,
        ability: &Ability,
        modal: &crate::Modal,
    ) -> String {
        // "Choose one that hasn't been chosen and you lose 2 life —": what the ability does
        // whichever mode is chosen is said before the dash.
        let first = self.body(ability.body());
        let modes = self.modal(modal, modal.modes.iter());
        let modes = match first.as_slice() {
            [] => modes,
            first => modes.replacen(" —", &format!(" and {} —", said_of_you(first)), 1),
        };
        format!("{}, {}", capitalized(lead), uncapitalized(&modes))
    }
}

/// A mode that an opponent chooses, which names the one it tells to do something: "You draw three
/// cards". One that begins with another subject says it already.
pub(in crate::render) fn to_its_controller(mode: String) -> String {
    let first = mode.split_whitespace().next().unwrap_or_default();
    if matches!(
        first,
        "You" | "This" | "It" | "That" | "Those" | "Target" | "Each" | "All" | "At"
    ) {
        mode
    } else {
        format!("You {}", uncapitalized(&mode))
    }
}

/// The base power and toughness that is all a mode sets, beside an instruction its modes share.
fn base_pt_of(mode: &crate::Mode) -> Option<(u8, u8)> {
    let Effect::Modify {
        modifications:
            [crate::Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness))],
        ..
    } = mode.effect
    else {
        return None;
    };
    Some((*power, *toughness))
}

/// What a mode says after its cost where its modes share an instruction: "3/2." for the base
/// power and toughness it chooses, or its own instructions, which `None` leaves to them.
pub(in crate::render) fn mode_of_shared(mode: &crate::Mode, shared: bool) -> Option<String> {
    let (power, toughness) = shared.then(|| base_pt_of(mode)).flatten()?;
    Some(format!("{power}/{toughness}."))
}

/// Instructions to you as clauses with their subject, as they follow another instruction:
/// "you lose 2 life".
fn said_of_you(clauses: &[String]) -> String {
    let said: Vec<_> = clauses
        .iter()
        .map(|clause| {
            let clause = uncapitalized(clause);
            if clause.starts_with("you ") {
                clause
            } else {
                format!("you {clause}")
            }
        })
        .collect();
    said.join(" and ")
}
