//! Passages where a payment, or a return that may not happen, decides what becomes of a card,
//! and Oracle words the instructions as one.

use super::Ctx;
use crate::cost::CostPart;
use crate::Zone;
use crate::effect::{
    Amount, Comparison, Condition, Effect, Found, Objects, Players, PutOnto, Regeneration, build,
};
use crate::filter::{Filter, Stat, StatValue};
use crate::trigger::TriggerEvent;
use crate::{Subtype, Types};

/// The card a search found, or a random choice named.
static FOUND: Objects = Objects::Those;

/// An artifact found that is no dearer than the one sacrificed.
const NO_DEARER: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::AtMost,
    StatValue::Amount(&Amount::ManaValue(Objects::Sacrificed)),
);

/// "Pay {X}, where X is the difference."
static DIFFERENCE: Amount = Amount::Difference(
    &Amount::ManaValue(Objects::Those),
    &Amount::ManaValue(Objects::Sacrificed),
);

const YOUR_ENCHANTMENTS: Filter = Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Whose(&Players::You),
]);

const AURAS_ON_YOURS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::AttachedTo(&build::permanents(Filter::Whose(
        &Players::You,
    ))),
]);

const AURAS_ON_THEIR_ATTACKERS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::AttachedTo(&build::permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Attacking,
        Filter::Whose(&Players::EachOpponent),
    ]))),
]);

const THREE_KINDS: Filter =
    Filter::AnyOf(&[YOUR_ENCHANTMENTS, AURAS_ON_YOURS, AURAS_ON_THEIR_ATTACKERS]);

impl Ctx {
    /// The clauses of `effects` when they are one of the passages of this module.
    pub(super) fn paid_or_lost_passage(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.pays_the_difference(effects)
            .or_else(|| self.pays_life_to_keep_a_random_card(effects))
            .or_else(|| self.pays_after_a_card_returns(effects))
            .or_else(|| Self::returns_own_enchantments(effects))
    }

