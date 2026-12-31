//! The rules text of the ability a candidate activates or orders.

use vellum_engine::{GameTable, Layout, Observation, Opt};

use super::super::{mana_text, reconfigure_choices, special_action_words};
use super::{activation_mana, face_ability};

/// [`CandidateView::text`](super::CandidateView::text).
pub(super) fn ability_text<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    o: Opt<L>,
) -> Option<String> {
    let (card, face, ability, words) = match o {
        // The plot ability an effect gives the top card of a library, for its mana cost.
        Opt::PlotTop(slot) => {
            let cost = obs.copiable(slot)?.mana_cost(t).with_x(0);
            return Some(format!("Plot {}", super::mana_text(cost)));
        }
        Opt::TurnFaceUp(slot) => return super::super::rules_text::turn_face_up(t, obs.card(slot)?),
        Opt::Activate { slot, ability } => {
            let (card, face, printed) = face_ability(t, obs, slot, ability)?;
            let words = obs.ability_words(t, slot, ability);
            let def = t.def(card);
            let activated = def.face(face).ability(printed);
            // A card given foretell has no printed line for its choice. Show the cost of
            // casting its front face later, as on a card with foretell of its own.
            if activated.is_foretell_for_less() {
                let front = t.def(obs.card(slot)?).front();
                return Some(if front.has_mana_cost {
                    let cost = vellum_card::foretell_cost_for_less(front.cost);
                    format!("Foretell {}", mana_text(cost))
                } else {
                    "Foretell".to_owned()
                });
            }
            // The card's line says "Foretell" and the cost to cast it later, and the reader finds
            // it in the printed text. The action's own words are only its reminder text.
            if activated.is_foretell() {
                return None;
            }
            // A free cycling cost can replace a life payment or sacrifice (CR 702.29a).
            // Changing just the mana would leave that payment on the chooser's face.
            if activated.is_cycling()
                && activated.cost().parts().len() > 1
                && super::activation::costs_nothing(t, obs, slot, activated)
            {
                let free = vellum_card::Ability::cycling(vellum_card::ManaCost::NONE);
                return Some(vellum_card_text::render_ability_read(&free, &words));
            }
            // A reduction of its own, one another permanent's static ability makes, or the mana
            // cost of the card an effect gave the ability.
            if (t.can(vellum_engine::table::Capability::AbilityCostReduction)
                || activated.cost().is_its_mana_cost()
                || activated.cost().mana_cost_of().is_some())
                && let Some(mana) = activation_mana(t, obs, slot, activated)
                && mana != activated.cost().mana
            {
                if activated.is_reconfigure() {
                    let parts = activated.cost().parts();
                    let words = if parts.is_empty() {
                        format!("Reconfigure {}", mana_text(mana))
                    } else {
                        // The added mana is paid beside the printed choice.
                        let cost = vellum_card::Cost::of(mana, parts);
                        let paid = vellum_card_text::render_cost(&cost);
                        format!("Reconfigure\u{2014}{paid}")
                    };
                    let [attach, unattach] = reconfigure_choices(&words);
                    return Some(if activated.is_reconfigure_unattach() {
                        unattach
                    } else {
                        attach
                    });
                }
                let text =
                    vellum_card_text::render_activation_of(def, face, activated, &words, mana);
                return Some(match special_action_words(&text) {
                    Some(action) => action.to_owned(),
                    None => text,
                });
            }
            // The card that is shown does not print an ability of the text it took.
            if let Some(text) =
                super::super::exchanged_text::ability(t, obs, slot, (card, face, printed), &words)
            {
                return Some(text);
            }
            (card, face, printed, words)
        }
        Opt::Trigger(index) => {
            let trigger = obs.triggers()[Into::<usize>::into(index)];
            if let Some(text) = super::super::stack::radiation_text(t, trigger.of.card) {
                return Some(text.to_owned());
            }
            let words = obs.trigger_words(&trigger);
            let Some(ability) = trigger.of.ability.face_ability() else {
                let (def, up) = (t.def(trigger.of.card), trigger.of.face);
                let ability = trigger.of.ability;
                return super::super::keyword_line::cast_trigger(t, def, up, ability).or_else(
                    || {
                        let ability = ability.of_face(def.face(up));
                        Some(vellum_card_text::render_ability_read(ability, &words))
                    },
                );
            };
            (trigger.of.card, trigger.of.face, ability, words)
        }
        _ => return None,
    };
    let text = super::super::rules_text::unprinted_read(t, card, face, ability, &words)?;
    Some(match special_action_words(&text) {
        Some(action) => action.to_owned(),
        None => text,
    })
}
