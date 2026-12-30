//! One template per [`KeywordEffect`]: the keyword action's words, with Oracle's reminder
//! text where cards print it.

use super::Ctx;
use super::filters::Kind;
use super::top_cards::looked_again;
use super::words::with_article;
use crate::effect::{KeywordEffect, Objects, Players};
use crate::{Filter, Zone};

mod cards;
mod face_down;
mod keyword_tokens;
mod next_time;
mod with_reminders;

impl Ctx {
    /// "The next time you cast an instant or sorcery spell from your hand this turn, put that card
    /// into your hand instead of into your graveyard as it resolves".
    fn next_resolve_to_hand(&mut self, player: Players, spells: Filter, from: Zone) -> String {
        let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
        let spell = with_article(&spell);
        let (who, whose) = (self.player(player), self.possessive(player));
        let casts = if player == Players::You {
            "cast"
        } else {
            "casts"
        };
        let from = if from == Zone::Exile {
            "exile".to_owned()
        } else {
            format!("{whose} {}", super::filters::zone_name(from))
        };
        format!(
            "the next time {who} {casts} {spell} from {from} this turn, put that card into \
             {whose} hand instead of into {whose} graveyard as it resolves"
        )
    }

    /// "[Objects] becomes [state]", as renown and saddle word it.
    fn becomes_state(&mut self, objects: Objects, state: &str) -> String {
        let what = self.objects(objects);
        let verb = if self.is_plural(objects) {
            "become"
        } else {
            "becomes"
        };
        format!("{what} {verb} {state}")
    }

