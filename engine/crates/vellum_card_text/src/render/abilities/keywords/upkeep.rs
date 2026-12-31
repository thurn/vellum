//! The keyword lines that are a price to keep or target a permanent, cumulative upkeep and
//! ward, and annihilator's.

use super::super::{Ability, Amount, Behavior, Ctx, Effect, Objects, mana_text};
use crate::render::words::capitalized;

impl Ctx {
    /// Cumulative upkeep's whole ability (CR 702.24a): a mana cost follows the keyword after a
    /// space, and any other cost or an action after a dash, as a sentence. A lone symbol of two
    /// colors is said as a choice of them, "{G} or {W}".
    pub(in crate::render) fn cumulative_upkeep(
        &mut self,
        ability: &Ability,
        reminder: bool,
    ) -> String {
        let cost = ability.cost();
        let keyword = if let Behavior::Data(Effect::Keyword(
            crate::KeywordEffect::CumulativeUpkeepAction(upkeep),
        )) = ability.body()
        {
            let action = self.cumulative_upkeep_action_text(upkeep);
            format!("Cumulative upkeep\u{2014}{action}")
        } else if cost.parts().is_empty() {
            let mana = mana_text(cost.mana);
            let lone = cost.mana.hybrid.pairs().count() == 1 && cost.mana.symbol_count() == 1;
            let mana = if lone {
                mana.replace('/', "} or {")
            } else {
                mana
            };
            format!("Cumulative upkeep {mana}")
        } else if let ([crate::CostPart::Life(n)], false) = (cost.parts(), cost.mana.is_zero()) {
            // Infernal Darkness: mana and life are one payment.
            let mana = mana_text(cost.mana);
            format!("Cumulative upkeep\u{2014}Pay {mana} and {n} life.")
        } else {
            format!("Cumulative upkeep\u{2014}{}.", self.cost_text(cost))
        };
        if !reminder {
            return keyword;
        }
        let snow = if cost.mana.snow() > 0 {
            " {S} can be paid with one mana from a snow source."
        } else {
            ""
        };
        format!(
            "{keyword} (At the beginning of your upkeep, put an age counter on this permanent, \
             then sacrifice it unless you pay its upkeep cost for each age counter on it.{snow})"
        )
    }

    pub(in crate::render) fn cumulative_upkeep_action_text(
        &mut self,
        upkeep: &crate::UpkeepAction,
    ) -> String {
        if let crate::UpkeepLimit::CardsOfOneGraveyard(n) = upkeep.limit
            && matches!(
                upkeep.each,
                Effect::Sequence([
                    Effect::ChooseCards { .. },
                    Effect::PutIntoLibrary {
                        objects: Objects::Those,
                        position: crate::LibraryPosition::Bottom
                            | crate::LibraryPosition::BottomAnyOrder,
                    },
                ])
            )
        {
            let cards = crate::render::words::counted(n, "card", "cards");
            return format!(
                "Put {cards} from a single graveyard on the bottom of their owner's library."
            );
        }
        if let Effect::Sequence(
            [
                Effect::ChooseValue {
                    player: crate::Players::You,
                    kind: crate::ChosenKind::Opponent,
                    among: None,
                },
                Effect::GainLife {
                    player: crate::Players::Chosen,
                    amount,
                },
            ],
        ) = upkeep.each
        {
            return format!("An opponent gains {} life.", self.amount(*amount));
        }
        if let Effect::Sequence(
            [
                Effect::Choose { among, .. },
                Effect::Modify {
                    objects: Objects::Those,
                    modifications: [crate::Modification::ControlBy(crate::Players::You)],
                    ..
                },
            ],
        ) = upkeep.each
        {
            return format!("Gain control of {}.", self.one_of(*among));
        }
        if let Effect::Sequence(
            [
                Effect::Choose { among, .. },
                Effect::AddCounters {
                    objects: Objects::Those,
                    kind,
                    count: Amount::Fixed(n),
                },
            ],
        ) = upkeep.each
        {
            let singular = format!("{} counter", kind.name());
            let plural = format!("{} counters", kind.name());
            let counters = crate::render::words::counted(*n, &singular, &plural);
            return format!("Put {counters} on {}.", self.one_of(*among));
        }
        if let Effect::Sequence(
            [
                Effect::ChooseValue {
                    player: crate::Players::You,
                    kind: crate::ChosenKind::Opponent,
                    among: None,
                },
                create @ Effect::CreateTokens {
                    player: crate::Players::Chosen,
                    ..
                },
            ],
        ) = upkeep.each
        {
            let said = super::super::sentences(&self.effect(create));
            if let Some((_, token)) = said.split_once(" creates ") {
                return format!("Have an opponent create {token}");
            }
        }
        let clauses = self.effect(upkeep.each);
        super::super::sentences(&clauses)
    }

    /// Ward's whole ability (CR 702.21a): a cost of mana alone follows the keyword after a
    /// space, "Ward {4}", and any other cost after a dash, as a sentence, "Ward—Pay 2 life.".
    /// Oracle prints no reminder text for it.
    pub(super) fn ward(&mut self, ability: &Ability) -> Option<String> {
        let cost = ability.ward_cost()?;
        Some(if cost.parts().is_empty() {
            format!("Ward {}", mana_text(cost.mana))
        } else if let [crate::CostPart::GenericFor(amount)] = cost.parts() {
            // "Ward {X}, where X is the number of experience counters you have."
            format!("Ward {}", self.generic_for(**amount))
        } else {
            format!("Ward\u{2014}{}.", self.cost_text(&cost))
        })
    }

    /// "Annihilator 2", or with an amount "Ulamog has annihilator X, where X is the number of
    /// +1/+1 counters on it."
    pub(super) fn annihilator_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        if let Some(n) = ability.annihilator_count() {
            return Some(annihilator(n, reminder));
        }
        let x = ability.annihilator_amount()?;
        let before = std::mem::replace(&mut self.this_is_it, true);
        let x = self.amount(x);
        self.this_is_it = before;
        let this = capitalized(&self.this);
        Some(format!("{this} has annihilator X, where X is {x}."))
    }
}

/// Annihilator's whole ability (CR 702.86a), "Annihilator 2", with Oracle's reminder text.
fn annihilator(n: u8, reminder: bool) -> String {
    if reminder {
        let permanents = crate::render::words::counted(n, "permanent", "permanents");
        format!(
            "Annihilator {n} (Whenever this creature attacks, defending player sacrifices \
             {permanents} of their choice.)"
        )
    } else {
        format!("Annihilator {n}")
    }
}
