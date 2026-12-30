//! Which two adjacent instructions are written together.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{number, with_article};
use crate::effect::{
    Amount, Arrival, ChoiceEffect, Condition, Effect, Objects, PickLimit, Players,
};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// Renders two adjacent instructions when their combined wording depends on both.
    pub(super) fn join_pair(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        if let Some(said) = self.constrained_pair(effect, next) {
            return Some(said);
        }
        self.hidden_put(effect, next)
            .or_else(|| Ctx::one_of_the_top_put(effect, next))
            .or_else(|| self.discards_one_of_their_choice(effect, next))
            .or_else(|| self.hidden_put_face_down(effect, next))
            .or_else(|| self.mill_then_exile_graveyard(effect, next))
            .or_else(|| self.hidden_put_blocking(effect, next))
            .or_else(|| self.hidden_put_counted(effect, next))
            .or_else(|| self.commander_put(effect, next))
            .or_else(|| self.both_undaunted(effect, next))
            .or_else(|| self.return_one_onto_battlefield(effect, next))
            .or_else(|| self.put_up_to_from_hand_or_graveyard(effect, next))
            .or_else(|| self.explored_twice(previous, effect, next))
            .or_else(|| self.manifested_dread_twice(effect, next))
            .or_else(|| self.chosen_cards_returned(previous, effect, next))
            .or_else(|| self.chosen_attach(effect, next))
            .or_else(|| self.chapter_self_return(effect, next))
            .or_else(|| self.put_one_of_each_graveyard(effect, next))
            .or_else(|| self.any_number_and(effect, next))
            .or_else(|| self.up_to_total_returned(effect, next))
            .or_else(|| self.distinct_returned(effect, next))
            .or_else(|| self.most_of_each_returned(effect, next))
            .or_else(|| self.one_sacrificed(effect, next))
            .or_else(|| self.chosen_put(previous, effect, next))
            .or_else(|| self.chosen_hand_from_among(previous, effect, next))
            .or_else(|| self.chosen_exile(effect, next))
            .or_else(|| self.chosen_cards_exiled(effect, next))
            .or_else(|| self.opposing_exile(effect, next))
            .or_else(|| self.graveyard_card_exiled(effect, next))
            .or_else(|| self.own_graveyard_card_may_be_exiled(effect, next))
            .or_else(|| self.up_to_one_exiled(effect, next))
            .or_else(|| self.exiled_card_put_into_graveyard(effect, next))
            .or_else(|| self.exile_two_targets(effect, next))
            .or_else(|| self.chosen_return_to_hand(effect, next))
            .or_else(|| self.chosen_at_random(effect, next))
            .or_else(|| self.several_at_random_returned(effect, next))
            .or_else(|| self.revealed_at_random(effect, next))
            .or_else(|| self.looked_at_random(effect, next))
            .or_else(|| self.chosen_put_on_top(effect, next))
            .or_else(|| self.chosen_and_graveyard_exiled(effect, next))
            .or_else(|| self.chosen_from_own_graveyard_exiled(effect, next))
            .or_else(|| self.discard_up_to_then_draw(effect, next))
            .or_else(|| self.revealed_hand_discard_all(effect, next))
            .or_else(|| self.grant_hexproof_together(effect, next))
            .or_else(|| self.gain_protection_together(effect, next))
            .or_else(|| self.chosen_attached_to_an_opponent(effect, next))
            .or_else(|| self.shuffle_then_mill(effect, next))
            .or_else(|| self.counter_on_one_of_targets(effect, next))
            .or_else(|| self.chosen_then_countered(effect, next))
            .or_else(|| self.chosen_then_copied(effect, next))
            .or_else(|| super::chosen::exiled_from_graveyard_with_counter(effect, next))
            .or_else(|| self.exiled_with_counter(effect, next))
            .or_else(|| self.this_way_pair(effect, next))
            .or_else(|| for_each_kept_on_top(previous, effect, next))
            .or_else(|| self.both_gain_life(effect, next))
            .or_else(|| self.chosen_colors(effect, next))
            .or_else(|| self.pay_positive_counters(effect, next))
            .or_else(|| self.lowest_life_gains_control(effect, next))
            .or_else(|| self.reveal_one_per_color_then_cast(effect, next))
            .or_else(|| self.while_top_of_library(effect, next))
    }

    /// "Reveal cards ... For each of those colors, you may exile a card of that color from among
    /// the revealed cards. Then shuffle. You may cast the exiled cards this turn."
    fn reveal_one_per_color_then_cast(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let (
            Effect::Choice(ChoiceEffect::RevealUntilMatches {
                count,
                filter,
                take: take @ crate::effect::RevealSelection::OnePerColor(_),
                shuffle_rest,
            }),
            Effect::PermitCast {
                player: Players::You,
                cards: Objects::Those,
                duration: crate::Duration::EndOfTurn,
                terms,
            },
        ) = (effect, next)
        else {
            return None;
        };
        if *terms != crate::CastTerms::PLAIN {
            return None;
        }
        let first = self.reveal_until_matches(**count, **filter, *take, *shuffle_rest);
        Some(format!("{first}. You may cast the exiled cards this turn"))
    }

    /// Renders a single step that refers to the instruction immediately before it.
    pub(super) fn follow_previous(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        if let Some(clause) = self.another_token_for_each(previous, effect) {
            return Some(vec![clause]);
        }
        if let (
            Some(Effect::LookAt { cards: looked, .. }),
            Effect::MayCast {
                player,
                card,
                terms,
                free_below,
                ..
            },
        ) = (previous, effect)
            && looked == card
            && matches!(
                looked,
                Objects::InZoneOf {
                    zone: Zone::Hand,
                    ..
                }
            )
        {
            let mut clauses = self.cast_offer(*player, *card, **terms, *free_below);
            if let Some(first) = clauses.first_mut() {
                let owner = self.possessive(match *looked {
                    Objects::InZoneOf { players, .. } => *players,
                    _ => Players::ThatPlayer,
                });
                let from_hand = format!("from {owner} hand");
                *first = first.replacen(&from_hand, "from among those cards", 1);
            }
            return Some(clauses);
        }
        if let (
            Some(before),
            Effect::Draw {
                player: Players::You,
                count:
                    Amount::Difference(
                        Amount::Tally(
                            Players::You,
                            crate::Tally::SpellsCastMatching(filter),
                            crate::Span::ThisTurn,
                        ),
                        Amount::Fixed(1),
                    ),
            },
        ) = (previous, effect)
            && Self::draws_for_each_other_spell_cast(before, effect)
        {
            let spell = self.noun(**filter, Kind::Spell).singular(Kind::Spell);
            let spell = if spell == "instant or sorcery spell" {
                "instant and sorcery spell".to_owned()
            } else {
                spell.replace(" and/or ", " and ")
            };
            return Some(vec![format!(
                "draw a card for each other {spell} you've cast this turn"
            )]);
        }
        None
    }

    /// "Draw a card, then draw a card for each other instant and sorcery spell you've cast this
    /// turn."
    pub(in crate::render) fn draws_for_each_other_spell_cast(
        before: &Effect,
        after: &Effect,
    ) -> bool {
        matches!(
            (before, after),
            (
                Effect::Draw {
                    player: Players::You,
                    count: Amount::Fixed(1),
                },
                Effect::Draw {
                    player: Players::You,
                    count: Amount::Difference(
                        Amount::Tally(
                            Players::You,
                            crate::Tally::SpellsCastMatching(_),
                            crate::Span::ThisTurn
                        ),
                        Amount::Fixed(1),
                    ),
                }
            )
        )
    }

    /// "Target creature becomes the color or colors of your choice": the choice of the colors
    /// and the instruction that gives them are one sentence.
    fn chosen_colors(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        if !matches!(effect, Effect::Choice(ChoiceEffect::ChooseColors)) {
            return None;
        }
        let clause = self.effect_clauses(next).join(". ");
        Some(clause.replace(
            "the color of your choice",
            "the color or colors of your choice",
        ))
    }
}