    /// The clauses a keyword-defined instruction says.
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each keyword instruction"
    )]
    pub(super) fn keyword_effect(&mut self, effect: &KeywordEffect) -> Vec<String> {
        match *effect {
            KeywordEffect::PairedWith(objects) => {
                let of = self.objects(objects);
                vec![format!("if {of} is paired with a creature")]
            }
            KeywordEffect::Bolster { player, count } => vec![self.bolster(player, count)],
            KeywordEffect::Blight { player, count } => vec![self.blight(player, count)],
            KeywordEffect::Behold { filter } => {
                vec![self.clause(Players::You, ("behold", "beholds"), |c| c.beheld(*filter))]
            }
            KeywordEffect::ShuffleIntoTop { card, count } => self.shuffle_into_top(card, count),
            KeywordEffect::ExileFaceDown(objects)
            | KeywordEffect::ExileFaceDownLinked(objects)
            | KeywordEffect::ExileFaceDownSeenBy { cards: objects, .. } => {
                vec![self.exile_face_down(effect, objects)]
            }
            KeywordEffect::ExileFaceDownLinkedSeenBy { cards, viewer } => {
                let exile = self.exile_face_down(effect, cards);
                let that = if self.plural {
                    ("those cards", "they remain")
                } else {
                    ("that card", "it remains")
                };
                vec![exile, self.may_look_at_exiled(viewer, that)]
            }
            KeywordEffect::CloakShuffled(_)
            | KeywordEffect::ManifestShuffled(_)
            | KeywordEffect::ReturnFaceDown(_)
            | KeywordEffect::ReturnFaceDownUnder(..)
            | KeywordEffect::ReturnFaceDownLand { .. } => {
                vec![self.put_face_down(effect)]
            }
            KeywordEffect::ReturnFaceDownTappedAs(objects, under, way) => {
                vec![self.returned_down_tapped(objects, under, way)]
            }
            KeywordEffect::PutFaceDownWithNotedName { objects, way } => {
                self.put_down_noting_name(objects, way)
            }
            KeywordEffect::MayCastCopyWithNotedName => vec![
                "you may create a copy of the card with the noted name".to_owned(),
                "you may cast the copy without paying its mana cost".to_owned(),
            ],
            KeywordEffect::CloakShuffledTapped(objects) => {
                let what = self.objects(objects);
                vec![
                    format!(
                        "exile {what} in a face-down pile, shuffle that pile, then cloak those cards"
                    ),
                    "they enter tapped".to_owned(),
                ]
            }
            KeywordEffect::TurnFaceDownAs(objects, way) => {
                vec![self.turned_down_as(objects, way)]
            }
            KeywordEffect::Detain(objects) => vec![format!("detain {}", self.objects(objects))],
            KeywordEffect::IgnoreThis => {
                vec!["that player ignores this effect until end of turn".to_owned()]
            }
            KeywordEffect::MayPayToEnd(rule) => vec![super::rules::steps::paid_to_end(rule)],
            KeywordEffect::Fabricate { count, .. } => {
                vec![super::abilities::fabricate_choice(count)]
            }
            KeywordEffect::Exploit => vec!["you may sacrifice a creature".to_owned()],
            KeywordEffect::LookAgainForLife { n, life } => vec![looked_again(n, life)],
            KeywordEffect::Echo => vec!["sacrifice it unless you pay its echo cost".to_owned()],
            KeywordEffect::CumulativeUpkeepAction(_) => {
                vec!["sacrifice it unless you pay its cumulative upkeep cost".to_owned()]
            }
            KeywordEffect::Recover => vec![
                "you may pay its recover cost".to_owned(),
                "if you do, return this card from your graveyard to your hand".to_owned(),
                "otherwise, exile this card".to_owned(),
            ],
            KeywordEffect::CollectEvidenceX(player) => vec![self.collect_evidence_x(player)],
            KeywordEffect::DiscardSharingNames { player, filter } => {
                vec![self.discard_sharing_names(player, filter)]
            }
            KeywordEffect::ManaOfMilledSymbols(player) => vec![self.milled_symbols(player)],
            KeywordEffect::ExileAndCollectEvidence { card, n } => {
                vec![self.exile_and_collect_evidence(card, n)]
            }
            // Soulbond's "you may pair this creature with another unpaired creature you control"
            // and "you may pair that creature with this creature".
            KeywordEffect::Pair { with } => {
                let this = self.objects(Objects::This);
                let with = if matches!(with, Objects::TriggeredOn) {
                    "that creature".to_owned()
                } else {
                    self.one_of(with)
                };
                vec![format!("you may pair {this} with {with}")]
            }
            KeywordEffect::Champion { filter } => vec![self.champion_choice(*filter)],
            KeywordEffect::BecomeRenowned(objects) => vec![self.becomes_state(objects, "renowned")],
            KeywordEffect::Convert(objects) => {
                vec![self.acts(("convert", "converts"), objects, "")]
            }
            KeywordEffect::PhaseIn(objects) => vec![self.phase_in(objects)],
            KeywordEffect::CombatOnly(objects) => {
                let creatures = if self.is_plural(objects) {
                    "creatures"
                } else {
                    "creature"
                };
                vec![format!(
                    "only the chosen {creatures} can attack during that combat phase"
                )]
            }
            KeywordEffect::RollPlanarDie => vec!["roll the planar die".to_owned()],
            KeywordEffect::ReturnConverted(cards) => self.returned(cards, " converted", None),
            KeywordEffect::BecomeSaddled(objects) => {
                vec![self.becomes_state(objects, "saddled until end of turn")]
            }
            // "Suspect up to one target creature. (A suspected creature has menace and can't
            // block.)"
            KeywordEffect::Suspect(objects) => vec![format!(
                "suspect {}. (A suspected creature has menace and can't block.)",
                self.objects(objects)
            )],
            // "All suspected creatures are no longer suspected", "it's no longer suspected".
            KeywordEffect::Unsuspect(objects) => {
                let what = self.objects(objects);
                let verb = if self.is_plural(objects) { "are" } else { "is" };
                vec![format!("{what} {verb} no longer suspected")]
            }
            // "Each creature you control is no longer goaded".
            KeywordEffect::GoadNamedHere => {
                self.this_named.set(true);
                let source = self.this_word();
                vec![format!(
                    "goad all creatures with a name chosen for {source}"
                )]
            }
            KeywordEffect::Ungoad(objects) => {
                let what = self.objects(objects);
                let verb = if self.is_plural(objects) { "are" } else { "is" };
                vec![format!("{what} {verb} no longer goaded")]
            }
            KeywordEffect::RepeatDamageWatch(objects, index) => {
                self.delay(crate::AbilityIx::new(index), Some(objects), None)
            }
            KeywordEffect::DelayForCountersPut(index) => self.per_counter_put(index),
            KeywordEffect::RemoveFromCombat(objects) => {
                vec![format!("remove {} from combat", self.objects(objects))]
            }
            KeywordEffect::RemoveFromCombatUnblocking(objects) => {
                vec![format!(
                    "remove {} from combat, and creatures it was blocking that had become \
                     blocked by only that creature this combat become unblocked",
                    self.objects(objects)
                )]
            }
            KeywordEffect::SwapWhatTheyBlock(objects) => {
                let who = self.objects(objects);
                vec![
                    format!("choose {who}"),
                    "if each of those creatures could block all creatures that the other is \
                     blocking, remove both of them from combat"
                        .to_owned(),
                    "each one then blocks all creatures the other was blocking".to_owned(),
                ]
            }
            KeywordEffect::EndCombatPhase => vec!["end the combat phase".to_owned()],
            KeywordEffect::ReselectAttackTarget {
                attackers,
                optional,
            } => vec![self.reselects(attackers, optional)],
            KeywordEffect::ReselectAttackedPlayer(attackers) => vec![format!(
                "you may reselect which player {} is attacking",
                self.objects(attackers)
            )],
            KeywordEffect::MoveAttackers { attackers, player } => {
                // The player is named first, as the card's targets are.
                let who = self.player(player);
                let what = self.objects(attackers);
                if matches!(player, Players::Target(_)) {
                    vec![
                        format!("choose {who} and {what}"),
                        "those creatures are now attacking that player".to_owned(),
                    ]
                } else {
                    vec![format!("{what} are now attacking {who}")]
                }
            }
            KeywordEffect::AttackAfterControl { player, .. } => vec![format!(
                "if you gain control of a creature this way, tap it, and it's attacking {}",
                self.player(player)
            )],
            KeywordEffect::MoveBlocker { blocker } => {
                vec![format!(
                    "remove {} from combat. Creatures it was blocking that hadn't become blocked \
                     by another creature this combat become unblocked, then it blocks an \
                     attacking creature of your choice",
                    self.objects(blocker)
                )]
            }
            KeywordEffect::MayMoveBlocker { blocker } => vec![format!(
                "remove {} from combat. Creatures it was blocking that had become blocked by only \
                 that creature this combat become unblocked. You may have it block an attacking \
                 creature of your choice",
                self.objects(blocker)
            )],
            KeywordEffect::BecomeAttacking { objects, with } => {
                let who = self.player(with);
                vec![format!(
                    "choose a player or planeswalker {who} is attacking. {} is attacking that \
                     player or planeswalker",
                    self.objects(objects)
                )]
            }
            KeywordEffect::ExchangeBlockers(attackers) => vec![
                format!("choose {}", self.objects(attackers)),
                "if each of those creatures could be blocked by all creatures that the other is \
                 blocked by, each creature that's blocking exactly one of those attacking \
                 creatures stops blocking it and is blocking the other attacking creature"
                    .to_owned(),
            ],
            KeywordEffect::Ante(ante) => vec![self.ante_effect(ante)],
            KeywordEffect::Players(effect) => self.players_effect(effect),
            KeywordEffect::ReflectPrevented => self.reflects_prevented(),
            KeywordEffect::NoteManaSpent => vec![super::dealt::NOTES_MANA.to_owned()],
            KeywordEffect::NoteManaAmountSpent => vec![super::dealt::NOTES_AMOUNT.to_owned()],
            KeywordEffect::CopyEachAndOfferCast(cards) => {
                let what = if cards == Objects::Those {
                    "card exiled this way".to_owned()
                } else {
                    self.objects(cards)
                };
                vec![format!(
                    "for each {what}, copy it, and you may cast the copy without paying its mana cost"
                )]
            }
            KeywordEffect::Myriad => vec![
                "for each opponent other than defending player, you may create a token that's a \
                 copy of this creature that's tapped and attacking that player or a planeswalker \
                 they control"
                    .to_owned(),
                "exile the tokens at end of combat".to_owned(),
            ],
            KeywordEffect::FightPairedTokens { token, against } => {
                self.fight_paired_tokens(token, against)
            }
            KeywordEffect::Mobilize { count, .. } => vec![format!(
                "create {} tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at \
                 the beginning of the next end step",
                self.amount(count)
            )],
            KeywordEffect::Cipher => vec!["cipher".to_owned()],
            KeywordEffect::ExileAndGrantCombatCast { cards, host } => vec![format!(
                "exile {}. If a card is exiled this way, {} gains \"Whenever this creature deals \
                 combat damage to a player, copy the exiled card. You may cast the copy without \
                 paying its mana cost.\"",
                self.objects(cards),
                self.objects(host)
            )],
            KeywordEffect::Paradigm => vec!["paradigm".to_owned()],
            KeywordEffect::AuraSwap => vec![format!(
                "you may exchange {} with an Aura card in your hand",
                self.this_word()
            )],
            KeywordEffect::Haunt => {
                vec!["exile this card haunting target creature".to_owned()]
            }
            KeywordEffect::Harness => vec![format!(
                "harness {}. (Once harnessed, its ∞ ability is active.)",
                self.this_word()
            )],
            // "If it doesn't have suspend, it gains suspend. (At the beginning of its owner's
            // upkeep, they remove a time counter. ...)"
            KeywordEffect::GainSuspend(objects) => {
                let what = self.objects(objects);
                let (have, gain) = if self.is_plural(objects) {
                    ("don't", "gain")
                } else {
                    ("doesn't", "gains")
                };
                vec![format!(
                    "if {what} {have} have suspend, {what} {gain} suspend. (At the beginning of \
                     its owner's upkeep, they remove a time counter. When the last is removed, \
                     they may play it without paying its mana cost. If it's a creature, it has \
                     haste.)"
                )]
            }
            // "It gains "At the beginning of your upkeep, ..."" or "it gains bloodthirst 3"
            KeywordEffect::GainInExile(given) | KeywordEffect::GrantSpellAbility(given) => {
                let what = self.objects(given.cards);
                let gain = if self.is_plural(given.cards) {
                    "gain"
                } else {
                    "gains"
                };
                vec![format!("{what} {gain} {}", self.granted(given.grant))]
            }
            KeywordEffect::WishUnrevealed { filter, to } => vec![self.wish_unrevealed(filter, to)],
            KeywordEffect::ExcessToController { to, amount } => {
                self.excess_to_controller(to, amount, "")
            }
            KeywordEffect::ModifyAtRandom(by) => self.modify_at_random(&by),
            // "Choose 1, 2, or 3 at random"
            KeywordEffect::ChooseRandomNumber { min, max } => {
                let numbers: Vec<String> = (min..=max).map(|n| n.to_string()).collect();
                let numbers = match numbers.as_slice() {
                    [one, two] => format!("{one} or {two}"),
                    [most @ .., last] if !most.is_empty() => {
                        format!("{}, or {last}", most.join(", "))
                    }
                    one => one.concat(),
                };
                vec![format!("choose {numbers} at random")]
            }
            KeywordEffect::ChangeLoyalty(delta) => {
                if delta >= 0 {
                    vec![format!("[+{delta}]")]
                } else {
                    vec![format!("[\u{2212}{}]", delta.unsigned_abs())]
                }
            }
            // The Oracle text leaves the first to the rules of linked abilities, and the ability of the
            // counters its permanent enters with says the others: "sacrificed this way", "revealed this way".
            KeywordEffect::LinkExiled { .. }
            | KeywordEffect::RememberSacrificedOnSpell
            | KeywordEffect::NoteNumberOnSpell(_) => Vec::new(),
            KeywordEffect::DigBothAndFight {
                opponent,
                look,
                filter,
            } => {
                let who = self.player(opponent);
                let count = super::words::number(look);
                let card = self
                    .noun(filter, Kind::Card(None))
                    .singular(Kind::Card(None));
                vec![
                    format!(
                        "{who} reveals the top {count} cards of their library, may put a {card} from among them onto the battlefield, then puts the rest into their graveyard"
                    ),
                    format!("you do the same with the top {count} cards of your library"),
                    "if two creatures are put onto the battlefield this way, those creatures fight each other".to_owned(),
                ]
            }
            KeywordEffect::MoveAllCounters { from, to } => self.move_all_counters(from, to),
            KeywordEffect::MoveAllCountersOfKind { from, to, kind } => {
                self.move_all_counters_of_kind(from, to, kind)
            }
            KeywordEffect::MoveCounters {
                from,
                to,
                kind,
                count,
            } => self.move_counters(from, to, kind, count),
            KeywordEffect::CopyKeywordCounters { from, to, keywords } => {
                self.copy_keyword_counters(from, to, keywords)
            }
            KeywordEffect::NextSpellCantBeCountered(player) => {
                vec![format!("{} can't be countered", self.next_spell(player))]
            }
            KeywordEffect::CantBeCountered(spells) => {
                vec![format!("{} can't be countered", self.objects(spells))]
            }
            KeywordEffect::ExtraTurn(extra) => {
                let mut clauses = self.extra_turn(extra.player, extra.delayed);
                let changed = self.rule_change(extra.rule);
                clauses.insert(1, format!("during that turn, {changed}"));
                clauses
            }
            KeywordEffect::NextTime(next) => self.next_time(next),
            KeywordEffect::NextSpellHas(..)
            | KeywordEffect::NextSpellCostsLess(..)
            | KeywordEffect::NextSpellFree(..)
            | KeywordEffect::NextSpellHasStorm(..)
            | KeywordEffect::NextSpellMayFlash(_)
            | KeywordEffect::NextSpellReduction(_)
            | KeywordEffect::NextSpellLifeCost
            | KeywordEffect::NextSpellCascade(_)
            | KeywordEffect::NextCascadeFor(_) => self.next_spell_effect(effect),
            KeywordEffect::MayPlaneswalk(player) => {
                vec![format!("{} may planeswalk", self.player(player))]
            }
            KeywordEffect::ChaosEnsues => vec!["chaos ensues".to_owned()],
            KeywordEffect::ExileOnResolve(spells) => vec![format!(
                "exile {} instead of putting it into a graveyard as it resolves",
                self.objects(spells)
            )],
            KeywordEffect::NextResolveToHand {
                player,
                spells,
                from,
            } => vec![self.next_resolve_to_hand(player, spells, from)],
            KeywordEffect::Connive { objects, count } => vec![self.connive(objects, count)],
            KeywordEffect::Endure { objects, count, .. } => vec![self.endure(objects, count)],
            KeywordEffect::Recruit { player, .. } => vec![self.recruit(player)],
            KeywordEffect::RemoveAllBut { kind, keep } => vec![self.remove_all_but(kind, keep)],
            KeywordEffect::Learn(player) => vec![self.learn(player)],
            KeywordEffect::DestroyThenDamageByPower { objects, player } => {
                let mut clauses = self.destroy(objects, crate::effect::Regeneration::Allowed);
                let (this, to) = (self.this.clone(), self.player(player));
                clauses.push(format!(
                    "{this} deals damage to {to} equal to their total power"
                ));
                clauses
            }
            KeywordEffect::Clash { opponent } => vec![self.clash(opponent)],
            KeywordEffect::ChooseSector => vec!["choose a sector".to_owned()],
            KeywordEffect::EmpowerJace(count) => vec![self.empower_jace(count)],
            KeywordEffect::Populate { player } => vec![self.populate(player, None)],
            KeywordEffect::PopulateArriving { player, arrival } => {
                vec![self.populate(player, Some(arrival))]
            }
            KeywordEffect::Incubate { player, count, .. } => vec![self.incubate(player, count)],
            KeywordEffect::Investigate { player, count, .. } => {
                vec![self.investigate(player, count)]
            }
            KeywordEffect::InvestigateTimes { player, times, .. } => {
                vec![self.investigate_times(player, *times)]
            }
            KeywordEffect::CreateAttached { player, token, to } => {
                vec![self.create_attached(player, token, to)]
            }
        }
    }
}

/// Whether a body starts with this object conniving or enduring, which a trigger about this
/// object has already named, so Oracle text says "When this creature enters, it connives."
pub(super) fn names_itself(body: &crate::ability::Behavior) -> bool {
    use crate::ability::Behavior;
    use crate::effect::Effect;
    let named = |effect: &Effect| {
        matches!(
            effect,
            Effect::Keyword(
                KeywordEffect::Connive {
                    objects: Objects::This,
                    ..
                } | KeywordEffect::Endure {
                    objects: Objects::This,
                    ..
                }
            )
        )
    };
    match body {
        Behavior::Data(Effect::Sequence([first, ..])) => named(first),
        Behavior::Data(effect) => named(effect),
        Behavior::Custom(_) => false,
    }
}

/// `text`, the rules text of a spell, with its cipher on a line of its own: a keyword with no full
/// stop (see CR 702.99a).
pub(super) fn cipher_apart(text: String) -> String {
    match text.strip_suffix(" Cipher.") {
        Some(before) => format!("{before}\nCipher"),
        None => text,
    }
}
