//! One template per [`KeywordEffect`]: the keyword action's words, with Oracle's reminder
//! text where cards print it.

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use crate::ability::AbilityKind;
use crate::definition::FaceIx;
use crate::effect::{Amount, CastTerms, KeywordEffect, NextTime, Objects, Players};
use crate::trigger::{Act, TriggerEvent};
use crate::{CardDef, Duration, Filter, Subtype, TargetKind, Types, Zone};

mod cards;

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
            KeywordEffect::CloakShuffledTapped(objects) => {
                let what = self.objects(objects);
                vec![
                    format!(
                        "exile {what} in a face-down pile, shuffle that pile, then cloak those cards"
                    ),
                    "they enter tapped".to_owned(),
                ]
            }
            KeywordEffect::Detain(objects) => vec![format!("detain {}", self.objects(objects))],
            KeywordEffect::IgnoreThis => {
                vec!["that player ignores this effect until end of turn".to_owned()]
            }
            KeywordEffect::Fabricate { count, .. } => {
                vec![super::abilities::fabricate_choice(count)]
            }
            KeywordEffect::Exploit => vec!["you may sacrifice a creature".to_owned()],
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
            KeywordEffect::EndCombatPhase => vec!["end the combat phase".to_owned()],
            KeywordEffect::ReselectAttackTarget {
                attackers,
                optional,
            } => vec![self.reselects(attackers, optional)],
            KeywordEffect::MoveBlocker { blocker } => {
                vec![format!(
                    "remove {} from combat. Creatures it was blocking that hadn't become blocked \
                     by another creature this combat become unblocked, then it blocks an \
                     attacking creature of your choice",
                    self.objects(blocker)
                )]
            }
            KeywordEffect::Ante(ante) => vec![self.ante_effect(ante)],
            KeywordEffect::Players(effect) => self.players_effect(effect),
            KeywordEffect::ReflectPrevented => self.reflects_prevented(),
            KeywordEffect::NoteManaSpent => vec![super::dealt::NOTES_MANA.to_owned()],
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
            // counters its permanent enters with says the second: "sacrificed this way".
            KeywordEffect::LinkExiled { .. } | KeywordEffect::RememberSacrificedOnSpell => {
                Vec::new()
            }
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
            KeywordEffect::NextTime(NextTime::SkipUntapStep(player)) => {
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next untap step", c.possessive(player))
                })]
            }
            KeywordEffect::NextTime(NextTime::SkipDrawStep(player)) => {
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next draw step", c.possessive(player))
                })]
            }
            KeywordEffect::NextTime(NextTime::SkipPhase(player, phase)) => {
                let phase = match phase {
                    vellum_card::TurnPhase::Beginning => "beginning phase",
                    vellum_card::TurnPhase::Main => "main phase",
                    vellum_card::TurnPhase::Combat => "combat phase",
                    vellum_card::TurnPhase::Ending => "ending phase",
                };
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next {phase}", c.possessive(player))
                })]
            }
            KeywordEffect::NextTime(NextTime::SkipTurn(player)) => {
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next turn", c.possessive(player))
                })]
            }
            KeywordEffect::NextTime(NextTime::KeepTapped(player, types)) => {
                vec![self.keeps_tapped(player, types)]
            }
            KeywordEffect::NextTime(NextTime::KeepAllTapped(player, types)) => {
                vec![self.keeps_all_tapped(player, types)]
            }
            KeywordEffect::NextTime(NextTime::TapAndSkipUntapOf { objects, player }) => {
                let tap = self.tap(objects);
                let whose = self.player(player);
                let possessive = if player == Players::You {
                    "your".to_owned()
                } else if whose.starts_with("target ") {
                    "that player's".to_owned()
                } else {
                    format!("{whose}'s")
                };
                vec![
                    tap,
                    format!("those creatures don't untap during {possessive} next untap step"),
                ]
            }
            KeywordEffect::NextTime(NextTime::SkipUntapOf { objects, player }) => {
                let plural = self.is_plural(objects);
                let verb = if plural { "don't" } else { "doesn't" };
                let subject = if objects == Objects::This {
                    "it".to_owned()
                } else {
                    self.objects(objects)
                };
                let whose = self.player(player);
                let possessive = if player == Players::You {
                    "your".to_owned()
                } else if whose.starts_with("target ") {
                    "that player's".to_owned()
                } else {
                    format!("{whose}'s")
                };
                vec![format!(
                    "{subject} {verb} untap during {possessive} next untap step"
                )]
            }
            KeywordEffect::NextTime(NextTime::AdaptAsBare(objects)) => {
                let what = self.objects(objects);
                vec![format!(
                    "the next time {what} adapts this turn, it adapts as though it had no +1/+1 \
                     counters on it"
                )]
            }
            KeywordEffect::NextSpellHas(..)
            | KeywordEffect::NextSpellCostsLess(..)
            | KeywordEffect::NextSpellFree(..)
            | KeywordEffect::NextSpellHasStorm(..)
            | KeywordEffect::NextSpellMayFlash(_)
            | KeywordEffect::NextSpellReduction(_)
            | KeywordEffect::NextSpellLifeCost
            | KeywordEffect::NextSpellCascade(_) => self.next_spell_effect(effect),
            KeywordEffect::NextResolveToHand {
                player,
                spells,
                from,
            } => vec![self.next_resolve_to_hand(player, spells, from)],
            KeywordEffect::Connive { objects, count } => vec![self.connive(objects, count)],
            KeywordEffect::Endure { objects, count, .. } => vec![self.endure(objects, count)],
            KeywordEffect::Recruit { player, .. } => vec![self.recruit(player)],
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
            KeywordEffect::Populate { player } => vec![self.populate(player)],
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

    /// "Exile those creatures in a face-down pile, shuffle that pile, then cloak them", which a
    /// choice of the creatures joins (`any_number_and`), and "return it to the battlefield face
    /// down under its owner's control" or "under your control".
    fn put_face_down(&mut self, effect: &KeywordEffect) -> String {
        if let KeywordEffect::CloakShuffled(objects) = *effect {
            let what = self.objects(objects);
            return format!("exile {what} in a face-down pile, shuffle that pile, then cloak them");
        }
        if let KeywordEffect::ManifestShuffled(objects) = *effect {
            let what = self.objects(objects);
            return format!(
                "exile {what} in a face-down pile, shuffle that pile, then manifest those cards"
            );
        }
        let (objects, under, land) = match *effect {
            KeywordEffect::ReturnFaceDown(objects) => (objects, None, None),
            KeywordEffect::ReturnFaceDownUnder(objects, player) => (objects, Some(player), None),
            KeywordEffect::ReturnFaceDownLand { cards, subtype } => (cards, None, Some(subtype)),
            _ => unreachable!("an instruction that puts permanents onto the battlefield face down"),
        };
        let what = self.objects(objects);
        let plural = self.is_plural(objects);
        let whose = match under {
            Some(player) => self.possessive(player),
            None if plural => "their owners'".to_owned(),
            None => "its owner's".to_owned(),
        };
        let returned = format!("return {what} to the battlefield face down under {whose} control");
        match land {
            None => returned,
            Some(subtype) if plural => format!("{returned}. They're {} lands", subtype.name()),
            Some(subtype) => format!(
                "{returned}. It's {} land",
                super::words::with_article(subtype.name())
            ),
        }
    }

    /// "Exile the top card of your library face down", and of another player's library "target
    /// opponent exiles the top X cards of their library face down".
    fn exile_face_down(&mut self, effect: &KeywordEffect, objects: Objects) -> String {
        // "Look at target opponent's hand and exile those cards face down."
        if let KeywordEffect::ExileFaceDownSeenBy {
            cards:
                Objects::InZoneOf {
                    zone: crate::Zone::Hand,
                    players,
                    filter: crate::Filter::Any,
                },
            ..
        } = effect
        {
            self.plural = true;
            let hand = self.possessive(**players);
            return format!("look at {hand} hand and exile those cards face down");
        }
        let Objects::LibraryTop { players, .. } = objects else {
            return self.acts(("exile", "exiles"), objects, " face down");
        };
        let clause = self.clause(*players, ("exile", "exiles"), |c| {
            format!("{} face down", c.objects(objects))
        });
        self.plural = self.is_plural(objects);
        clause
    }

    /// "You may look at that card for as long as it remains exiled"
    /// ([`KeywordEffect::ExileFaceDownLinkedSeenBy`]), of the card or cards `that` names.
    pub(super) fn may_look_at_exiled(
        &mut self,
        viewer: Players,
        (that, remains): (&str, &str),
    ) -> String {
        let who = self.player(viewer);
        format!("{who} may look at {that} for as long as {remains} exiled")
    }

    /// "You may look at and play those cards for as long as they remain exiled. If you cast a spell
    /// this way, you may spend mana as though it were mana of any type to cast it.": the permission
    /// to play cards that the player may also look at ([`KeywordEffect::ExileFaceDownSeenBy`]).
    pub(super) fn look_at_and_play(
        &mut self,
        player: Players,
        count: Amount,
        duration: Duration,
        terms: CastTerms,
    ) -> Vec<String> {
        // "You may look at that card for as long as it remains exiled. You may play that card
        // without paying its mana cost for as long as Intet remains on the battlefield": the
        // permission to look outlasts the one to play, so each has its own sentence.
        if count == Amount::Fixed(1)
            && duration == Duration::WhileSource(crate::SourceBound::REMAINS)
            && player == Players::You
            && terms == CastTerms::PLAIN.free().played()
        {
            let this = self.this_word();
            return vec![
                "you may look at that card for as long as it remains exiled".to_owned(),
                format!(
                    "you may play that card without paying its mana cost for as long as {this} \
                     remains on the battlefield"
                ),
            ];
        }
        let mut clauses = self.permit_cast(player, Objects::Those, duration, terms);
        for clause in &mut clauses {
            *clause = clause
                .replacen(" play the exiled cards", " look at and play those cards", 1)
                .replacen(" cast the exiled cards", " look at and cast those cards", 1);
            if clause == "mana of any type can be spent to cast spells this way" {
                "if you cast a spell this way, you may spend mana as though it were mana of any \
                 type to cast it"
                    .clone_into(clause);
            }
        }
        clauses
    }

    /// "Populate. (Create a token that's a copy of a creature token you control.)", and the
    /// bare verb for another player.
    fn populate(&mut self, player: Players) -> String {
        let clause = self.clause(player, ("populate", "populates"), |_| String::new());
        let clause = clause.trim_end().to_owned();
        if player != Players::You {
            return clause;
        }
        format!("{clause}. (Create a token that's a copy of a creature token you control.)")
    }

    /// "Incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}:
    /// Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)": the count
    /// as a numeral, and in the reminder spelled out.
    fn incubate(&mut self, player: Players, count: Amount) -> String {
        let exiled = self
            .exiled_this_way
            .clone()
            .filter(|_| count == Amount::ThatMany);
        let clause = self.clause(player, ("incubate", "incubates"), |c| match &exiled {
            Some(counted) => format!("X, where X is {counted}"),
            None => c.amount(count),
        });
        let counters = match (player, count) {
            (Players::You, Amount::Fixed(1)) => "a +1/+1 counter".to_owned(),
            (Players::You, Amount::Fixed(n)) => {
                format!("{} +1/+1 counters", super::words::number(n))
            }
            (Players::You, _) => "X +1/+1 counters".to_owned(),
            _ => return clause,
        };
        format!(
            "{clause}. (Create an Incubator token with {counters} on it and \"{{2}}: Transform \
             this token.\" It transforms into a 0/0 Phyrexian artifact creature.)"
        )
    }

    /// "Investigate", "investigate twice", "each player investigates". The reminder text,
    /// "(Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")",
    /// ends the whole ability on the cards that print it, so the clause has none. One more in
    /// answer to an investigation is "an additional time".
    fn investigate(&mut self, player: Players, count: u8) -> String {
        let again = self.trigger.is_some_and(|trigger| {
            matches!(trigger.event, TriggerEvent::Acts(acts) if acts.has(Act::Investigate))
        });
        self.clause(player, ("investigate", "investigates"), |_| match count {
            1 if again => "an additional time".to_owned(),
            1 => String::new(),
            2 => "twice".to_owned(),
            n => format!("{} times", super::words::number(n)),
        })
    }

    /// "Investigate for each opponent who lost life this turn.", or "Investigate X times,
    /// where X is the total number of creatures those players control."
    fn investigate_times(&mut self, player: Players, times: Amount) -> String {
        if let Some(clause) = self.investigate_for_their_creatures(player, times) {
            return clause;
        }
        let after = match times {
            Amount::PlayersWho(players, condition) => {
                format!("for each {}", self.players_who(players, *condition).0)
            }
            Amount::NontokensExiledThisWay => {
                "for each nontoken permanent exiled this way".to_owned()
            }
            _ => format!("X times, where X is {}", self.amount(times)),
        };
        self.clause(player, ("investigate", "investigates"), |_| after)
    }

    /// "Choose any number of target players. Investigate X times, where X is the total number
    /// of creatures those players control." The targets are named by nothing but the count.
    fn investigate_for_their_creatures(
        &mut self,
        player: Players,
        times: Amount,
    ) -> Option<String> {
        let Amount::Count(&Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: &Players::Target(spec),
            filter: Filter::Types(Types::CREATURE),
        }) = times
        else {
            return None;
        };
        let target = self.targets.get(spec.index())?;
        if target.count != u8::MAX || !matches!(target.kind, TargetKind::Player) {
            return None;
        }
        if let Some(named) = self.mentioned.get_mut(spec.index()) {
            *named = true;
        }
        let clause = self.clause(player, ("investigate", "investigates"), |_| {
            "X times, where X is the total number of creatures those players control".to_owned()
        });
        Some(format!("choose any number of target players. {clause}"))
    }

    /// "Create a Monster Role token attached to it. (If you control another Role on it, put
    /// that one into the graveyard. Enchanted creature gets +1/+1 and has trample.)": a Role
    /// is named by its name and subtype, and its reminder is the Role rule (see CR 303.7a)
    /// and the token's own abilities other than enchant creature. On several objects it is "for
    /// each creature your opponents control, create a Cursed Role token attached to it".
    fn create_attached(&mut self, player: Players, token: &'static CardDef, to: Objects) -> String {
        let role = token
            .faces
            .first()
            .is_some_and(|face| face.subtypes.read(&self.words).contains(Subtype::Role));
        let named = if role {
            format!("{} Role token", token.name)
        } else {
            token.name.to_owned()
        };
        let article = super::words::with_article(&named);
        let (each, host) = if self.is_plural(to) {
            let (each, one) = self.for_each_named(to);
            (format!("for each {each}, "), one.to_owned())
        } else {
            (String::new(), self.objects(to))
        };
        let clause = self.clause(player, ("create", "creates"), |_| {
            format!("{article} attached to {host}")
        });
        let clause = format!("{each}{clause}");
        if !role {
            return clause;
        }
        let abilities: Vec<String> = token
            .faces
            .first()
            .into_iter()
            .flat_map(|face| face.abilities)
            .filter(|ability| ability.kind() != AbilityKind::Spell)
            .map(|ability| super::card::render_ability_of(token, FaceIx::FRONT, ability))
            .collect();
        format!(
            "{clause}. (If you control another Role on it, put that one into the graveyard. {})",
            abilities.join(" ")
        )
    }

    /// "Bolster 2. (Choose a creature with the least toughness among creatures you control and
    /// put two +1/+1 counters on it.)": the count as a numeral, and in the reminder spelled out.
    fn bolster(&mut self, player: Players, count: Amount) -> String {
        let clause = self.clause(player, ("bolster", "bolsters"), |c| c.amount(count));
        let counters = match (player, count) {
            (Players::You, Amount::Fixed(1)) => "a +1/+1 counter".to_owned(),
            (Players::You, Amount::Fixed(n)) => {
                format!("{} +1/+1 counters", super::words::number(n))
            }
            _ => return clause,
        };
        format!(
            "{clause}. (Choose a creature with the least toughness among creatures you control \
             and put {counters} on it.)"
        )
    }

    /// "Blight 2. (To blight 2, put two -1/-1 counters on a creature you control.)" (see
    /// CR 701.68a), and the bare verb for another player or a count that is not a number.
    fn blight(&mut self, player: Players, count: Amount) -> String {
        let clause = self.clause(player, ("blight", "blights"), |c| c.amount(count));
        let counters = match (player, count) {
            (Players::You, Amount::Fixed(1)) => "a -1/-1 counter".to_owned(),
            (Players::You, Amount::Fixed(n)) => {
                format!("{} -1/-1 counters", super::words::number(n))
            }
            _ => return clause,
        };
        let Amount::Fixed(n) = count else {
            return clause;
        };
        format!("{clause}. (To blight {n}, put {counters} on a creature you control.)")
    }

    /// "This creature connives. (Draw a card, then discard a card. If you discarded a nonland
    /// card, put a +1/+1 counter on this creature.)", "target attacking creature connives X":
    /// the count is said only when it is not one.
    fn connive(&mut self, objects: Objects, count: Amount) -> String {
        let verb = if self.is_plural(objects) {
            "connive"
        } else {
            "connives"
        };
        let who = self.objects(objects);
        let clause = if matches!(count, Amount::Fixed(1)) {
            format!("{who} {verb}")
        } else {
            format!("{who} {verb} {}", self.amount(count))
        };
        let reminder = match (objects, count) {
            (Objects::This, Amount::Fixed(1)) => {
                "Draw a card, then discard a card. If you discarded a nonland card, put a \
                 +1/+1 counter on this creature."
                    .to_owned()
            }
            (_, Amount::Fixed(n)) if n > 1 => {
                let n = super::words::number(n);
                let it = if objects == Objects::This {
                    "this creature"
                } else {
                    "that creature"
                };
                format!(
                    "Draw {n} cards, then discard {n} cards. Put a +1/+1 counter on {it} for \
                     each nonland card discarded this way."
                )
            }
            (_, Amount::X) => "Draw X cards, then discard X cards. Put a +1/+1 counter on \
                               that creature for each nonland card discarded this way."
                .to_owned(),
            _ => return clause,
        };
        format!("{clause}. ({reminder})")
    }

    /// "This creature endures 2. (Put two +1/+1 counters on it or create a 2/2 white Spirit
    /// creature token.)": the count as a numeral, and in the reminder spelled out. Another
    /// amount is "X, where X is [amount]".
    fn endure(&mut self, objects: Objects, count: Amount) -> String {
        let verb = if self.is_plural(objects) {
            "endure"
        } else {
            "endures"
        };
        // The trigger has just named the object it is about.
        let who = if objects == Objects::TriggeredOn {
            "it".to_owned()
        } else {
            self.objects(objects)
        };
        let Amount::Fixed(n) = count else {
            return if count == Amount::X {
                format!("{who} {verb} X")
            } else {
                format!("{who} {verb} X, where X is {}", self.amount(count))
            };
        };
        let counters = if n == 1 {
            "a +1/+1 counter".to_owned()
        } else {
            format!("{} +1/+1 counters", super::words::number(n))
        };
        let token = super::words::with_article(&format!("{n}/{n}"));
        format!(
            "{who} {verb} {n}. (Put {counters} on it or create {token} white Spirit creature token.)"
        )
    }

    /// "Learn. (You may reveal a Lesson card you own from outside the game and put it into
    /// your hand, or discard a card to draw a card.)", Sparring Regimen's printed reminder.
    fn learn(&mut self, player: Players) -> String {
        let clause = self.clause(player, ("learn", "learns"), |_| String::new());
        if player != Players::You {
            return clause;
        }
        format!(
            "{clause}. (You may reveal a Lesson card you own from outside the game and put it \
             into your hand, or discard a card to draw a card.)"
        )
    }

    /// "Clash with an opponent": an opponent, of whom the clasher chooses one. The reminder
    /// text, "(Each clashing player reveals the top card of their library, then puts that card
    /// on their choice of the top or bottom. A player wins if their card had a greater mana
    /// value.)", ends the whole ability on the cards that print it, so the clause has none.
    fn clash(&mut self, opponent: Players) -> String {
        let who = match opponent {
            Players::EachOpponent => "an opponent".to_owned(),
            _ => self.player(opponent),
        };
        self.clause(Players::You, ("clash", "clashes"), |_| {
            format!("with {who}")
        })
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
