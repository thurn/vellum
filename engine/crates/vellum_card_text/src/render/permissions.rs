//! Templates for instructions that let a player cast or play a card, or change a rule of the
//! game for a while: "you may cast it this turn", "it gains flashback until end of turn",
//! "until end of turn, you may play lands from your graveyard".

use super::Ctx;
use super::filters::Kind;
use super::words::{duration_suffix, is_it, number};
use crate::CounterKind;
use crate::characteristics::Keywords;
use crate::continuous::{
    Duration, Governed, ManaChange, Modification, PlayerRules, RuleChange, When,
};
use crate::effect::{Amount, CastFace, CastTerms, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

/// What a choice from exile takes when restricted by owner and counter.
#[must_use]
pub fn opponents_exiled_counter_card(kind: CounterKind) -> String {
    let name = super::words::with_article(kind.name());
    format!("an exiled card an opponent owns with {name} counter on it")
}

/// What a permission to cast from the top of a library, or cards a permanent exiled, says of its
/// cost ([`Governed::CastFromLibraryTop`]'s and [`Governed::CastExiledWithThis`]'s `pay_life`).
pub(super) const PAY_LIFE_FOR_MANA: &str = "if you cast a spell this way, pay life equal to its mana value \
     rather than pay its mana cost";

impl Ctx {
    /// Wording for choosing an opponent-owned card with a counter and then playing it.
    pub(super) fn choose_exiled_to_play(effects: &[Effect]) -> Option<Vec<String>> {
        if let [
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: Zone::Exile,
                        filter:
                            Filter::All(
                                [
                                    Filter::Owned(Players::EachOpponent),
                                    Filter::WithCounter(Some(kind)),
                                ],
                            ),
                    },
                optional: false,
                hidden: false,
                ..
            },
            Effect::PermitCast {
                player: Players::You,
                cards: Objects::Those,
                duration: crate::Duration::EndOfTurn,
                terms,
            },
        ] = effects
            && *terms == crate::CastTerms::PLAIN.played().free()
        {
            return Some(vec![
                format!("choose {}", opponents_exiled_counter_card(*kind)),
                "you may play it this turn without paying its mana cost".to_owned(),
            ]);
        }
        None
    }

    /// A player and their permanents gain the same color-specific hexproof until end of turn.
    pub(super) fn grant_hexproof_together(
        &mut self,
        first: &Effect,
        second: &Effect,
    ) -> Option<String> {
        let Effect::ChangeRule {
            rule:
                RuleChange {
                    players: Players::You,
                    what: Governed::Player(rules),
                    when: When::AsUsual,
                },
            duration: Duration::EndOfTurn,
        } = *first
        else {
            return None;
        };
        let Effect::Modify {
            objects:
                objects @ Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(Players::You),
                },
            modifications: [Modification::AddKeywords(keywords)],
            duration: Duration::EndOfTurn,
        } = *second
        else {
            return None;
        };
        let colors = rules.hexproof_colors();
        if colors.is_empty()
            || *rules != crate::PlayerRules::hexproof_from(colors)
            || *keywords != Keywords::hexproof_from(colors)
        {
            return None;
        }
        let permanents = self.counted_objects(objects);
        let hexproof = super::words::hexproof_from(colors);
        Some(format!(
            "you and {permanents} gain {hexproof} until end of turn"
        ))
    }

    /// How long a resolved effect lasts, ahead of what it does: "until end of turn, " or "".
    pub(super) fn duration_prefix(&self, duration: Duration) -> String {
        match duration {
            Duration::EndOfTurn => "until end of turn, ".to_owned(),
            Duration::UntilTurnedFaceDown => "until it is turned face down, ".to_owned(),
            Duration::UntilYourNextTurn => "until your next turn, ".to_owned(),
            Duration::UntilYourNextEndStep => "until your next end step, ".to_owned(),
            Duration::UntilYourNextUpkeep => "until your next upkeep, ".to_owned(),
            Duration::EndOfNextTurn => "this turn and next turn, ".to_owned(),
            Duration::UntilTheirNextUntapStep(_) => {
                "until its controller's next untap step, ".to_owned()
            }
            Duration::UntilNextEndStep => "until the next end step, ".to_owned(),
            Duration::EndOfYourNextTurn => "until the end of your next turn, ".to_owned(),
            Duration::EndOfTheirNextTurn => "until the end of their next turn, ".to_owned(),
            Duration::UntilTheirNextEndStep => "until that player's next end step, ".to_owned(),
            Duration::UntilTheirNextTurn(_) => "until that player's next turn, ".to_owned(),
            Duration::ThroughNextCombat(whose) => {
                format!("{}, ", super::words::through_next_combat(*whose))
            }
            Duration::DuringTheirNextTurn => "during that player's next turn, ".to_owned(),
            Duration::WhileMonarch(_) => format!("{}, ", super::words::WHILE_MONARCH),
            Duration::WhileSameController => "for as long as they control it, ".to_owned(),
            Duration::WhileControlled => {
                "until you lose control of the spell or the permanent it becomes, ".to_owned()
            }
            Duration::WhileAttached => "until it becomes unattached, ".to_owned(),
            Duration::EndOfCombat => "until end of combat, ".to_owned(),
            Duration::ThatCombat => "during that combat, ".to_owned(),
            Duration::ControllersNextCombat => {
                "during its controller's next combat phase, ".to_owned()
            }
            Duration::UntilAnotherExiledWithThis => {
                format!("until you exile another card with {}, ", self.this)
            }
            Duration::UntilThisCardCastFromExile => {
                format!("until {} is cast from exile, ", self.this)
            }
            Duration::WhileAffectedHas(kind) => {
                format!("{}, ", super::words::while_it_has(kind, "it"))
            }
            Duration::WhileAffectedMatches(filter) => {
                format!("{}, ", super::while_it_has::while_it_is(filter, "it"))
            }
            Duration::WhileAffectedTapped => "for as long as it remains tapped, ".to_owned(),
            Duration::WhileAnyCarriedExiled => {
                "for as long as any of those cards remain exiled, ".to_owned()
            }
            Duration::WhilePlayerHas(kind) => {
                format!(
                    "for as long as they have {} counter, ",
                    super::words::with_article(kind.name())
                )
            }
            Duration::WhileSource(bound) => {
                format!("{}, ", super::words::source_bound(bound, &self.this))
            }
            Duration::WhileTapped(_) => "for as long as that creature remains tapped, ".to_owned(),
            Duration::WhileAttachedToIt(attachment) => {
                format!(
                    "{}, ",
                    super::while_attached::kept_by(*attachment, &self.this)
                )
            }
            Duration::UntilPlayerCasts(_) | Duration::WhileTopOfLibrary => {
                format!("{}, ", super::while_it_has::waiting_words(duration))
            }
            Duration::Indefinite => String::new(),
        }
    }

    /// "You may cast creature spells from the top of your library", and what a cast this way
    /// costs with `pay_life`.
    pub(super) fn cast_from_library_top(
        &mut self,
        players: Players,
        spells: Filter,
        pay_life: bool,
    ) -> String {
        let who = self.player(players);
        let spells = self.noun(spells, Kind::Spell).every(Kind::Spell, true);
        let whose = self.possessive(players);
        let cost = if pay_life {
            format!(". {PAY_LIFE_FOR_MANA}")
        } else {
            String::new()
        };
        format!("{who} may cast {spells} from the top of {whose} library{cost}")
    }

    /// "Until end of turn, you may look at the top card of your library any time and you may play
    /// cards from the top of your library. If you cast a spell this way, pay life equal to its
    /// mana value rather than pay its mana cost.": three rule changes of one duration, the look,
    /// the lands and the spells.
    pub(super) fn play_from_library_top(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChangeRule {
                rule:
                    look @ RuleChange {
                        what: Governed::Player(crate::PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
                        ..
                    },
                duration,
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        players: Players::You,
                        what: Governed::PlayLandsFrom(Zone::Library),
                        ..
                    },
                duration: lands,
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        players: Players::You,
                        what:
                            Governed::CastFromLibraryTop {
                                spells: Filter::Any,
                                pay_life,
                            },
                        ..
                    },
                duration: spells,
            },
        ] = effects
        else {
            return None;
        };
        if duration != lands || duration != spells {
            return None;
        }
        let prefix = self.duration_prefix(*duration);
        let look = self.rule_change(look);
        let mut clauses = vec![format!(
            "{prefix}{look} and you may play cards from the top of your library"
        )];
        if *pay_life {
            clauses.push(PAY_LIFE_FOR_MANA.to_owned());
        }
        Some(clauses)
    }

    /// "Tap all other artifacts. They don't untap during their controllers' untap steps ..."
    pub(super) fn tap_others_and_lock_untap(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [Effect::Tap(tapped), Effect::ChangeRule { rule, duration }] = effects else {
            return None;
        };
        let (Governed::UntapInUntapStep(locked), When::Never) = (rule.what, rule.when) else {
            return None;
        };
        if *tapped != locked {
            return None;
        }
        let Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = *tapped
        else {
            return None;
        };
        let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        let suffix = duration_suffix(*duration, &self.this);
        Some(vec![
            format!("tap all other {permanents}"),
            format!("they don't untap during their controllers' untap steps{suffix}"),
        ])
    }

    /// A lock on other permanents, which Oracle words with its duration after it: "That
    /// creature doesn't untap during its controller's untap step for as long as you control
    /// this creature", "They don't untap during their controllers' untap steps for as long as
    /// this artifact remains tapped".
    fn untap_lock(&mut self, rule: &RuleChange, duration: Duration) -> Option<String> {
        let (Governed::UntapInUntapStep(objects), When::Never) = (rule.what, rule.when) else {
            return None;
        };
        if objects == Objects::This {
            return None;
        }
        let suffix = duration_suffix(duration, &self.this);
        let text = if self.is_plural(objects) {
            let what = if objects == Objects::Those {
                "they".to_owned()
            } else {
                self.objects(objects)
            };
            format!("{what} don't untap during their controllers' untap steps{suffix}")
        } else {
            let what = if let Objects::Target(n) = objects
                && self.mentioned.get(n.index()) == Some(&true)
            {
                let filter = self.targets[n.index()].filter;
                self.noun(filter, Kind::Permanent).that_permanent()
            } else {
                self.objects(objects)
            };
            format!("{what} doesn't untap during its controller's untap step{suffix}")
        };
        Some(text)
    }

    /// "Target creature can't attack or block this turn" and "target creature attacks this
    /// turn if able".
    fn combat_this_turn(&mut self, rule: &RuleChange, duration: Duration) -> Option<String> {
        if let Some(clause) = self.attacks_during(rule.what, duration) {
            return Some(clause);
        }
        if let Some(clause) = self.attacks_player_this_combat(rule, duration) {
            return Some(clause);
        }
        // "You choose which creatures block this combat and how those creatures block."
        if duration == Duration::EndOfCombat
            && let Some(chosen) = self.chosen_combat_this_turn(rule)
        {
            return Some(chosen.replacen("this turn", "this combat", 1));
        }
        if duration != Duration::EndOfTurn {
            return self.block_ban_this_combat(rule, duration);
        }
        match (rule.what, rule.when) {
            (
                Governed::AttackOrBlock(_)
                | Governed::BlockAnyNumber(_)
                | Governed::BlockAdditional(..),
                When::Never | When::AsUsual,
            ) => Some(format!("{} this turn", self.rule_change(rule))),
            // "This turn, creatures can't attack unless their controller pays {X} for each ...".
            (Governed::AttackCostAnywhereBy(_), _) => {
                Some(format!("this turn, {}", self.rule_change(rule)))
            }
            _ => None,
        }
    }

    /// A rule change from a resolving spell or ability, with how long it lasts.
    pub(super) fn change_rule(&mut self, rule: &RuleChange, duration: Duration) -> Vec<String> {
        let next = self.during_next_turn(rule, duration);
        let lock = next.or_else(|| self.untap_lock(rule, duration));
        let open = lock.or_else(|| self.open_to_a_player(rule, duration));
        if let Some(clause) = open.or_else(|| self.costs_this_turn(rule, duration)) {
            return vec![clause];
        }
        if matches!(rule.what, Governed::BlockSameSector) && duration == Duration::EndOfTurn {
            return vec![super::sectors::same_sector_blocks(" this turn")];
        }
        if super::rules::again::says_how_long_last(rule.what) {
            let suffix = super::rules::again::suffix(rule.what, duration, &self.this);
            return vec![format!("{}{suffix}", self.rule_change(rule))];
        }
        // Each says "this turn" itself, or is part of the replacement that starts it.
        if matches!(
            rule.what,
            Governed::OfPermanents { .. } | Governed::GetCounters(_)
        ) {
            return vec![self.started_change(rule)];
        }
        if super::rules::again::says_this_turn_last(rule.what) && duration == Duration::EndOfTurn {
            return vec![format!("{} this turn", self.rule_change(rule))];
        }
        if duration == Duration::EndOfTurn
            && let Some(clause) = self.combat_change_this_turn(rule)
        {
            return vec![clause];
        }
        // "Target creature must be blocked this turn if able."
        if let (Governed::MustBeBlocked(objects), Duration::EndOfTurn) = (rule.what, duration) {
            let attackers = self.objects(objects);
            return vec![format!("{attackers} must be blocked this turn if able")];
        }
        if let Some(clause) = self.combat_this_turn(rule, duration) {
            return vec![clause];
        }
        // "Target creature blocks this turn if able."
        if let (Governed::BlocksAnyIfAble(objects), Duration::EndOfTurn) = (rule.what, duration) {
            return vec![self.blocks_any_if_able(objects, "this turn")];
        }
        if let (what @ Governed::BlocksIfAble { .. }, Duration::EndOfTurn | Duration::EndOfCombat) =
            (rule.what, duration)
        {
            return vec![self.blocks_one_this_turn(what)];
        }
        // "Target creature an opponent controls attacks you this turn if able."
        if let (Governed::AttacksPlayerIfAble(objects), Duration::EndOfTurn) = (rule.what, duration)
        {
            let verb = if self.is_plural(objects) {
                "attack"
            } else {
                "attacks"
            };
            let who = self.player(rule.players);
            let attackers = self.objects(objects);
            return vec![format!("{attackers} {verb} {who} this turn if able")];
        }
        if duration == Duration::EndOfTurn
            && let Some(clauses) = (self.counted_block_ban(rule))
                .or_else(|| self.block_ban_this_turn(rule).map(|clause| vec![clause]))
                .or_else(|| self.rule_this_turn(rule).map(|clause| vec![clause]))
        {
            return clauses;
        }
        // "This creature can attack this turn as though it didn't have defender."
        if let (Governed::AttackDespiteDefender(objects), Duration::EndOfTurn) =
            (rule.what, duration)
        {
            return vec![self.attack_despite_defender(objects, " this turn")];
        }
        // "Target creature can't be blocked this turn except by creatures with flying."
        if let (Governed::BlockedBy { attackers, by }, Duration::EndOfTurn) = (rule.what, duration)
        {
            return vec![self.blocking_restriction(attackers, by, " this turn")];
        }
        // "This creature assigns no combat damage this turn", or "this combat".
        if let Governed::AssignsCombatDamage { creatures, by } = rule.what
            && let Some(when) = match duration {
                Duration::EndOfTurn => Some(" this turn"),
                Duration::EndOfCombat => Some(" this combat"),
                _ => None,
            }
        {
            return vec![self.damage_assignment(creatures, by, when)];
        }
        if let (
            Governed::Attack(attackers @ (Objects::Target(_) | Objects::All { .. })),
            Duration::UntilYourNextTurn | Duration::EndOfTurn | Duration::EndOfCombat,
        ) = (rule.what, duration)
            && rule.when == When::Never
        {
            let until = match duration {
                Duration::EndOfTurn => "this turn",
                Duration::EndOfCombat => "this combat",
                _ => "until your next turn",
            };
            let attackers = self.banned_creatures_of(rule.players, attackers);
            return vec![format!("{attackers} can't attack {until}")];
        }
        // "Players can't gain life this turn", "they can't gain life for the rest of the game".
        if let Governed::Player(changes) = rule.what
            && changes == PlayerRules::CANT_GAIN_LIFE
        {
            return vec![self.cant_gain_life(rule.players, Some(duration))];
        }
        let stopped = self.stops_that_mana_value(rule, duration);
        vec![stopped.unwrap_or_else(|| self.lasting_change(rule, duration))]
    }

    /// "Until end of turn, [change]", and "you have no maximum hand size for the rest of the
    /// game" of a change to a player's rules that never ends.
    fn lasting_change(&mut self, rule: &RuleChange, duration: Duration) -> String {
        if let Some(gained) = self.gained_protection(rule, duration) {
            return gained;
        }
        // "Players can't lose life this turn", "players can't lose the game or win the game this
        // turn".
        if let Governed::Player(changes) = rule.what
            && duration == Duration::EndOfTurn
            && (changes == PlayerRules::CANT_LOSE_LIFE
                || changes == PlayerRules::CANT_LOSE_GAME
                || changes == PlayerRules::CANT_WIN_GAME
                || changes == PlayerRules::CANT_LOSE_GAME.union(PlayerRules::CANT_WIN_GAME))
        {
            let clause = self.player_rules(rule.players, changes, true);
            return format!("{clause} this turn");
        }
        let prefix = self.duration_prefix(duration);
        let clause = if let Governed::Player(changes) = rule.what {
            // "Until end of turn, you may look at face-down creatures you don't control any time":
            // the creatures of your opponents, as a static ability says ("your opponents control").
            self.player_rules(rule.players, changes, true).replace(
                "face-down creatures your opponents control",
                "face-down creatures you don't control",
            )
        } else {
            self.rule_change(rule)
        };
        if matches!(rule.what, Governed::Player(_) | Governed::GoadedMatching(_))
            && duration == Duration::Indefinite
        {
            format!("{clause} for the rest of the game")
        } else if duration == Duration::DuringTheirNextTurn {
            // "Each opponent can't cast instant or sorcery spells during that player's next turn."
            format!("{clause}{}", duration_suffix(duration, &self.this))
        } else {
            format!("{prefix}{clause}")
        }
    }

    /// "All creatures able to block this creature this turn do so.", "You may play up to
    /// three additional lands this turn." and "You may cast spells this turn as though they
    /// had flash."
    fn rule_this_turn(&mut self, rule: &RuleChange) -> Option<String> {
        match (rule.what, rule.when) {
            // "You may cast spells from your graveyard this turn."
            (
                Governed::CastFromGraveyard {
                    spells: Filter::Any,
                    parts: [],
                    enters_with: None,
                },
                When::AsUsual,
            ) => {
                let clause = self.cast_from_graveyard(rule.players, Filter::Any, &[], None);
                Some(format!("{clause} this turn"))
            }
            // "You may cast spells from your hand this turn without paying their mana costs."
            (Governed::AlternativeCost { cost: None, .. }, When::AsUsual) => {
                let clause = self.rule_change(rule);
                Some(clause.replacen(" without paying", " this turn without paying", 1))
            }
            // The words of each say "this turn" themselves.
            (Governed::CastOnceFromGraveyard { .. }, When::AsUsual)
            | (Governed::MoreSpellsThisTurn(_), When::Never) => Some(self.rule_change(rule)),
            (Governed::MustBlock(objects), _) => {
                let attackers = self.objects(objects);
                Some(format!(
                    "all creatures able to block {attackers} this turn do so"
                ))
            }
            (Governed::ExtraLoyaltyActivations(_), _) => Some(self.started_change(rule)),
            (Governed::PlayOtherGraveyardsAsYours, _) => Some(self.other_graveyards(rule, true)),
            (Governed::ExtraLandPlays(n), _) => {
                let lands = if n == 1 {
                    "an additional land".to_owned()
                } else {
                    format!("up to {} additional lands", number(n))
                };
                let who = self.player(rule.players);
                Some(format!("{who} may play {lands} this turn"))
            }
            // "Target player can't cast spells this turn."
            (Governed::CastSpells(_), When::Never) => {
                Some(format!("{} this turn", self.rule_change(rule)))
            }
            (Governed::CastSpells(Filter::Any), When::AsInstant) => {
                let who = self.player(rule.players);
                Some(format!(
                    "{who} may cast spells this turn as though they had flash"
                ))
            }
            _ => None,
        }
    }

    /// A mana change from a resolving spell or ability, with how long it lasts:
    /// "until end of turn, whenever a player taps an Island for mana, that player adds an
    /// additional {U}".
    pub(super) fn change_mana(&mut self, change: &ManaChange, duration: Duration) -> Vec<String> {
        let prefix = self.duration_prefix(duration);
        vec![format!("{prefix}{}", self.mana_change_clause(change))]
    }

    /// How long a permission for `cards`, said as `what`, lasts: what goes before the clause,
    /// how the clause names the cards, and what goes after it.
    #[allow(clippy::too_many_lines, reason = "one arm for each duration's words")]
    fn permitted_when(
        &self,
        cards: Objects,
        what: String,
        duration: Duration,
        terms: CastTerms,
    ) -> (String, String, String) {
        match duration {
            Duration::Indefinite => super::plays::permitted_while_exiled(cards, what),
            Duration::EndOfTurn
                if cards == Objects::Those && is_it(&what) && !terms.worded_this_turn =>
            {
                (
                    "until end of turn, ".to_owned(),
                    "that card".to_owned(),
                    String::new(),
                )
            }
            Duration::EndOfTurn if is_it(&what) && cards == Objects::Those => (
                String::new(),
                "that card".to_owned(),
                " this turn".to_owned(),
            ),
            // "Until end of turn, you may play those cards."
            Duration::EndOfTurn
                if cards == Objects::Those
                    && what == "them"
                    && terms.played
                    && !terms.worded_this_turn =>
            {
                (
                    "until end of turn, ".to_owned(),
                    "those cards".to_owned(),
                    String::new(),
                )
            }
            // "Exile the top X cards of your library ... You may play those cards this turn."
            Duration::EndOfTurn if what == "them" && cards == Objects::Those => (
                String::new(),
                "those cards".to_owned(),
                " this turn".to_owned(),
            ),
            Duration::EndOfTurn => (String::new(), what, " this turn".to_owned()),
            Duration::UntilYourNextEndStep if is_it(&what) && cards == Objects::Those => (
                String::new(),
                "that card".to_owned(),
                " until your next end step".to_owned(),
            ),
            Duration::UntilYourNextEndStep if what == "them" && cards == Objects::Those => (
                String::new(),
                "those cards".to_owned(),
                " until your next end step".to_owned(),
            ),
            Duration::UntilYourNextTurn
            | Duration::UntilTurnedFaceDown
            | Duration::UntilYourNextEndStep
            | Duration::UntilYourNextUpkeep
            | Duration::UntilNextEndStep
            | Duration::EndOfNextTurn
            | Duration::UntilTheirNextUntapStep(_)
            | Duration::UntilTheirNextTurn(_)
            | Duration::DuringTheirNextTurn
            | Duration::UntilPlayerCasts(_) => {
                let suffix = duration_suffix(duration, &self.this);
                (String::new(), what, suffix)
            }
            // "They may play those cards until the end of their next turn."
            Duration::EndOfTheirNextTurn => {
                let cards = match what.as_str() {
                    "it" => "that card".to_owned(),
                    "them" => "those cards".to_owned(),
                    _ => what,
                };
                let suffix = duration_suffix(duration, &self.this);
                (String::new(), cards, suffix)
            }
            // "Until that player's next end step, they may play that card", ahead of the clause.
            Duration::UntilTheirNextEndStep
            | Duration::WhileTopOfLibrary
            | Duration::ThroughNextCombat(_) => {
                let cards = match what.as_str() {
                    "it" => "that card".to_owned(),
                    "them" => "those cards".to_owned(),
                    _ => what,
                };
                (self.duration_prefix(duration), cards, String::new())
            }
            // "Until the end of your next turn, you may play that card", ahead of the clause.
            Duration::EndOfYourNextTurn if is_it(&what) && cards == Objects::Those => (
                "until the end of your next turn, ".to_owned(),
                "that card".to_owned(),
                String::new(),
            ),
            Duration::EndOfYourNextTurn if what == "them" && cards == Objects::Those => (
                "until the end of your next turn, ".to_owned(),
                "those cards".to_owned(),
                String::new(),
            ),
            // "You may play that card until you exile another card with this creature."
            Duration::UntilAnotherExiledWithThis => {
                let card = match what.as_str() {
                    "it" => "that card".to_owned(),
                    "them" => "those cards".to_owned(),
                    _ => what,
                };
                let until = format!(" until you exile another card with {}", self.this);
                (String::new(), card, until)
            }
            Duration::WhileSameController => (
                String::new(),
                what,
                " for as long as they control it".to_owned(),
            ),
            Duration::WhileControlled => (
                String::new(),
                what,
                " until you lose control of the spell or the permanent it becomes".to_owned(),
            ),
            Duration::WhileAttached => (
                String::new(),
                what,
                " until it becomes unattached".to_owned(),
            ),
            // "For as long as you control Hama, you may cast the exiled card." Oracle says of a
            // card that may be played "you may play that card for as long as ...".
            Duration::WhileSource(_)
                if is_it(&what) && cards == Objects::Those && !terms.played =>
            {
                (
                    self.duration_prefix(duration),
                    "the exiled card".to_owned(),
                    String::new(),
                )
            }
            Duration::EndOfYourNextTurn
            | Duration::EndOfCombat
            | Duration::UntilThisCardCastFromExile
            | Duration::ControllersNextCombat
            | Duration::ThatCombat
            | Duration::WhileSource(_)
            | Duration::WhileMonarch(_)
            | Duration::WhileAffectedHas(_)
            | Duration::WhileAffectedTapped
            | Duration::WhileAnyCarriedExiled
            | Duration::WhilePlayerHas(_)
            | Duration::WhileAffectedMatches(_)
            | Duration::WhileAttachedToIt(_)
            | Duration::WhileTapped(_) => (self.duration_prefix(duration), what, String::new()),
        }
    }

    /// "Until end of turn, you may cast that card", "you may cast target card this turn", or
    /// "for as long as that card remains exiled, you may play it", with any extra casting terms,
    /// such as "until end of turn, you may play that card without paying its mana cost".
    pub(super) fn permit_cast(
        &mut self,
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    ) -> Vec<String> {
        if let Some(clauses) = self.permit_during_turn(player, cards, terms) {
            return clauses;
        }
        if let Some(gained) = Self::graveyard_cards_gain_cast(player, cards, duration, terms) {
            return vec![gained];
        }
        if let Some(lands) = self.lands_from_among_them(player, cards, duration, terms) {
            return vec![lands];
        }
        if let Some(spells) = self.spells_from_among_them(cards, duration, terms) {
            return vec![self.clause(player, ("cast", "casts"), |_| spells)];
        }
        if let Some(one) = self.one_from_among_them(cards, terms) {
            self.may = true;
            let cast = self.clause(player, ("cast", "casts"), |_| one);
            return vec![format!("{}{cast}", self.duration_prefix(duration))];
        }
        if terms.adventure_only {
            return vec![self.cast_as_an_adventure(player, cards, duration)];
        }
        let what = self.taken_from(cards);
        // "It becomes plotted." (see CR 702.170c): the card's owner may cast it as a plotted
        // card, which the reminder text says.
        if terms == CastTerms::PLOTTED && duration == Duration::Indefinite {
            return vec![format!("{what} becomes plotted")];
        }
        // "It becomes foretold." (see CR 702.143d): the card's owner may cast it as a foretold card.
        if terms == CastTerms::FORETOLD && duration == Duration::Indefinite {
            return vec![format!("{what} becomes foretold")];
        }
        let (before, it, after) = self
            .so_many_of_them(cards, &what, duration, terms)
            .unwrap_or_else(|| self.permitted_when(cards, what, duration, terms));
        let it = if terms.of_permanents() {
            "permanent spells from among them".to_owned()
        } else {
            it
        };
        self.may = true;
        let several = terms.max_casts != Some(1)
            && (it == "them" || it.ends_with("cards") || terms.of_permanents());
        let verb = if terms.played {
            ("play", "plays")
        } else {
            ("cast", "casts")
        };
        let timing = if terms.later_turns {
            " on a later turn"
        } else if terms.during_your_turn {
            " during your turn"
        } else {
            ""
        };
        let free = super::instead_of_cost::instead_of_mana_cost(terms, several);
        let only_if = terms
            .only_if
            .map_or_default(|condition| format!(" if {}", self.condition(*condition)));
        let cast = if duration == Duration::UntilTheirNextEndStep
            && matches!(player, Players::Target(_) | Players::ThatPlayer)
        {
            self.may = false;
            format!("they may {} {it}{after}{timing}{free}{only_if}", verb.0)
        } else {
            self.clause(player, verb, |_| {
                format!("{it}{after}{timing}{free}{only_if}")
            })
        };
        let mut clauses = vec![format!("{before}{cast}")];
        clauses.extend(self.costs_more(terms));
        clauses.extend(super::cast_extras::entering_tapped(terms, several));
        if terms.any_mana {
            super::top_cards::spend_any_mana(&mut clauses, several);
        }
        self.spend_as_any_color(player, terms, several, &mut clauses);
        clauses.extend(self.life_for_mana_value(player, terms));
        if terms.exiled_instead {
            let graveyard = self.possessive(player);
            clauses.push(format!(
                "if that spell would be put into {graveyard} graveyard, exile it instead"
            ));
        }
        if terms.bottomed_instead {
            clauses.push(super::cast_offer::BOTTOMED_INSTEAD.to_owned());
        }
        clauses.extend(super::cast_extras::limited(terms));
        clauses
    }

    /// "You may cast that card without paying its mana cost", or with `copy`, "copy that
    /// card. You may cast the copy without paying its mana cost" (see CR 707.12).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn may_cast(
        &mut self,
        player: Players,
        card: Objects,
        terms: CastTerms,
        free_below: Option<Amount>,
        copy: bool,
        face: CastFace,
        within_x: bool,
        any_number: bool,
    ) -> Vec<String> {
        if any_number && !(copy && self.costs_exiled_card()) {
            if copy {
                return self.cast_copies(player, card, terms);
            }
            if face == CastFace::Played {
                return vec![self.play_any_number(player, card, terms)];
            }
            return vec![self.cast_any_number(player, card, terms, free_below)];
        }
        if within_x || face != CastFace::Up {
            return self.cast_face_down(player, card, terms.free, face, within_x);
        }
        if copy
            && let Some(said) = super::cast_extras::cheaper_copy(player, card, terms, free_below)
        {
            return said;
        }
        let mut clauses = self.cast_offer(player, card, terms, free_below);
        if copy {
            let named = self.objects(card);
            for clause in &mut clauses {
                *clause = clause.replacen(&format!(" {named}"), " the copy", 1);
            }
            // A new sentence names a card an instruction before moved as "that card".
            let copied = if is_it(&named) { "that card" } else { &named };
            // An ability of the card itself, which it gained: "Create a copy of this card."
            let made = if card == Objects::This {
                format!("create a copy of {copied}")
            } else {
                format!("copy {copied}")
            };
            clauses.insert(0, made);
        }
        clauses
    }
}