    /// "Sacrifice an artifact. If you do, search your library for an artifact card. If that
    /// card's mana value is less than or equal to the sacrificed artifact's mana value, put it
    /// onto the battlefield. If it's greater, you may pay {X}, where X is the difference. ..."
    fn pays_the_difference(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            sacrifice @ Effect::SacrificeChosen { .. },
            Effect::If {
                condition: Condition::Did,
                then:
                    Effect::Sequence(
                        [
                            search @ Effect::Search {
                                found: Found::KeepWithoutShuffle,
                                ..
                            },
                            Effect::If {
                                condition: found_one,
                                then:
                                    Effect::If {
                                        condition: Condition::Is(Objects::Those, dearness),
                                        then:
                                            Effect::PutOntoBattlefield(
                                                PutOnto {
                                                    objects: Objects::Those,
                                                    under: None,
                                                    tapped: false,
                                                    linked: false,
                                                    attacking: None,
                                                    counters: [],
                                                    changed: [],
                                                    attacking_if: None,
                                                    counters_if: None,
                                                },
                                            ),
                                        otherwise:
                                            Some(Effect::Sequence(
                                                [
                                                    Effect::MayPay {
                                                        player: Players::You,
                                                        cost,
                                                    },
                                                    Effect::If {
                                                        condition: Condition::Did,
                                                        then:
                                                            Effect::PutOntoBattlefield(
                                                                PutOnto {
                                                    objects: Objects::Those,
                                                    under: None,
                                                    tapped: false,
                                                    linked: false,
                                                    attacking: None,
                                                    counters: [],
                                                    changed: [],
                                                    attacking_if: None,
                                                    counters_if: None,
                                                },
                                                            ),
                                                        otherwise:
                                                            Some(Effect::PutIntoGraveyard(
                                                                Objects::Those,
                                                            )),
                                                    },
                                                ],
                                            )),
                                    },
                                otherwise: None,
                            },
                            Effect::Shuffle {
                                player: Players::You,
                            },
                        ],
                    ),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if *found_one != build::exists(&FOUND)
            || *dearness != NO_DEARER
            || cost.parts() != [CostPart::GenericFor(&DIFFERENCE)]
        {
            return None;
        }
        let mut clauses = self.effect(sacrifice);
        let sacrificed = self.sacrificed.clone()?;
        let searched = self.effect(search).join(", ");
        clauses.push(format!("if you do, {searched}"));
        clauses.extend([
            format!(
                "if that card's mana value is less than or equal to the sacrificed {sacrificed}'s \
                 mana value, put it onto the battlefield"
            ),
            "if it's greater, you may pay {X}, where X is the difference".to_owned(),
            "if you do, put it onto the battlefield".to_owned(),
            "if you don't, put it into its owner's graveyard".to_owned(),
            "then shuffle".to_owned(),
        ]);
        Some(clauses)
    }

    /// "Target player reveals a card at random from their hand. If it's a land card, that
    /// player discards it unless they pay 1 life. If it isn't a land card, the player discards
    /// it unless they pay life equal to its mana value."
    fn pays_life_to_keep_a_random_card(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChooseAtRandom(Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::Target(hand),
                filter: Filter::Any,
            }),
            Effect::Reveal(Objects::Those),
            Effect::If {
                condition: found_one,
                then:
                    Effect::If {
                        condition: Condition::Is(Objects::Those, Filter::Types(Types::LAND)),
                        then:
                            Effect::Unless {
                                effect: Effect::DiscardCards(Objects::Those),
                                player: Players::Target(payer),
                                cost: of_land,
                            },
                        otherwise:
                            Some(Effect::Unless {
                                effect: Effect::DiscardCards(Objects::Those),
                                player: Players::Target(other_payer),
                                cost: of_other,
                            }),
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if *found_one != build::exists(&FOUND) || payer != hand || other_payer != hand {
            return None;
        }
        let &[CostPart::Life(life)] = of_land.parts() else {
            return None;
        };
        if of_other.parts() != [CostPart::LifeFor(&Amount::ManaValue(Objects::Those))] {
            return None;
        }
        let who = self.player(Players::Target(*hand));
        self.plural = false;
        let mut clauses = vec![format!("{who} reveals a card at random from their hand")];
        clauses.extend([
            format!("if it's a land card, that player discards it unless they pay {life} life"),
            "if it isn't a land card, the player discards it unless they pay life equal to its \
             mana value"
                .to_owned(),
        ]);
        Some(clauses)
    }

    /// "Return that card to its owner's hand. If that card is returned to its owner's hand this
    /// way, you may pay {U}{U}{U}": the card a death trigger returns may be gone already.
    fn pays_after_a_card_returns(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            returns @ Effect::ReturnToHand(card),
            Effect::If {
                condition: Condition::Did,
                then: then @ Effect::Sequence([Effect::MayPay { .. }, ..]),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if self
            .trigger
            .is_none_or(|trigger| trigger.event != TriggerEvent::Dies)
        {
            return None;
        }
        let mut clauses = self.effect(returns);
        let card = self.objects(*card);
        let mut after = self.effect(then);
        if let Some(first) = after.first_mut() {
            first.insert_str(
                0,
                &format!("if {card} is returned to its owner's hand this way, "),
            );
        }
        clauses.extend(after);
        Some(clauses)
    }

    /// "Return to your hand all enchantments you both own and control, all Auras you own
    /// attached to permanents you control, and all Auras you own attached to attacking creatures
    /// your opponents control. Then destroy all other enchantments you control, ...": what was
    /// returned has left the battlefield, so destroying all of the three kinds destroys the
    /// others.
    fn returns_own_enchantments(effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ReturnToHand(returned),
            Effect::Destroy {
                objects: destroyed,
                regeneration: Regeneration::Allowed,
            },
        ] = effects
        else {
            return None;
        };
        let owned = build::permanents(Filter::All(&[
            Filter::Owned(&Players::You),
            THREE_KINDS,
        ]));
        if *returned != owned || *destroyed != build::permanents(THREE_KINDS) {
            return None;
        }
        Some(vec![
            "return to your hand all enchantments you both own and control, all Auras you own \
             attached to permanents you control, and all Auras you own attached to attacking \
             creatures your opponents control"
                .to_owned(),
            "then destroy all other enchantments you control, all other Auras attached to \
             permanents you control, and all other Auras attached to attacking creatures your \
             opponents control"
                .to_owned(),
        ])
    }
}
