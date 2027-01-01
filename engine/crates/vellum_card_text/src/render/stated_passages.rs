//! Passages about hands, the top of a library and exiled cards that Oracle text states in words
//! no one of their instructions has. Each reads the whole shape of its instructions, and of the
//! delayed ability they make, so another definition never gets these words.

use super::Ctx;
use super::filters::Kind;
use super::words::number;
use crate::effect::{Effect, FaceDownEffect, Found, KeywordEffect, Objects, Players};
use crate::{
    Ability, AbilityIx, Amount, Assigns, Behavior, CastTerms, Comparison, Condition, CostAction,
    CostPart, Duration, Filter, Governed, LibraryPosition, PickLimit, TriggerEvent, TurnStep, Zone,
};

/// "Pay N life", a cost of that and nothing else.
fn life_alone(cost: &crate::Cost) -> Option<u8> {
    match cost.parts() {
        &[CostPart::Life(life)] if cost.mana == crate::Cost::of_parts(&[]).mana => Some(life),
        _ => None,
    }
}

impl Ctx {
    /// The clauses of `effects` when they are one of the passages of this module.
    pub(super) fn stated_passage(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.discards_each_revealed(effects)
            .or_else(|| self.one_buried_rest_on_top(effects))
            .or_else(|| self.draws_and_reveals_instead(effects))
            .or_else(|| self.plays_a_random_card(effects))
            .or_else(|| self.keeps_exiled_cards_to_play(effects))
            .or_else(|| self.puts_the_exiled_on_the_bottom(effects))
            .or_else(|| self.no_damage_for_a_discard(effects))
            .or_else(|| self.life_and_return_later(effects))
            .or_else(|| self.discards_unless_put_on_top(effects))
    }

