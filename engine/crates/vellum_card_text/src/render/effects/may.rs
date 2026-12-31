//! What an instruction that a player may carry out says: "you may draw a card", "that player
//! may ...", "target opponent may have you create ...".

use super::super::Ctx;
use super::super::clauses::prefix;
use crate::Found;
use crate::continuous::{Duration, Governed, Modification, When};
use crate::cost::{Chosen, Cost, CostAction, CostPart, Measure, Removed};
use crate::effect::{Amount, Condition, Effect, Objects, PaidAmount, Players};
use crate::filter::Filter;
use crate::phrases::ATTACKING_PLAYER;
use crate::trigger::Subject;

impl Ctx {
    /// "Tap this creature unless you sacrifice another creature", "exile it unless", or "sacrifice
    /// it unless you return three basic lands you control". A definition says it as the
    /// choice and then what follows from declining it, which is what "unless" means ([CR
    /// 118.12a]), because a cost paid for "unless" can't say "another" or return permanents. `None` for any other
    /// instructions.
    ///
    /// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
    pub(in crate::render) fn penalty_unless_permanents_paid(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::MayPay {
                player: Players::You,
                cost,
            },
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then: lost,
                otherwise: None,
            },
        ] = *effects
        else {
            return None;
        };
        let said_with_unless = match (cost.parts(), lost) {
            (
                [CostPart::Chosen(CostAction::Sacrifice, chosen)],
                Effect::Tap(Objects::This) | Effect::Exile(Objects::This),
            ) => chosen.other,
            ([CostPart::Chosen(CostAction::ReturnToHand, _)], Effect::Sacrifice(Objects::This)) => {
                true
            }
            _ => false,
        };
        if !said_with_unless {
            return None;
        }
        let lost = self.effect(lost).join(" ");
        let paid = self.may_pay(Players::You, cost).join(" ");
        let paid = paid.strip_prefix("you may ")?;
        Some(vec![format!("{lost} unless you {paid}")])
    }

    /// "You may pay {1}", "you may pay an amount of {E} equal to that card's mana value", "you may collect evidence 3" (CR 701.59a), "you may tap two untapped
    /// creatures and/or Treasures you control", "you may sacrifice three other nonland permanents",
    /// "you may exile two cards from your graveyard", or "you may pay {4}{U}{U}{B}{B} and exile
    /// eight cards from your graveyard".
    pub(in crate::render) fn may_pay(&mut self, player: Players, cost: Cost) -> Vec<String> {
        // The choice of the objects said this price with it ([`PickLimit::Payable`]).
        if let [
            CostPart::GenericFor(Amount::Times(_, Amount::ThatMany))
            | CostPart::ManaForEach(_, Amount::ThatMany),
        ] = cost.parts()
        {
            return Vec::new();
        }
        self.may = true;
        let (verb, what) = match cost.parts() {
            [part] if let Some(n) = part.evidence() => {
                (("collect", "collects"), format!("evidence {n}"))
            }
            // "You may forage" (see CR 701.61a).
            [part] if part.is_forage() => (("forage", "forages"), String::new()),
            [CostPart::DiscardHand] if cost.mana.is_zero() => (
                ("discard", "discards"),
                format!("{} hand", self.possessive(player)),
            ),
            // "You may discard a card or pay {2}", its two ways in the card's order.
            [part] if cost.discard_or_mana().is_some() => {
                let ways = self.cost_part(*part).unwrap_or_default();
                match ways.strip_prefix("pay ") {
                    Some(rest) => (("pay", "pays"), rest.to_owned()),
                    None => (
                        ("discard", "discards"),
                        ways.trim_start_matches("discard ").to_owned(),
                    ),
                }
            }
            // "You may pay {G}, {W}, or {U}", its ways in the card's order.
            [_] if let Some(ways) = cost.mana_choice() => {
                let ways: Vec<String> = (ways.iter())
                    .map(|way| super::super::words::mana_text(way.mana))
                    .collect();
                (("pay", "pays"), super::super::words::list(&ways, "or"))
            }
            // "That player may pay {R}{R} or 2 life."
            [_] if let Some((life, mana)) = cost.life_or_mana() => {
                let mana = super::super::words::mana_text(mana);
                (("pay", "pays"), format!("{mana} or {life} life"))
            }
            // "You may pay {3} and sacrifice it", where the words before named the permanent.
            [CostPart::This(CostAction::Sacrifice)] if self.this_is_it && !cost.mana.is_zero() => {
                let mana = super::super::words::mana_text(cost.mana);
                (("pay", "pays"), format!("{mana} and sacrifice it"))
            }
            // "You may pay {3} and sacrifice it", when the trigger has just named its source.
            [CostPart::This(CostAction::Sacrifice)]
                if !cost.mana.is_zero()
                    && (self.trigger)
                        .is_some_and(|trigger| matches!(trigger.subject, Subject::This)) =>
            {
                let mana = super::super::words::mana_text(cost.mana);
                (("pay", "pays"), format!("{mana} and sacrifice it"))
            }
            // "You may sacrifice this enchantment and pay {2}{G}{G}."
            [CostPart::This(CostAction::Sacrifice)] => {
                let mut what = self.this.clone();
                if !cost.mana.is_zero() {
                    let mana = super::super::words::mana_text(cost.mana);
                    what = format!("{what} and pay {mana}");
                }
                (("sacrifice", "sacrifices"), what)
            }
            [CostPart::Chosen(CostAction::Tap, chosen)] => {
                (("tap", "taps"), self.untapped_things(*chosen))
            }
            [CostPart::Chosen(CostAction::Sacrifice, chosen)] if cost.mana.is_zero() => {
                let things = self.sacrificed_things(*chosen);
                // "Target opponent may sacrifice two permanents of their choice."
                let choice = if player == Players::You {
                    ""
                } else {
                    " of their choice"
                };
                (("sacrifice", "sacrifices"), format!("{things}{choice}"))
            }
            // "You may return a land you control to its owner's hand."
            [part @ CostPart::Chosen(CostAction::ReturnToHand, _)] => {
                let returned = self.cost_part(*part).unwrap_or_default();
                let things = returned.trim_start_matches("return ").to_owned();
                (("return", "returns"), things)
            }
            [
                CostPart::Chosen(
                    CostAction::Process,
                    Chosen {
                        measure: Measure::Count(n),
                        ..
                    },
                ),
            ] => (("put", "puts"), super::super::costs::processed(*n)),
            // "Exile any number of cards from your graveyard with four or more card types
            // among them", as the part of a casting cost says it.
            [
                part @ CostPart::Chosen(
                    CostAction::Exile,
                    Chosen {
                        measure: Measure::CardTypes(_),
                        ..
                    },
                ),
            ] => {
                let exiled = self.cost_part(*part).unwrap_or_default();
                self.plural = true;
                (
                    ("exile", "exiles"),
                    exiled.trim_start_matches("exile ").to_owned(),
                )
            }
            [CostPart::Chosen(CostAction::Exile, chosen)] => {
                let mut cards = self.exiled_cards(*chosen);
                // "That player may exile a card from their graveyard."
                if player != Players::You {
                    cards = cards.replace(" from your ", " from their ");
                }
                if cost.mana.is_zero() {
                    (("exile", "exiles"), cards)
                } else {
                    let mana = super::super::words::mana_text(cost.mana);
                    (("pay", "pays"), format!("{mana} and exile {cards}"))
                }
            }
            [CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::Exactly(n)))] => {
                let counters = super::super::costs::counter_payment(*kind, *n);
                (
                    ("remove", "removes"),
                    format!("{counters} from {}", self.this),
                )
            }
            [CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::For(_)))] => (
                ("remove", "removes"),
                format!("that many {} counters from {}", kind.name(), self.this),
            ),
            // "You may remove three quest counters from among permanents you control."
            [
                CostPart::Chosen(
                    CostAction::RemoveCounter(kind),
                    chosen @ Chosen {
                        measure: Measure::Count(_),
                        ..
                    },
                ),
            ] if cost.mana.is_zero() => (
                ("remove", "removes"),
                self.counters_among(*kind, *chosen).unwrap_or_default(),
            ),
            // "Any player may discard three cards": a discard with no mana beside it.
            [part @ CostPart::Chosen(CostAction::Discard, _)] if cost.mana.is_zero() => {
                let discarded = self.cost_part(*part).unwrap_or_default();
                let cards = discarded.trim_start_matches("discard ").to_owned();
                (("discard", "discards"), cards)
            }
            // "You may pay {1} and discard a card" or "... and sacrifice an artifact".
            [part @ CostPart::Chosen(CostAction::Discard | CostAction::Sacrifice, _)]
                if !cost.mana.is_zero() =>
            {
                let mana = super::super::words::mana_text(cost.mana);
                let other = self.cost_part(*part).unwrap_or_default();
                (("pay", "pays"), format!("{mana} and {other}"))
            }
            [CostPart::PayCountersFor(kind, amount)] => {
                (("pay", "pays"), self.counters_for(*kind, **amount))
            }
            // "You may pay that much life again", what an activation just took.
            [CostPart::LifeFor(Amount::Paid(PaidAmount::LifePaidToActivate(_)))] => {
                (("pay", "pays"), "that much life again".to_owned())
            }
            // "You may pay X life, where X is its power".
            [CostPart::LifeFor(amount)] => (("pay", "pays"), self.quantity(**amount, "life")),
            [CostPart::GenericFor(amount)] => (("pay", "pays"), self.generic_for(**amount)),
            // "You may sacrifice an artifact or discard a card".
            [CostPart::OneOf(_)] if player == Players::You => {
                self.may = false;
                let costs = self.cost_actions(cost).concat();
                return vec![format!("you may {costs}")];
            }
            _ => (("pay", "pays"), super::super::costs::paid(cost)),
        };
        let clause = self.clause(player, verb, |_| what);
        // "You may pay {1}{R} and discard a card. If you do, ... the discarded card's mana value".
        if let [CostPart::Chosen(CostAction::Discard, chosen)] = cost.parts()
            && let Measure::Count(n) = chosen.measure
        {
            self.discarded = Some(n > 1);
            self.those_named = None;
        }
        vec![clause]
    }

    /// "You may have the base power and toughness of each other creature you control become
    /// equal to this creature's power until end of turn": one amount sets both numbers of
    /// each ([CR 613.4b](https://yawgatog.com/resources/magic-rules/#R6134b)).
    fn may_have_base_pt_become(&mut self, effect: &Effect) -> Option<String> {
        // "Its base power become equal to the total power of all stickers on permanents you control
        // and its base toughness become equal to those stickers' total toughness".
        if let Effect::Modify {
            objects,
            modifications:
                [
                    Modification::SetBasePt(
                        power @ Amount::StickerTotal {
                            on,
                            toughness: false,
                        },
                        toughness @ Amount::StickerTotal {
                            on: same,
                            toughness: true,
                        },
                    ),
                ],
            duration: Duration::Indefinite,
        } = effect
            && on == same
        {
            let who = self.objects(*objects);
            let (power, toughness) = (self.amount(**power), self.amount(**toughness));
            return Some(format!(
                "you may have {who}'s base power become equal to {power} and its base toughness \
                 become equal to {toughness}"
            ));
        }
        let Effect::Modify {
            objects,
            modifications,
            duration: Duration::EndOfTurn,
        } = *effect
        else {
            return None;
        };
        // "You may have this creature's base power become equal to that creature's power".
        if let [Modification::SetBasePower(power)] = modifications
            && !matches!(**power, Amount::Fixed(_) | Amount::X)
        {
            let who = self.objects(objects);
            let amount = self.amount(**power);
            return Some(format!(
                "you may have {who}'s base power become equal to {amount} until end of turn"
            ));
        }
        let [Modification::SetBasePt(power, toughness)] = modifications else {
            return None;
        };
        // "Become equal to that creature's power and toughness": each number is the same one of
        // the other creature's.
        if let (Amount::Power(of), Amount::Toughness(same)) = (**power, **toughness)
            && of == same
        {
            let who = self.objects(objects);
            let whose = if objects == Objects::This {
                format!("{who}'s base power and toughness")
            } else {
                format!("the base power and toughness of {who}")
            };
            let amount = self.amount(**power);
            return Some(format!(
                "you may have {whose} become equal to {amount} and toughness until end of turn"
            ));
        }
        if **power != **toughness || matches!(**power, Amount::Fixed(_) | Amount::X) {
            return None;
        }
        let who = self.objects(objects);
        let amount = self.amount(**power);
        Some(format!(
            "you may have the base power and toughness of {who} become equal to {amount} \
             until end of turn"
        ))
    }

    /// "You may search your library for a Plains card and put it onto the battlefield tapped. Then
    /// if [condition], repeat this process once. If you search your library this way, shuffle.": an
    /// offer to search, under a condition the same offer again, and one shuffle after both. The
    /// second offer is inside the first, since searching once and searching only when offered again
    /// are the same.
    fn search_repeated_once(&mut self, effect: &Effect) -> Option<Vec<String>> {
        let &Effect::Sequence(
            &[
                search @ Effect::Search {
                    player: Players::You,
                    filter,
                    count,
                    found: Found::OntoBattlefieldTappedWithoutShuffle,
                },
                Effect::If {
                    condition,
                    then:
                        &Effect::May {
                            player: Players::You,
                            effect:
                                &Effect::Search {
                                    player: Players::You,
                                    filter: same_filter,
                                    count: same_count,
                                    found: Found::OntoBattlefieldTappedWithoutShuffle,
                                },
                        },
                    otherwise: None,
                },
                Effect::Shuffle {
                    player: Players::You,
                },
            ],
        ) = effect
        else {
            return None;
        };
        if filter != same_filter || count != same_count {
            return None;
        }
        self.may = true;
        let mut clauses = self.effect(&search);
        self.may = false;
        let condition = self.condition(condition);
        clauses.push(format!("then if {condition}, repeat this process once"));
        clauses.push("if you search your library this way, shuffle".to_owned());
        Some(clauses)
    }

    /// "You may have this creature gain "this creature can't attack" until end of combat."
    fn may_gain_cant_attack(&self, player: Players, effect: &Effect) -> Option<String> {
        let Effect::ChangeRule {
            rule,
            duration: Duration::EndOfCombat,
        } = *effect
        else {
            return None;
        };
        let this = &self.this;
        matches!(
            (player, rule.what, rule.when),
            (Players::You, Governed::Attack(Objects::This), When::Never)
        )
        .then(|| format!("you may have {this} gain \"{this} can't attack\" until end of combat"))
    }

    /// "You may tap or untap target creature" (Pestermite), or "that attacking player may tap or untap
    /// target permanent of their choice" (Curse of Inertia): a tapped permanent is untapped and
    /// an untapped one tapped, since the other choice would do nothing, as declining does.
    fn may_tap_or_untap(&mut self, player: Players, effect: &Effect) -> Option<String> {
        let who = if player == Players::You {
            "you"
        } else if player == ATTACKING_PLAYER {
            "that attacking player"
        } else {
            return None;
        };
        let Effect::If {
            condition: Condition::Is(objects, Filter::Tapped),
            then: &Effect::Untap(untapped),
            otherwise: Some(&Effect::Tap(tapped)),
        } = *effect
        else {
            return None;
        };
        (untapped == objects && tapped == objects)
            .then(|| format!("{who} may tap or untap {}", self.objects(objects)))
    }

    /// "That player may put a doom counter on this artifact or remove one from it": their one
    /// choice between two instructions is what they may do.
    fn may_do_either(&mut self, player: Players, effect: &Effect) -> Option<String> {
        let Effect::Choice(crate::ChoiceEffect::OneOfBy {
            player: chooser,
            effects,
            villainous: false,
        }) = *effect
        else {
            return None;
        };
        if chooser != player || player == Players::You {
            return None;
        }
        let who = self.player(player);
        let either = self.either_instruction(effects).join(", ");
        Some(format!("{who} may {either}"))
    }

    /// "You may draw a card", or "you may have target player draw a card" where the
    /// instruction's own clause did not take the "may".
    pub(in crate::render) fn may(&mut self, player: Players, effect: &Effect) -> Vec<String> {
        if let Some(clauses) = self.may_return_elsewhere_instead(player, effect) {
            return clauses;
        }
        if player == Players::You
            && let Some(clause) = self.may_have_base_pt_become(effect)
        {
            return vec![clause];
        }
        if let Some(clause) = (self.may_gain_cant_attack(player, effect))
            .or_else(|| self.may_tap_or_untap(player, effect))
            .or_else(|| self.may_do_either(player, effect))
        {
            return vec![clause];
        }
        if player == Players::You
            && let Some(clauses) = self.search_repeated_once(effect)
        {
            return clauses;
        }
        if player == Players::You
            && let Some(clauses) = self.may_search_then_place(effect)
        {
            return clauses;
        }
        // "Target opponent may choose that for each 1 damage that would be dealt to you ..., you remove
        // an echo counter from this enchantment instead."
        if let Effect::ReplaceDamage {
            matching,
            rewrite: rewrite @ crate::Rewrite::RemoveCountersInstead(_),
            duration,
        } = *effect
        {
            let who = self.player(player);
            let clause = self.lasting_damage(matching, rewrite, duration);
            return vec![format!("{who} may choose that {clause}")];
        }
        self.may = true;
        let mut clauses = self.effect(effect);
        if std::mem::take(&mut self.may) {
            let who = self.player(player);
            let have = if player == Players::You && done_by_you(effect) {
                ""
            } else {
                "have "
            };
            prefix(&mut clauses, &format!("{who} may {have}"));
            // "You may have it become a 0/0 Elemental creature".
            // A quoted ability or a copy exception keeps its own verbs.
            if !have.is_empty()
                && let Some(first) = clauses.first_mut()
            {
                *first = bare_verbs(first);
            }
        } else if player != Players::You
            && matches!(
                effect,
                Effect::CreateTokens {
                    player: Players::You,
                    ..
                }
            )
            && let Some(first) = clauses.first_mut()
            && let Some(rest) = first.strip_prefix("you may ")
        {
            // Another player chooses whether you do it: "target opponent may have you create
            // two Lander tokens".
            *first = format!("{} may have you {rest}", self.player(player));
        } else if player != Players::You
            && let Some(first) = clauses.first_mut()
            && first.starts_with("you may ")
        {
            // Another player chooses whether an instruction that names no player happens: "that
            // player may put a +1/+1 counter on this creature".
            first.replace_range(.."you".len(), &self.player(player));
        } else if player == Players::You
            && let Some(subject) = super::super::clauses::subject_of(effect)
            && subject != Players::You
        {
            // The clause took the "may" for its own player, who does not choose: "you may have
            // target player discard a card".
            if let Some(first) = clauses.first_mut()
                && let Some((who, rest)) = first.split_once(" may ")
            {
                *first = format!("you may have {who} {rest}");
            }
        }
        // "Each player may discard their hand and draw seven cards": "may" governs both verbs.
        if player != Players::You
            && matches!(effect, Effect::Sequence(_))
            && let Some(first) = clauses.first_mut()
            && let Some(may) = first.find(" may ")
        {
            let said = first[may..].replace(" and draws ", " and draw ");
            first.replace_range(may.., &said);
        }
        clauses
    }
}

