//! Passages about a hand, a library or a random card whose instructions Oracle words as one:
//! what a later instruction calls the cards depends on the earlier ones.

use super::Ctx;
use super::filters::Kind;
use super::words::number;
use crate::cost::CostPart;
use crate::effect::{Amount, Condition, Effect, Found, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::trigger::{Dealing, Trigger, TriggerEvent};
use crate::{Behavior, CastingKind, ChosenKind, Cost, Duration, Governed, TurnStep, When, Zone};
use vellum_card::DamageInstruction;

impl Ctx {
    /// The clauses of `effects` when they are one of the passages of this module.
    pub(super) fn library_passage(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.chooses_from_hand_then_searches(effects)
            .or_else(|| self.names_then_takes_from_the_top(effects))
            .or_else(|| self.random_discard_returned(effects))
            .or_else(|| self.searches_for_an_opponents_choice(effects))
            .or_else(|| self.discards_at_random_from_shown_hand(effects))
            .or_else(|| self.searches_instead_of_drawing(effects))
            .or_else(|| self.counts_the_chosen_color(effects))
            .or_else(|| self.returns_one_exiled_at_random(effects))
            .or_else(|| self.gains_the_combat_damage_if_kicked(effects))
    }

    /// "Target player reveals their hand, then you choose a card other than a basic land card
    /// from it. Search that player's graveyard, hand, and library for all cards with the same
    /// name as the chosen card and exile them." A kind of one word is left out as "a nonland
    /// card" instead.
    fn chooses_from_hand_then_searches(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            reveal @ Effect::Reveal(Objects::InZoneOf {
                zone: Zone::Hand,
                players: shown,
                filter: Filter::Any,
            }),
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: from,
                        filter: Filter::Not(left_out @ Filter::All(_)),
                    },
                prompt,
                optional: false,
                ..
            },
            search @ Effect::SearchZones {
                filter: Filter::SameNameAs(Objects::Those),
                found: Found::ExileAll,
                ..
            },
        ] = effects
        else {
            return None;
        };
        if shown != from || prompt.most != 1 {
            return None;
        }
        let shown = self.effect(reveal).join(", ");
        let card = Kind::Card(None);
        let left_out = self.noun(**left_out, card).indefinite(card);
        let mut clauses = vec![format!(
            "{shown}, then you choose a card other than {left_out} from it"
        )];
        clauses.extend(
            (self.effect(search).into_iter())
                .map(|clause| clause.replace("same name as it", "same name as the chosen card")),
        );
        Some(clauses)
    }

    /// "Choose a card name other than a basic land card name. Reveal the top seven cards of
    /// your library and put all of them with that name into your hand. Exile the rest."
    fn names_then_takes_from_the_top(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        const NAMED: Filter = Filter::Chosen(ChosenKind::CardName);
        let [
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::CardName,
                among: Some(Filter::Not(left_out)),
            },
            reveal @ Effect::Reveal(shown),
            Effect::ReturnToHand(Objects::Matching(taken, taken_filter)),
            Effect::Exile(Objects::Matching(rest, Filter::Not(rest_filter))),
        ] = effects
        else {
            return None;
        };
        let revealed = Objects::RevealedBy(&Players::You);
        if !matches!(shown, Objects::LibraryTop { .. })
            || (**taken, **rest) != (revealed, revealed)
            || (*taken_filter, **rest_filter) != (NAMED, NAMED)
        {
            return None;
        }
        let card = Kind::Card(None);
        let left_out = self.noun(**left_out, card).singular(card);
        let shown = self.effect(reveal).join(", ");
        Some(vec![
            format!("choose a card name other than a {left_out} name"),
            format!("{shown} and put all of them with that name into your hand"),
            "exile the rest".to_owned(),
        ])
    }

    /// "Discard a card at random. If you discard a creature card this way, return it from your
    /// graveyard to the battlefield unless any player pays 5 life."
    fn random_discard_returned(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            discard @ Effect::DiscardAtRandom {
                player: Players::You,
                count: Amount::Fixed(1),
            },
            Effect::If {
                condition: Condition::Is(Objects::Discarded, filter),
                then:
                    Effect::UnlessAny {
                        effect:
                            Effect::ReturnToBattlefield(Objects::Matching(
                                Objects::Discarded,
                                Filter::InZone(Zone::Graveyard),
                            )),
                        players: Players::EachPlayer,
                        cost,
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let &[CostPart::Life(life)] = cost.parts() else {
            return None;
        };
        if *cost != Cost::part(&cost.parts()[0]) {
            return None;
        }
        let mut clauses = self.effect(discard);
        let card = Kind::Card(None);
        let discarded = self.noun(*filter, card).indefinite(card);
        clauses.push(format!(
            "if you discard {discarded} this way, return it from your graveyard to the \
             battlefield unless any player pays {life} life"
        ));
        Some(clauses)
    }

    /// "Search your library for three cards and reveal them. Target opponent chooses one. Put
    /// that card into your hand and the rest into your graveyard. Then shuffle."
    fn searches_for_an_opponents_choice(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        const FOUND: Objects = Objects::RevealedBy(&Players::You);
        let [
            Effect::Search {
                player: Players::You,
                filter: Filter::Any,
                count: Amount::Fixed(count @ 2..),
                found: Found::KeepWithoutShuffle,
            },
            Effect::Reveal(Objects::Those),
            Effect::Choose {
                player: chooser @ Players::Target(_),
                among: FOUND,
                prompt,
                optional: false,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
            Effect::PutIntoGraveyard(FOUND),
            Effect::Shuffle {
                player: Players::You,
            },
        ] = effects
        else {
            return None;
        };
        if prompt.most != 1 {
            return None;
        }
        let chooser = self.player(*chooser);
        Some(vec![
            format!(
                "search your library for {} cards and reveal them",
                number(*count)
            ),
            format!("{chooser} chooses one"),
            "put that card into your hand and the rest into your graveyard".to_owned(),
            "then shuffle".to_owned(),
        ])
    }

    /// "Target opponent reveals their hand and discards a creature card at random."
    fn discards_at_random_from_shown_hand(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            reveal @ Effect::Reveal(Objects::InZoneOf {
                zone: Zone::Hand,
                players: shown,
                filter: Filter::Any,
            }),
            Effect::ChooseAtRandom(Objects::InZoneOf {
                zone: Zone::Hand,
                players: from,
                filter,
            }),
            Effect::DiscardCards(Objects::Those),
        ] = effects
        else {
            return None;
        };
        // One player only: from several hands together, one card would be discarded in all.
        if shown != from || !matches!(shown, Players::Target(_)) {
            return None;
        }
        let shown = self.effect(reveal).join(", ");
        let card = Kind::Card(None);
        let discarded = self.noun(*filter, card).indefinite(card);
        Some(vec![format!("{shown} and discards {discarded} at random")])
    }

    /// "You may search your library for a basic land card, reveal that card, put it into your
    /// hand, then shuffle. If you do, you skip your draw step this turn."
    fn searches_instead_of_drawing(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            search @ Effect::Search {
                player: Players::You,
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                ..
            },
            Effect::ChangeRule {
                rule,
                duration: Duration::EndOfTurn,
            },
        ] = effects
        else {
            return None;
        };
        if !self.may
            || rule.players != Players::You
            || !matches!(rule.what, Governed::TakeStep(TurnStep::Draw))
            || !matches!(rule.when, When::Never)
        {
            return None;
        }
        let mut clauses: Vec<String> = (self.effect(search).into_iter())
            .map(|clause| clause.replace(", reveal it, ", ", reveal that card, "))
            .collect();
        clauses.push("if you do, you skip your draw step this turn".to_owned());
        Some(clauses)
    }

    /// "Choose a color. [This] deals damage to each player equal to the number of creatures of
    /// that color that player controls."
    fn counts_the_chosen_color(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            choose @ Effect::ChooseValue {
                kind: ChosenKind::Color,
                among: None,
                ..
            },
            damage @ Effect::Damage(DamageInstruction::DealDamageSplit {
                parts: [(Recipients::Players(Players::EachPlayer), Amount::Count(_))],
                ..
            }),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(choose);
        clauses.extend((self.effect(damage).into_iter()).map(|clause| {
            clause.replace(
                "of the chosen color that player controls",
                "of that color that player controls",
            )
        }));
        Some(clauses)
    }

    /// "Choose a card at random that was exiled with [this]. Put that card into its owner's
    /// hand." A triggered ability words the same instructions as one sentence.
    fn returns_one_exiled_at_random(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChooseAtRandom(Objects::ExiledWithThis),
            Effect::ReturnToHand(Objects::Those),
        ] = effects
        else {
            return None;
        };
        if self.trigger.is_some() {
            return None;
        }
        Some(vec![
            format!("choose a card at random that was exiled with {}", self.this),
            "put that card into its owner's hand".to_owned(),
        ])
    }

    /// "Whenever that creature deals combat damage this turn, if this spell was kicked, you
    /// gain life equal to that damage", after the instruction before it.
    fn gains_the_combat_damage_if_kicked(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            first,
            kicked @ Effect::If {
                condition: Condition::Paid(CastingKind::Kicker),
                then:
                    Effect::Delay {
                        ability,
                        carrying: None,
                        ..
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let delayed = self.face?.abilities.get(ability.index())?;
        let combat_damage = matches!(
            delayed.trigger(),
            Some(Trigger {
                event: TriggerEvent::DealsDamage {
                    dealing: Dealing::Combat,
                    ..
                },
                ..
            })
        );
        if !combat_damage
            || !matches!(
                delayed.body(),
                Behavior::Data(Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Carried,
                })
            )
        {
            return None;
        }
        let mut clauses = self.effect(first);
        let said = self.effect(kicked).join(", ");
        let condition = format!("if {} was kicked, ", self.this);
        let trigger = (said.strip_prefix(&condition))
            .and_then(|rest| rest.strip_suffix(", you gain that much life"));
        clauses.push(match trigger {
            Some(trigger) => format!("{trigger}, {condition}you gain life equal to that damage"),
            None => said,
        });
        Some(clauses)
    }
}