impl Ctx {
    /// "You and that player each gain that much life": the same gain for you and another player.
    fn both_gain_life(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::GainLife {
                player: Players::You,
                amount,
            },
            &Effect::GainLife {
                player: other @ Players::ThatPlayer,
                amount: theirs,
            },
        ) = (effect, next)
        else {
            return None;
        };
        if amount != theirs {
            return None;
        }
        let other = self.player(other);
        let life = self.quantity(amount, "life");
        Some(format!("you and {other} each gain {life}"))
    }

    /// "Target creature you control explores, then it explores again": the same object
    /// exploring twice in a row. One that the instruction before returned to the battlefield
    /// is "that creature".
    fn explored_twice(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (&Effect::Explore(first), &Effect::Explore(second)) = (effect, next) else {
            return None;
        };
        if first != second || self.is_plural(first) {
            return None;
        }
        let returned = matches!(
            previous,
            Some(Effect::ReturnToBattlefield(Objects::Target(_)))
        );
        let who = if returned && first == Objects::Those {
            "that creature".to_owned()
        } else {
            self.objects(first)
        };
        Some(format!("{who} explores, then it explores again"))
    }

    /// "Manifest dread twice": the same player manifesting dread twice in a row, which stays
    /// two instructions.
    fn manifested_dread_twice(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let (&Effect::ManifestDread(first), &Effect::ManifestDread(second)) = (effect, next) else {
            return None;
        };
        (first == second).then(|| {
            self.clause(first, ("manifest dread", "manifests dread"), |_| {
                "twice".to_owned()
            })
        })
    }

    /// "Then return up to two creature cards from your graveyard to your hand", and "return up to X
    /// permanent cards from your graveyard to your hand": a choice whose cards are only returned is
    /// said with the verb of the move.
    fn chosen_cards_returned(
        &mut self,
        previous: Option<&Effect>,
        choose: &Effect,
        bounce: &Effect,
    ) -> Option<String> {
        let &Effect::ChooseCards {
            player: Players::You,
            among:
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: &Players::You,
                    filter,
                },
            count,
            limit: PickLimit::UpTo,
            ..
        } = choose
        else {
            return None;
        };
        let counted = match count {
            Amount::Fixed(n) => n != u8::MAX,
            _ => self.says_x(count),
        };
        if !counted || !matches!(bounce, Effect::ReturnToHand(Objects::Those)) {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = count != Amount::Fixed(1);
        let clause = self.clause(Players::You, ("return", "returns"), |ctx| {
            let kind = Kind::Card(None);
            let noun = ctx.noun(filter, kind);
            // Several cards of either of two types are "instant and/or sorcery cards".
            let cards = match count {
                Amount::Fixed(1) => format!("one {}", noun.singular(kind)),
                Amount::Fixed(n) => format!("{} {}", number(n), noun.some_of_each(kind)),
                _ => ctx.count_of(count, &noun.singular(kind), &noun.plural(kind)),
            };
            format!("up to {cards} from your graveyard to your hand")
        });
        // A counted number is said in a sentence of its own.
        Some(if previous.is_some() && matches!(count, Amount::Fixed(_)) {
            format!("then {clause}")
        } else {
            clause
        })
    }
}