/// "You may tap target creature": you tap it yourself, so nothing is had done.
fn done_by_you(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Tap(_)
                    | Effect::ExchangeControl(..)
                    | Effect::ExchangeRulesText(..)
                    // "You may goad target creature": you are the one who goads it.
                    | Effect::Goad(_)
                    // "You may shuffle it into its owner's library": you shuffle it yourself.
                    | Effect::ShuffleInto {
                        player: Players::OwnerOf(Objects::TriggeredOnIn(crate::Zone::Graveyard)),
                        cards: Objects::TriggeredOnIn(crate::Zone::Graveyard),
                    }
                    | Effect::Dig {
                        player: Players::You,
                        ..
                    }
                    | Effect::OnStack(crate::StackEffect::CopyTargeting { .. })
                    | Effect::Choice(crate::ChoiceEffect::Counters(
                        crate::CounterChoice::MoveAnyNumber { .. }
                    ))
    )
}

/// The verbs of "may have it ..." in their bare form: "you may have target creature get +2/+0
/// and gain deathtouch". Quoted text and copy exceptions keep their own verbs.
fn bare_verbs(clause: &str) -> String {
    let end = [clause.find('"'), clause.find(", except ")]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(clause.len());
    let (said, unchanged) = clause.split_at(end);
    let mut said = said.to_owned();
    for (verb, bare) in [
        (" is named ", " be named "),
        (" is legendary", " be legendary"),
        (" becomes ", " become "),
        (" gets ", " get "),
        (" gains ", " gain "),
        (" has ", " have "),
        (" loses ", " lose "),
        (" deals ", " deal "),
    ] {
        said = said.replacen(verb, bare, 1);
    }
    said + unchanged
}
