//! Sequences of instructions that Oracle text says as one passage of its own, which their
//! clauses written one at a time would not: a sacrifice by the controller of what granted the
//! ability, a look at the top card that may be played or cast, and a choice of which two
//! counters go on at once.

use super::Ctx;
use super::filters::Kind;
use super::words::{colors, keywords, list, number};
use crate::characteristics::Keywords;
use crate::cost::CostPart;
use crate::effect::build::onto_battlefield_under;
use crate::effect::{
    Amount, CastFace, ChoiceEffect, Comparison, Condition, Effect, Found, Objects, PickLimit,
    Players, Recipients, Regeneration, Taken,
};
use crate::effect::{LibraryOrder, LibraryRest};
use crate::filter::{Filter, StatValue};
use crate::trigger::{Dealing, Trigger, TriggerEvent};
use crate::{Behavior, ChosenKind, Duration, Modification, Subtype, TurnStep, Types, Zone};

/// "You cast it from your hand" asked of a permanent: it was cast from its owner's hand by its
/// owner, and you own it. The other condition says which player "you" is, so only the first is
/// said.
pub(super) fn as_you_cast_it(condition: Condition) -> Condition {
    match condition {
        Condition::All(
            &[
                cast @ Condition::CastFrom(Objects::TriggeredOn, Zone::Hand),
                Condition::Is(Objects::TriggeredOn, Filter::Owned(&Players::You)),
            ],
        ) => cast,
        other => other,
    }
}

/// The player whose whole hand `shown` is, and the player who chooses the card of it that is then
/// discarded.
fn discard_of_choice(
    shown: Objects,
    pick: &Effect,
    discard: &Effect,
) -> Option<(Players, Players)> {
    let (
        Objects::InZoneOf {
            zone: Zone::Hand,
            players: &hand,
            filter: Filter::Any,
        },
        &Effect::Choose {
            player: chooser,
            among:
                Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: &among,
                    filter: Filter::Any,
                },
            prompt,
            optional: false,
            ..
        },
        Effect::DiscardCards(Objects::Those),
    ) = (shown, pick, discard)
    else {
        return None;
    };
    (hand == among && prompt.most == 1).then_some((hand, chooser))
}

impl Ctx {
    /// The clauses of `effects` when they are one of the passages of this module.
    pub(super) fn whole_passage(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.library_passage(effects)
            .or_else(|| self.owned_chosen_then_played(effects))
            .or_else(|| self.all_counters_from_one_noted(effects))
            .or_else(|| self.counters_on_a_blocked_creature(effects))
            .or_else(|| self.cards_for_blocked_creatures(effects))
            .or_else(|| self.controller_sacrifices_and_draws(effects))
            .or_else(|| self.play_or_cast_top_card(effects))
            .or_else(|| self.pays_mana_value_of_target(effects))
            .or_else(|| self.tails_destroyed(effects))
            .or_else(|| Self::aimed_one_destroyed(effects))
            .or_else(|| self.kicked_lands_become_creatures(effects))
            .or_else(|| self.searches_for_each_who_lost_one(effects))
            .or_else(|| self.may_bury_what_was_looked_at(effects))
            .or_else(|| self.may_shuffle_what_was_looked_at(effects))
            .or_else(|| self.named_card_revealed_at_random(effects))
            .or_else(|| self.top_card_against_the_chosen_name(effects))
            .or_else(|| self.counters_for_each_card_discarded(effects))
            .or_else(|| self.least_one_destroyed(effects))
            .or_else(|| self.chosen_returned_to_hand(effects))
            .or_else(|| self.put_from_revealed_hand(effects))
            .or_else(|| self.chosen_type_revealed_sorted(effects))
            .or_else(|| super::chosen::first_type_becomes_second(effects))
            .or_else(|| self.random_revealed_and_discarded(effects))
            .or_else(|| self.hands_revealed_for_discards(effects))
            .or_else(|| self.owner_lost_it(effects))
            .or_else(|| self.attacks_the_opponent_chosen(effects))
            .or_else(|| self.roll_die_followup(effects))
            .or_else(|| self.revealed_below_the_result(effects))
            .or_else(|| self.attach_to_other_random_opponent(effects))
            .or_else(|| self.attackers_do_the_same(effects))
            .or_else(|| self.attacking_player_loses(effects))
            .or_else(|| self.pays_for_each_looked_at(effects))
            .or_else(|| self.divided_then_struck_back(effects))
            .or_else(|| self.owner_answers_with_yours(effects))
            .or_else(|| self.dug_card_gains_first(effects))
            .or_else(|| self.one_deals_none_another_is_dealt_none(effects))
            .or_else(|| self.highest_number_damaged(effects))
            .or_else(|| self.secret_numbers_result(effects))
            .or_else(|| self.draws_as_many(effects))
            .or_else(|| self.returns_linked_then_bottoms(effects))
            .or_else(|| self.secret_selections_sacrificed(effects))
            .or_else(|| Self::secret_creature_pair_destroyed(effects))
            .or_else(|| self.no_stronger_kept(effects))
            .or_else(|| self.milled_for_that_player(effects))
            .or_else(|| self.revealed_by_all(effects))
            .or_else(|| self.said_of_others(effects))
    }