/// "Then for each card you put on top of your library, you draw a card and you lose 3 life": a
/// draw and a loss of life counted by what a surveil left on top ([`Amount::KeptOnTop`]).
fn for_each_kept_on_top(previous: Option<&Effect>, draw: &Effect, lose: &Effect) -> Option<String> {
    if let (
        Some(Effect::Surveil { .. }),
        &Effect::Draw {
            player: Players::You,
            count: Amount::KeptOnTop,
        },
        &Effect::LoseLife {
            player: Players::You,
            amount: Amount::Times(life, &Amount::KeptOnTop),
        },
    ) = (previous, draw, lose)
    {
        Some(format!(
            "then for each card you put on top of your library, you draw a card and you lose \
             {life} life"
        ))
    } else {
        None
    }
}

/// Whether `effects` begins with a draw counted by what a surveil left on top, which is written
/// with the loss of life after it ([`for_each_kept_on_top`]).
pub(in crate::render) fn draws_kept_on_top(effects: &[Effect]) -> bool {
    matches!(
        effects,
        [
            Effect::Draw {
                count: Amount::KeptOnTop,
                ..
            },
            ..
        ]
    )
}

impl Ctx {
    /// "Create a 1/1 white Human creature token and a Food token": two tokens that you make
    /// one after the other.
    pub(super) fn two_tokens(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [effect, next] = effects else {
            return None;
        };
        let one_of_yours = |effect: &Effect| {
            matches!(
                effect,
                Effect::CreateTokens {
                    player: Players::You,
                    count: Amount::Fixed(1),
                    arrival: Arrival::NONE,
                    ..
                }
            )
        };
        if !one_of_yours(effect) || !one_of_yours(next) {
            return None;
        }
        let [first] = <[String; 1]>::try_from(self.effect(effect)).ok()?;
        let [second] = <[String; 1]>::try_from(self.effect(next)).ok()?;
        let second = second.strip_prefix("create ")?;
        Some(vec![format!("{first} and {second}")])
    }