    /// The delayed ability `ix` of the face, if it waits for the next `step` of `whose`.
    fn waits_for(&self, ix: AbilityIx, step: TurnStep, whose: Players) -> Option<&'static Effect> {
        let ability: &'static Ability = self.face?.abilities.get(ix.index())?;
        let trigger = ability.trigger()?;
        let at = matches!(trigger.event, TriggerEvent::Step(waited) if waited == step);
        match ability.body() {
            Behavior::Data(body)
                if at
                    && trigger.delayed
                    && trigger.whose == whose
                    && ability.condition().is_none() =>
            {
                Some(body)
            }
            _ => None,
        }
    }

    /// "Target player reveals their hand. For each blue instant card revealed this way, that
    /// player discards that card unless they pay 4 life."
    fn discards_each_revealed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Reveal(Objects::InZoneOf {
                zone: Zone::Hand,
                players: &Players::Target(spec),
                filter: Filter::Any,
            }),
            Effect::ForEachObject {
                objects:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: &Players::Target(same),
                        filter,
                    },
                effect:
                    &Effect::Unless {
                        effect: &Effect::DiscardCards(Objects::Each),
                        player: Players::Target(who_pays),
                        cost,
                    },
            },
        ] = effects
        else {
            return None;
        };
        let life = life_alone(&cost).filter(|_| same == spec && who_pays == spec)?;
        let player = self.target(spec)?;
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        Some(vec![
            format!("{player} reveals their hand"),
            format!(
                "for each {card} revealed this way, that player discards that card unless they \
                 pay {life} life"
            ),
        ])
    }

    /// "Look at the top five cards of target opponent's library. Put one of those cards into
    /// that player's graveyard and the rest on top of their library in any order.", and "Target
    /// player reveals the top four cards of their library. You choose two of those cards and put
    /// them into that player's graveyard. Put the rest on top of their library in any order."
    fn one_buried_rest_on_top(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            shown,
            Effect::ChooseCards {
                player: Players::You,
                among,
                count: Amount::Fixed(chosen),
                limit: PickLimit::Exactly,
                ..
            },
            Effect::Keyword(&KeywordEffect::BuryThoseRestOnTop { among: rest_of }),
        ] = effects
        else {
            return None;
        };
        let (looked, revealed) = match shown {
            Effect::LookAt {
                player: Players::You,
                cards,
            } => (cards, false),
            Effect::Reveal(cards) => (cards, true),
            _ => return None,
        };
        let Objects::LibraryTop {
            players: &Players::Target(spec),
            count: &Amount::Fixed(count @ 2..),
        } = looked
        else {
            return None;
        };
        if among != looked || rest_of != looked {
            return None;
        }
        let player = self.target(spec)?;
        let top = number(count);
        Some(match (revealed, chosen) {
            (false, 1) => vec![
                format!("look at the top {top} cards of {player}'s library"),
                "put one of those cards into that player's graveyard and the rest on top of their \
                 library in any order"
                    .to_owned(),
            ],
            (true, 2..) => vec![
                format!("{player} reveals the top {top} cards of their library"),
                format!(
                    "you choose {} of those cards and put them into that player's graveyard",
                    number(chosen)
                ),
                "put the rest on top of their library in any order".to_owned(),
            ],
            _ => return None,
        })
    }

    /// "... they draw a card and reveal it instead. If it's a creature card, that player
    /// discards it unless they pay 3 life." The replacement's line says "instead".
    fn draws_and_reveals_instead(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Draw {
                player: Players::ThatPlayer,
                count: Amount::Fixed(1),
            },
            Effect::Reveal(Objects::Those),
            Effect::If {
                condition: Condition::CardIs(Objects::Those, filter),
                then:
                    &Effect::Unless {
                        effect: &Effect::DiscardCards(Objects::Those),
                        player: Players::ThatPlayer,
                        cost,
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let life = life_alone(&cost)?;
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        Some(vec![
            "they draw a card and reveal it".to_owned(),
            format!("if it's a {card}, that player discards it unless they pay {life} life"),
        ])
    }

    /// "That player exiles a card at random from their hand. The player may play that card
    /// this turn. At the beginning of the next end step, if the player hasn't played the card,
    /// they put it into their graveyard." A played card has left exile, so the delayed
    /// ability no longer finds it.
    fn plays_a_random_card(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::ChooseAtRandom(Objects::InZoneOf {
                zone: Zone::Hand,
                players: &Players::ThatPlayer,
                filter: Filter::Any,
            }),
            Effect::Exile(Objects::Those),
            Effect::PermitCast {
                player: Players::ThatPlayer,
                cards: Objects::Those,
                duration: Duration::EndOfTurn,
                terms,
            },
            Effect::Delay {
                ability,
                object: Some(Objects::Those),
                ..
            },
        ] = effects
        else {
            return None;
        };
        let body = self.waits_for(ability, TurnStep::End, Players::EachPlayer)?;
        if terms != CastTerms::PLAIN.played().worded_this_turn()
            || !matches!(body, Effect::PutIntoGraveyard(Objects::Carried))
        {
            return None;
        }
        Some(vec![
            "that player exiles a card at random from their hand".to_owned(),
            "the player may play that card this turn".to_owned(),
            "at the beginning of the next end step, if the player hasn't played the card, they \
             put it into their graveyard"
                .to_owned(),
        ])
    }

    /// "Exile the top three cards of your library face down. You may look at those cards for
    /// as long as they remain exiled. Until your next turn, you may play those cards. At the
    /// beginning of your next upkeep, put any of those cards you didn't play into your
    /// graveyard."
    fn keeps_exiled_cards_to_play(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownSeenBy {
                cards:
                    Objects::LibraryTop {
                        players: &Players::You,
                        count: &Amount::Fixed(count @ 2..),
                    },
                viewer: Players::You,
            })),
            Effect::Delay {
                ability,
                object: Some(Objects::Those),
                ..
            },
            Effect::PermitCast {
                player: Players::You,
                cards: Objects::Those,
                duration: Duration::UntilYourNextTurn,
                terms,
            },
        ] = effects
        else {
            return None;
        };
        let body = self.waits_for(ability, TurnStep::Upkeep, Players::You)?;
        if terms != CastTerms::PLAIN.played()
            || !matches!(body, Effect::PutIntoGraveyard(Objects::Carried))
        {
            return None;
        }
        Some(vec![
            format!(
                "exile the top {} cards of your library face down",
                number(count)
            ),
            "you may look at those cards for as long as they remain exiled".to_owned(),
            "until your next turn, you may play those cards".to_owned(),
            "at the beginning of your next upkeep, put any of those cards you didn't play into \
             your graveyard"
                .to_owned(),
        ])
    }

    /// "[Exile cards of your library.] At the beginning of the next end step, if any of those cards
    /// remain exiled, put them on the bottom of your library in any order."
    fn puts_the_exiled_on_the_bottom(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            exile @ Effect::Exile(Objects::LibraryTop {
                players: &Players::You,
                ..
            }),
            ref between @ ..,
            Effect::Delay {
                ability,
                object: Some(Objects::Those),
                ..
            },
        ] = effects
        else {
            return None;
        };
        let delayed: &'static Ability = self.face?.abilities.get(ability.index())?;
        let trigger = delayed.trigger()?;
        if !matches!(trigger.event, TriggerEvent::Step(TurnStep::End))
            || !trigger.delayed
            || trigger.whose != Players::EachPlayer
            || !matches!(
                delayed.body(),
                Behavior::Data(Effect::PutIntoLibrary {
                    objects: Objects::Carried,
                    position: LibraryPosition::BottomAnyOrder,
                })
            )
            || !matches!(
                delayed.condition(),
                Some(Condition::Compare(
                    Amount::Count(Objects::Carried),
                    Comparison::AtLeast,
                    Amount::Fixed(1)
                ))
            )
        {
            return None;
        }
        let mut before = vec![exile];
        before.extend_from_slice(between);
        let mut said = self.sequence(&before);
        said.push(
            "at the beginning of the next end step, if any of those cards remain exiled, put them \
             on the bottom of your library in any order"
                .to_owned(),
        );
        Some(said)
    }

    /// "Search your library for five cards, exile them in a face-down pile, and shuffle that
    /// pile. Then shuffle your library." Nobody may look at cards exiled face down by a
    /// search for it, so the pile needs no order of its own, and the search's own shuffle is
    /// the library's.
    pub(super) fn searches_into_a_pile(&self, search: &Effect) -> Option<Vec<String>> {
        let &Effect::Search {
            player: Players::You,
            filter: Filter::Any,
            count: Amount::Fixed(count @ 2..),
            found: Found::ExileFaceDown,
        } = search
        else {
            return None;
        };
        if !self.draws_from_a_pile() {
            return None;
        }
        Some(vec![
            format!(
                "search your library for {} cards, exile them in a face-down pile, and shuffle \
                 that pile",
                number(count)
            ),
            "then shuffle your library".to_owned(),
        ])
    }

    /// Whether an ability of the face takes cards from the pile it exiled at random, which is
    /// taking the top card of that pile once it has been shuffled. "The pile you exiled" is
    /// the cards of it that you own.
    fn draws_from_a_pile(&self) -> bool {
        self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| match ability.body() {
                Behavior::Data(effect) => effect.any(&|instruction| {
                    matches!(
                        instruction,
                        &Effect::ChooseAtRandom(
                            Objects::ExiledWithThis
                                | Objects::Matching(
                                    &Objects::ExiledWithThis,
                                    Filter::Owned(&Players::You),
                                ),
                        )
                    )
                }),
                Behavior::Custom(_) => false,
            })
        })
    }

    /// "The next time you would draw a card this turn, instead put the top card of the exiled
    /// pile into its owner's hand."
    pub(super) fn top_of_the_pile_instead(
        &self,
        player: Players,
        instead: &Effect,
    ) -> Option<String> {
        let (
            Players::You,
            &Effect::Sequence(
                &[
                    Effect::ChooseAtRandom(Objects::ExiledWithThis),
                    Effect::ReturnToHand(Objects::Those),
                ],
            ),
        ) = (player, instead)
        else {
            return None;
        };
        let searched = self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| match ability.body() {
                Behavior::Data(effect) => effect.any(&|instruction| {
                    matches!(
                        instruction,
                        Effect::Search {
                            found: Found::ExileFaceDown,
                            ..
                        }
                    )
                }),
                Behavior::Custom(_) => false,
            })
        });
        if !searched {
            return None;
        }
        Some(
            "the next time you would draw a card this turn, instead put the top card of the \
             exiled pile into its owner's hand"
                .to_owned(),
        )
    }

    /// "You may have it assign no combat damage this turn. If you do, defending player
    /// discards a card at random."
    fn no_damage_for_a_discard(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChangeRule {
                rule,
                duration: Duration::EndOfTurn,
            },
            Effect::DiscardAtRandom {
                player: Players::DefendingPlayer,
                count: Amount::Fixed(1),
            },
        ] = effects
        else {
            return None;
        };
        let assigns_nothing = matches!(
            rule.what,
            Governed::AssignsCombatDamage {
                creatures: Objects::AttachedTo,
                by: Assigns::Nothing,
            }
        );
        // Only an offered pair says "if you do": the offer waits for its first clause.
        if !assigns_nothing || !self.may {
            return None;
        }
        self.may = false;
        Some(vec![
            "you may have it assign no combat damage this turn".to_owned(),
            "if you do, defending player discards a card at random".to_owned(),
        ])
    }

    /// Whether this is an ability that an opponent's discard of its card triggers.
    fn discarded_by_opponent(&self) -> bool {
        self.trigger
            .is_some_and(|trigger| trigger.event == TriggerEvent::DiscardedByOpponent)
    }

    /// "Return this card from your graveyard to ... at the beginning of the next end step", of
    /// the card an opponent made you discard, if it is still where the discard put it.
    pub(super) fn discard_returns_later(
        &mut self,
        ability: AbilityIx,
        object: Option<Objects>,
    ) -> Option<String> {
        if !self.discarded_by_opponent() || object != Some(Objects::TriggeredOnIn(Zone::Graveyard))
        {
            return None;
        }
        let to = match self.waits_for(ability, TurnStep::End, Players::EachPlayer)? {
            Effect::ReturnToHand(Objects::Carried) => "your hand",
            Effect::PutOntoBattlefield(put)
                if put.objects == Objects::Carried
                    && put.under == Some(Players::You)
                    && !put.tapped
                    && !put.linked
                    && put.attacking.is_none()
                    && put.changed.is_empty()
                    && put.attacking_if.is_none()
                    && put.counters_if.is_none()
                    && matches!(
                        put.counters,
                        &[(crate::CounterKind::PlusOne, Amount::Fixed(1))]
                    ) =>
            {
                "the battlefield with a +1/+1 counter on it"
            }
            _ => return None,
        };
        Some(format!(
            "return {} from your graveyard to {to} at the beginning of the next end step",
            self.this
        ))
    }

    /// "Target player discards a card unless they put a card from their hand on top of their
    /// library. If that player discards a card this way, ..."
    fn discards_unless_put_on_top(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Unless {
                effect:
                    &Effect::Discard {
                        player: Players::Target(spec),
                        count: Amount::Fixed(1),
                    },
                player: Players::Target(payer),
                cost,
            },
            Effect::If {
                condition: Condition::Is(Objects::Discarded, Filter::Any),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let [CostPart::Chosen(CostAction::PutOnTop, chosen)] = cost.parts() else {
            return None;
        };
        if spec != payer || chosen.filter != Filter::Any || !cost.mana.is_zero() {
            return None;
        }
        let target = self.player(Players::Target(spec));
        let then = self.effect(then).join(", ");
        Some(vec![
            format!(
                "{target} discards a card unless they put a card from their hand on top of \
                 their library"
            ),
            format!("if that player discards a card this way, {then}"),
        ])
    }

    /// "You gain 2 life, and you return this card from your graveyard to your hand at the
    /// beginning of the next end step."
    fn life_and_return_later(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::GainLife {
                player: Players::You,
                amount: Amount::Fixed(life),
            },
            Effect::Delay {
                ability, object, ..
            },
        ] = effects
        else {
            return None;
        };
        let later = self.discard_returns_later(ability, object)?;
        Some(vec![format!("you gain {life} life, and you {later}")])
    }

    /// "Counter it if a card with the same name is in a graveyard or a nontoken permanent with
    /// the same name is on the battlefield."
    pub(super) fn countered_if_named_elsewhere(
        condition: Condition,
        then: &Effect,
    ) -> Option<Vec<String>> {
        let (
            Condition::Compare(
                Amount::Count(&Objects::And(
                    &Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &Players::EachPlayer,
                        filter: Filter::SameNameAs(&Objects::TriggeredOn),
                    },
                    &Objects::All {
                        zone: Zone::Battlefield,
                        filter:
                            Filter::All(
                                &[
                                    Filter::Not(&Filter::Token),
                                    Filter::SameNameAs(&Objects::TriggeredOn),
                                ],
                            ),
                    },
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Effect::Counter(Objects::TriggeredOn),
        ) = (condition, then)
        else {
            return None;
        };
        Some(vec![
            "counter it if a card with the same name is in a graveyard or a nontoken permanent \
             with the same name is on the battlefield"
                .to_owned(),
        ])
    }
}