    /// "Look at the top five cards of your library. For each card, put that card into your
    /// graveyard unless you pay 2 life. Then put the rest into your hand." The cards still
    /// being looked at after the payments are the rest.
    fn pays_for_each_looked_at(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::LookAt {
                player: Players::You,
                cards:
                    Objects::LibraryTop {
                        players: &Players::You,
                        ..
                    },
            },
            Effect::ForEachObject {
                objects: Objects::LookedAt,
                effect:
                    &Effect::Unless {
                        effect: &Effect::PutIntoGraveyard(Objects::Each),
                        player: Players::You,
                        cost,
                    },
            },
            Effect::ReturnToHand(Objects::LookedAt),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(&effects[0]);
        let pay = self.unless(Players::You, "you", cost);
        clauses.push(format!(
            "for each card, put that card into your graveyard unless {pay}"
        ));
        clauses.push("then put the rest into your hand".to_owned());
        Some(clauses)
    }

    /// "... deals damage divided as you choose among any number of target creatures. Each of
    /// those creatures deals damage equal to its power to this creature."
    fn divided_then_struck_back(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            divided @ Effect::DealDamage {
                to: Recipients::Permanents(among @ Objects::Target(_)),
                amount: Amount::Divided { .. },
            },
            Effect::DealDamageFrom {
                from,
                to,
                amount: Amount::Power(struck),
            },
        ] = effects
        else {
            return None;
        };
        if from != among || struck != from {
            return None;
        }
        let mut clauses = self.effect(divided);
        let (each, _) = self.for_each_named(*from);
        let to = match **to {
            // Named again, never "it", which would read as one of the creatures.
            Recipients::Permanents(Objects::This) => self.this.clone(),
            other => self.recipients(other),
        };
        clauses.push(format!(
            "each {each} deals damage equal to its power to {to}"
        ));
        Some(clauses)
    }

    /// "Put a creature card from among them onto the battlefield. It gains '...'. Then put the
    /// rest of the revealed cards on the bottom of your library in any order": the card gains
    /// its ability before the rest are moved.
    fn dug_card_gains_first(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            dig @ Effect::Dig {
                player: Players::You,
                library: None,
                take: Taken::ChooseRevealed(_),
                top: 0,
                rest: LibraryRest::Bottom(LibraryOrder::Any),
                ..
            },
            gains @ Effect::Modify {
                objects: Objects::Those,
                modifications: [Modification::Grant(_)],
                ..
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(dig);
        // The last clause of the look says where the rest go, so it is said again at the end.
        clauses.pop();
        clauses.extend(self.effect(gains));
        clauses.push(
            "then put the rest of the cards revealed this way on the bottom of your library in \
             any order"
                .to_owned(),
        );
        Some(clauses)
    }

    /// "Choose a card type, then reveal the top four cards of your library. Put all cards of the
    /// chosen type revealed this way into your hand and the rest into your graveyard."
    fn chosen_type_revealed_sorted(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            // A chosen name is worded another way: "with that name from among them".
            choice @ Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::CardType,
                ..
            },
            reveal @ Effect::Reveal(Objects::LibraryTop {
                players: Players::You,
                ..
            }),
            Effect::ReturnToHand(Objects::Matching(Objects::RevealedBy(Players::You), kept)),
            Effect::PutIntoGraveyard(Objects::Matching(
                Objects::RevealedBy(Players::You),
                Filter::Not(&rest),
            )),
        ] = effects
        else {
            return None;
        };
        if kept != rest {
            return None;
        }
        let choice = self.effect(&choice).concat();
        let reveal = self.effect(&reveal).concat();
        let kind = Kind::Card(None);
        let cards = self.noun(kept, kind).plural(kind);
        Some(vec![
            format!("{choice}, then {reveal}"),
            format!(
                "put all {cards} revealed this way into your hand and the rest into your graveyard"
            ),
        ])
    }

    /// "Target player reveals two cards at random from their hand, then discards each nonland
    /// card revealed this way."
    fn random_revealed_and_discarded(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::ChooseRandomUpTo {
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: &Players::Target(spec),
                        filter: Filter::Any,
                    },
                count: Amount::Fixed(count @ 2..),
            },
            Effect::Reveal(Objects::Those),
            Effect::DiscardCards(Objects::Matching(Objects::Those, filter)),
        ] = effects
        else {
            return None;
        };
        let player = self.target(spec)?;
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        Some(vec![format!(
            "{player} reveals {} cards at random from their hand, then discards each {card} \
             revealed this way",
            number(count)
        )])
    }

    /// "Reveal your hand and discard a card of target opponent's choice. Then that player reveals
    /// their hand and discards a card of your choice."
    fn hands_revealed_for_discards(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [first @ .., Effect::Reveal(their_shown), their_pick, theirs] = effects else {
            return None;
        };
        let [Effect::Reveal(your_shown), your_pick, yours] = first else {
            return None;
        };
        let (your_hand, spec) = discard_of_choice(*your_shown, your_pick, yours)?;
        let (their_hand, chooser) = discard_of_choice(*their_shown, their_pick, theirs)?;
        let (Players::You, Players::Target(spec)) = (your_hand, spec) else {
            return None;
        };
        if their_hand != Players::Target(spec) || chooser != Players::You {
            return None;
        }
        let opponent = self.target(spec)?;
        Some(vec![
            format!("reveal your hand and discard a card of {opponent}'s choice"),
            "then that player reveals their hand and discards a card of your choice".to_owned(),
        ])
    }

    /// "That player sacrifices it. If the player does, this creature deals 7 damage to the
    /// player": of an ability that triggers while a player other than the owner controls its
    /// source, so its controller is the player the trigger names.
    fn owner_lost_it(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Sacrifice(Objects::This),
            Effect::If {
                condition: Condition::Did,
                then:
                    Effect::DealDamage {
                        to: Recipients::Players(Players::You),
                        amount: Amount::Fixed(damage),
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let event = self.ability.and_then(|ability| ability.trigger())?.event;
        if !matches!(
            event,
            TriggerEvent::State(&Condition::Is(
                Objects::This,
                Filter::Not(Filter::OwnedByController)
            ))
        ) {
            return None;
        }
        Some(vec![
            "that player sacrifices it".to_owned(),
            format!(
                "if the player does, {} deals {damage} damage to the player",
                self.this
            ),
        ])
    }

    /// "You gain that much life and attacking player loses that much life": the active player of
    /// a combat damage trigger is the attacking player (see CR 508.1).
    fn attacking_player_loses(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            gain @ Effect::GainLife {
                player: Players::You,
                amount: Amount::Carried,
            },
            Effect::LoseLife {
                player: Players::Who(Players::EachPlayer, Condition::TurnOf(Players::You)),
                amount: Amount::Carried,
            },
        ] = effects
        else {
            return None;
        };
        let event = self.ability.and_then(|ability| ability.trigger())?.event;
        if !matches!(
            event,
            TriggerEvent::IsDealtDamage {
                dealing: Dealing::Combat,
                ..
            }
        ) {
            return None;
        }
        let gain = self.effect(gain).concat();
        Some(vec![format!(
            "{gain} and attacking player loses that much life"
        )])
    }

    /// "Enchanted permanent's controller sacrifices it": the permanent may be another
    /// player's, and only its controller can sacrifice it (see CR 701.21a).
    pub(super) fn host_controller_sacrifices(&mut self) -> String {
        format!("{}'s controller sacrifices it", self.attached_to())
    }

    /// "Search your library for ... Forest cards, put them onto the battlefield tapped, then
    /// shuffle. If this spell was kicked, untap all Forests put onto the battlefield this way.
    /// They become 3/3 green creatures with haste that are still lands."
    fn kicked_lands_become_creatures(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            search @ Effect::Search {
                filter: filter @ Filter::SubtypeWord(word),
                found: Found::OntoBattlefieldTapped,
                ..
            },
            Effect::If {
                condition,
                then:
                    Effect::Sequence(
                        [
                            Effect::Untap(Objects::Those),
                            Effect::Modify {
                                objects: Objects::Those,
                                modifications:
                                    [
                                        Modification::SetBasePt(
                                            Amount::Fixed(power),
                                            Amount::Fixed(toughness),
                                        ),
                                        Modification::AddTypes(Types::CREATURE),
                                        Modification::SetColorWords(color),
                                        Modification::AddKeywords(gained),
                                    ],
                                duration: Duration::Indefinite,
                            },
                        ],
                    ),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if !matches!(
            word.read(&self.words),
            Subtype::Plains
                | Subtype::Island
                | Subtype::Swamp
                | Subtype::Mountain
                | Subtype::Forest
        ) {
            return None;
        }
        let mut clauses = self.effect(search);
        let condition = self.condition(*condition);
        let kind = Kind::Permanent;
        let lands = self.noun(*filter, kind).plural(kind);
        clauses.push(format!(
            "if {condition}, untap all {lands} put onto the battlefield this way"
        ));
        clauses.push(format!(
            "they become {power}/{toughness} {} creatures with {} that are still lands",
            list(&colors(color.read(&self.words)), "and"),
            list(&keywords(*gained), "and")
        ));
        Some(clauses)
    }

    /// "Destroy the creature with the least power. It can't be regenerated. If two or more
    /// creatures are tied for least power, you choose one of them": a choice of one among
    /// those with the least, which asks nothing where there is only one.
    fn least_one_destroyed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter:
                            Filter::All(
                                [
                                    kind_of,
                                    Filter::Stat {
                                        stat,
                                        cmp: Comparison::AtMost,
                                        value:
                                            StatValue::Amount(Amount::Least(
                                                least,
                                                Objects::All {
                                                    zone: Zone::Battlefield,
                                                    filter: among,
                                                },
                                            )),
                                    },
                                ],
                            ),
                    },
                prompt,
                optional: false,
                hidden: false,
            },
            Effect::Destroy {
                objects: Objects::Those,
                regeneration: Regeneration::Forbidden,
            },
        ] = effects
        else {
            return None;
        };
        if *stat != *least || *kind_of != *among || prompt.most != 1 {
            return None;
        }
        let kind = Kind::Permanent;
        let noun = self.noun(*kind_of, kind);
        let (one, many, stat) = (noun.singular(kind), noun.plural(kind), stat.name());
        Some(vec![
            format!("destroy the {one} with the least {stat}"),
            "it can't be regenerated".to_owned(),
            format!("if two or more {many} are tied for least {stat}, you choose one of them"),
        ])
    }

    /// "Return two creatures you control to their owner's hand": chosen as the instruction is
    /// carried out, and said in one sentence.
    fn chosen_returned_to_hand(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        // "You may put a creature card and/or a land card from among them into your hand",
        // of the cards the instruction before moved.
        if let &[
            Effect::ChooseCards {
                player: Players::You,
                among: Objects::Matching(&Objects::Those, Filter::AnyOf(kinds)),
                limit: PickLimit::OneOfEach,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
        ] = effects
        {
            let each = self.one_of_each_kind(kinds, "and/or");
            return Some(vec![format!(
                "you may put {each} from among them into your hand"
            )]);
        }
        let &[
            Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                count: Amount::Fixed(count @ 2..),
                limit: PickLimit::Exactly,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
        ] = effects
        else {
            return None;
        };
        // Creatures anyone controls are returned to "their owners' hands".
        if !matches!(filter, Filter::All(parts) if parts.contains(&Filter::Whose(&Players::You))) {
            return None;
        }
        let kind = Kind::Permanent;
        let chosen = self.noun(filter, kind).plural(kind);
        Some(vec![format!(
            "return {} {chosen} to their owner's hand",
            number(count)
        )])
    }

    /// "Target opponent reveals their hand. You may put a creature card from it onto the
    /// battlefield under your control. That creature gains haste. Sacrifice it at the
    /// beginning of the next end step."
    fn put_from_revealed_hand(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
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
                        filter,
                    },
                prompt,
                optional: true,
                hidden: false,
            },
            Effect::PutOntoBattlefield(put),
            Effect::Modify {
                objects: Objects::Those,
                modifications: [Modification::AddKeywords(gained)],
                duration: Duration::Indefinite,
            },
            Effect::Delay {
                ability,
                carrying: None,
                object: Some(Objects::Those),
                player: None,
            },
        ] = effects
        else {
            return None;
        };
        let delayed = self.face?.abilities.get(ability.index())?;
        if shown != from
            || prompt.most != 1
            || delayed.condition().is_some()
            || **put != onto_battlefield_under(Objects::Those, Players::You)
            || !matches!(
                delayed.trigger(),
                Some(Trigger {
                    event: TriggerEvent::Step(TurnStep::End),
                    whose: Players::EachPlayer,
                    delayed: true,
                    next_turn: false,
                    ..
                })
            )
            || !matches!(
                delayed.body(),
                Behavior::Data(Effect::Sacrifice(Objects::CarriedYouControl))
            )
        {
            return None;
        }
        let mut clauses = self.effect(reveal);
        let card = Kind::Card(None);
        let chosen = self.noun(*filter, card).indefinite(card);
        let kind = Kind::Permanent;
        let that = self.noun(*filter, kind).singular(kind);
        clauses.push(format!(
            "you may put {chosen} from it onto the battlefield under your control"
        ));
        clauses.push(format!(
            "that {that} gains {}",
            list(&keywords(*gained), "and")
        ));
        clauses.push("sacrifice it at the beginning of the next end step".to_owned());
        Some(clauses)
    }

    /// "You may pay {X}. If you do, return another target Zombie creature card with mana value X from
    /// your graveyard to the battlefield": a payment of the target's mana value, which the text
    /// calls X before it names the target.
    fn pays_mana_value_of_target(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::MayPay {
                player: Players::You,
                cost,
            },
            Effect::If {
                condition: Condition::Did,
                then: then @ Effect::ReturnToBattlefield(returned @ Objects::Target(_)),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let [CostPart::GenericFor(Amount::ManaValue(priced))] = cost.parts() else {
            return None;
        };
        if priced != returned {
            return None;
        }
        let then = self.effect(then).concat();
        let (card, from) = then.split_once(" from ")?;
        Some(vec![
            "you may pay {X}".to_owned(),
            format!("if you do, {card} with mana value X from {from}"),
        ])
    }

    /// "Flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy each creature
    /// whose coin comes up tails."
    fn tails_destroyed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(flip @ ChoiceEffect::FlipCoinForEach { .. }),
            Effect::Destroy {
                objects: Objects::Those,
                ..
            },
        ] = effects
        else {
            return None;
        };
        Some(vec![
            self.choice(flip),
            "destroy each creature whose coin comes up tails".to_owned(),
        ])
    }

    /// "Destroy one of those permanents at random": one with a counter, of those the ability's
    /// condition counted, passing over any that is indestructible.
    fn aimed_one_destroyed(effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChooseAtRandom(Objects::All {
                filter:
                    Filter::All(
                        [
                            Filter::All([_, Filter::WithCounter(Some(_))]),
                            Filter::Not(Filter::Keywords(Keywords::INDESTRUCTIBLE)),
                        ],
                    ),
                ..
            }),
            Effect::Destroy {
                objects: Objects::Those,
                ..
            },
        ] = effects
        else {
            return None;
        };
        Some(vec!["destroy one of those permanents at random".to_owned()])
    }

    /// "Hold for Ransom's controller sacrifices it and draws a card", in an ability that an
    /// Aura grants, and "this Aura's controller sacrifices it, then draws two cards", in an
    /// Aura's own ability that its controller's opponents activate.
    fn controller_sacrifices_and_draws(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Sacrifice(Objects::Matching(sacrificed, Filter::Any)),
            Effect::Draw {
                player: Players::ControllerOf(drawer),
                count,
            },
        ] = effects
        else {
            return None;
        };
        let sentence = match (sacrificed, drawer, count) {
            (Objects::Granter, Objects::Granter, Amount::Fixed(1)) => {
                format!("{}'s controller sacrifices it and draws a card", self.name)
            }
            (Objects::This, Objects::Those, Amount::Fixed(2)) => {
                format!(
                    "{}'s controller sacrifices it, then draws two cards",
                    self.this
                )
            }
            _ => return None,
        };
        Some(vec![sentence])
    }

    /// "Look at the top card of your library. You may play a land from the top of your library
    /// or cast a spell with mana value less than or equal to the damage dealt from the top of
    /// your library without paying its mana cost. If you don't, put that card into your hand."
    fn play_or_cast_top_card(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::LookAt {
                player: Players::You,
                cards,
            },
            Effect::MayCast {
                player: Players::You,
                card,
                terms,
                free_below: Some(Amount::Plus(1, Amount::Carried)),
                copy: false,
                face: CastFace::Played,
                ..
            },
            Effect::If {
                then: Effect::ReturnToHand(kept),
                otherwise: None,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let damaged = self
            .ability
            .and_then(|ability| ability.trigger())
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::DealsDamage { .. }));
        if !damaged || !terms.free || card != cards || kept != cards {
            return None;
        }
        Some(vec![
            format!("look at {}", self.objects(*cards)),
            "you may play a land from the top of your library or cast a spell with mana value \
             less than or equal to the damage dealt from the top of your library without paying \
             its mana cost"
                .to_owned(),
            "if you don't, put that card into your hand".to_owned(),
        ])
    }

    /// "[Do this] or [do that]", but for the choice of which two counters go on at once.
    pub(super) fn one_of_instructions(&mut self, options: &'static [Effect]) -> Vec<String> {
        self.counter_and_one_of_counters(options)
            .or_else(|| self.chosen_direction(options))
            .or_else(|| self.rotated_either_way(options))
            .or_else(|| self.destroys_either(options))
            .or_else(|| self.gains_chosen_ability(options))
            .unwrap_or_else(|| self.either_instruction(options))
    }

    /// "Choose up to one target creature. Put a +1/+1 counter and a counter from among flying,
    /// first strike, lifelink, or vigilance on it": one choice of which two counters go on at
    /// once.
    fn counter_and_one_of_counters(&mut self, options: &[Effect]) -> Option<Vec<String>> {
        let mut target = None;
        let mut fixed = None;
        let mut names = Vec::new();
        for option in options {
            let Effect::AddCounterKinds {
                objects: Objects::Target(spec),
                kinds: &[(both, 1), (one, 1)],
            } = *option
            else {
                return None;
            };
            if *target.get_or_insert(spec) != spec || *fixed.get_or_insert(both) != both {
                return None;
            }
            names.push(one.name().to_owned());
        }
        let (spec, fixed) = (target?, fixed?);
        if !self.targets.get(spec.index())?.optional {
            return None;
        }
        let chosen = self.target(spec)?;
        Some(vec![
            format!("choose {chosen}"),
            format!(
                "put a {} counter and a counter from among {} on it",
                fixed.name(),
                list(&names, "or")
            ),
        ])
    }
}