    /// "Return up to two target creature cards from your graveyard to your hand. If this spell
    /// was bargained, you may put one of those cards with mana value 4 or less onto the
    /// battlefield instead of putting it into your hand": one of the targets may be put onto
    /// the battlefield first, and the rest of them that are still in the graveyard return.
    fn return_one_onto_battlefield(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let Effect::If {
            condition: condition @ Condition::Paid(_),
            then:
                &Effect::Sequence(
                    &[
                        Effect::Choose {
                            player: Players::You,
                            among: Objects::Matching(&targets, filter),
                            optional: true,
                            ..
                        },
                        Effect::PutOntoBattlefield(_),
                    ],
                ),
            otherwise: None,
        } = *effect
        else {
            return None;
        };
        let Effect::ReturnToHand(Objects::Matching(&rest, Filter::InZone(Zone::Graveyard))) = *next
        else {
            return None;
        };
        if rest != targets {
            return None;
        }
        let [returned] =
            <[String; 1]>::try_from(self.effect(&Effect::ReturnToHand(targets))).ok()?;
        let condition = self.condition(condition);
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        Some(format!(
            "{returned}. if {condition}, you may put one of those {cards} onto the battlefield \
             instead of putting it into your hand"
        ))
    }

    /// "Put a +1/+1 counter on each other creature you control. Those creatures gain trample
    /// until end of turn."
    pub(super) fn counters_then_modify_same(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let (
            Some(&Effect::AddCounters {
                objects: before @ (Objects::Other(_) | Objects::All { .. }),
                ..
            }),
            &Effect::Modify {
                objects,
                modifications,
                duration,
            },
        ) = (previous, effect)
        else {
            return None;
        };
        // "Put a +1/+1 counter on each creature you control and those creatures gain deathtouch":
        // another card names the creatures again, so only its wording says "those".
        let says_those = (self.wording).is_some_and(|w| {
            w.references()
                .iter()
                .any(|&(_, r)| r == crate::Reference::That(crate::ReferenceNoun::Creature))
        });
        if before != objects || !(says_those || matches!(before, Objects::Other(_))) {
            return None;
        }
        if says_those {
            self.plural = true;
        }
        let mut clauses = self.effect(&Effect::Modify {
            objects: Objects::Those,
            modifications,
            duration,
        });
        if let Some(first) = clauses.first_mut()
            && says_those
        {
            // In place, since a mark for what "they" names may enclose it.
            *first = first.replacen("they", "those creatures", 1);
        }
        Some(clauses)
    }
    /// "Put one of those cards into your hand", or "on the bottom of your library": a choice of
    /// one of the cards at the top of your library, which you have looked at, and its move.
    fn one_of_the_top_put(choose: &Effect, then: &Effect) -> Option<String> {
        let &Effect::Choose {
            player: Players::You,
            among: Objects::Matching(&Objects::Those, Filter::InZone(Zone::Library)),
            optional: false,
            ..
        } = choose
        else {
            return None;
        };
        let to = match *then {
            Effect::ReturnToHand(Objects::Those) => "into your hand",
            Effect::PutIntoLibrary {
                objects: Objects::Those,
                position: crate::effect::LibraryPosition::Bottom,
            } => "on the bottom of your library",
            _ => return None,
        };
        Some(format!("put one of those cards {to}"))
    }

    /// "You may attach a Curse attached to you to one of your opponents": a choice of one
    /// permanent and its move to an opponent chosen as it moves (Lynde, Cheerful Tormentor).
    fn chosen_attached_to_an_opponent(&mut self, choose: &Effect, then: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among: Objects::All { filter, .. },
                optional: true,
                hidden: false,
                prompt,
            },
            &Effect::ReattachEachToChosenOpponent(Objects::Those),
        ) = (choose, then)
        else {
            return None;
        };
        if prompt.most != 1 {
            return None;
        }
        let aura = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        let aura = with_article(&aura);
        Some(format!("you may attach {aura} to one of your opponents"))
    }
}
