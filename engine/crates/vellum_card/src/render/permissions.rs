//! Templates for instructions that let a player cast or play a card, or change a rule of the
//! game for a while: "you may cast it this turn", "it gains flashback until end of turn",
//! "until end of turn, you may play lands from your graveyard".

use super::Ctx;
use super::filters::Kind;
use super::words::mana_text;
use crate::CounterKind;
use crate::characteristics::Keywords;
use crate::continuous::{
    Added, Duration, Governed, ManaChange, Modification, PlayerRules, RuleChange, Tapped, When,
};
use crate::effect::{Amount, CastFace, CastTerms, Comparison, Effect, Objects, Players};
use crate::filter::Filter;
use crate::filter::{Stat, StatValue};
use crate::ids::Zone;

/// What a choice from exile takes when restricted by owner and counter.
#[must_use]
pub fn opponents_exiled_counter_card(kind: CounterKind) -> String {
    let name = super::words::with_article(kind.name());
    format!("an exiled card an opponent owns with {name} counter on it")
}

/// What a permission to cast from the top of a library says of its cost
/// ([`Governed::CastFromLibraryTop`]'s `pay_life`).
const PAY_LIFE_FOR_MANA: &str = "if you cast a spell this way, pay life equal to its mana value \
     rather than pay its mana cost";

impl Ctx {
    /// "Until end of turn, you may play the card you own exiled this way and each other card
    /// exiled this way with lesser mana value than it without paying their mana costs."
    pub(super) fn play_those_under_yours(
        &mut self,
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    ) -> Option<Vec<String>> {
        let Objects::Matching(
            &Objects::Those,
            Filter::AnyOf(
                &[
                    Filter::Owned(&Players::You),
                    Filter::Stat {
                        stat: Stat::ManaValue,
                        cmp: Comparison::LessThan,
                        value: StatValue::Amount(&Amount::ManaValue(yours)),
                    },
                ],
            ),
        ) = cards
        else {
            return None;
        };
        if player != Players::You
            || duration != Duration::EndOfTurn
            || terms != CastTerms::PLAIN.played().free()
            || yours != Objects::Matching(&Objects::Those, Filter::Owned(&Players::You))
        {
            return None;
        }
        Some(vec![
            "until end of turn, you may play the card you own exiled this way and each other \
             card exiled this way with lesser mana value than it without paying their mana costs"
                .to_owned(),
        ])
    }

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

    /// How long a resolved effect lasts, ahead of what it does: "until end of turn, ", "for as
    /// long as this creature remains on the battlefield, ", or nothing for no duration.
    pub(super) fn duration_prefix(&self, duration: Duration) -> String {
        match duration {
            Duration::EndOfTurn => "until end of turn, ".to_owned(),
            Duration::UntilYourNextTurn => "until your next turn, ".to_owned(),
            Duration::UntilYourNextEndStep => "until your next end step, ".to_owned(),
            Duration::EndOfYourNextTurn => "until the end of your next turn, ".to_owned(),
            Duration::WhileControlled => {
                "until you lose control of the spell or the permanent it becomes, ".to_owned()
            }
            Duration::WhileAttached => "until it becomes unattached, ".to_owned(),
            Duration::EndOfCombat => "until end of combat, ".to_owned(),
            Duration::UntilAnotherExiledWithThis => {
                format!("until you exile another card with {}, ", self.this)
            }
            Duration::WhileSource(bound) => {
                format!("{}, ", super::words::source_bound(bound, &self.this))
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
        let suffix = super::words::duration_suffix(*duration, &self.this);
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
        let suffix = super::words::duration_suffix(duration, &self.this);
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

    /// A rule change from a resolving spell or ability, with how long it lasts: "until end of
    /// turn, ..." ahead of it, or "this turn" after a prevention of all damage.
    pub(super) fn change_rule(&mut self, rule: &RuleChange, duration: Duration) -> Vec<String> {
        if let Some(lock) = self.untap_lock(rule, duration) {
            return vec![lock];
        }
        if matches!(
            rule.what,
            Governed::PreventDamage { .. }
                | Governed::Block(Objects::Target(_))
                | Governed::Counter(Objects::All {
                    zone: Zone::Stack,
                    ..
                })
        ) && duration == Duration::EndOfTurn
        {
            return vec![format!("{} this turn", self.rule_change(rule))];
        }
        // "Target creature must be blocked this turn if able."
        if let (Governed::MustBeBlocked(objects), Duration::EndOfTurn) = (rule.what, duration) {
            let attackers = self.objects(objects);
            return vec![format!("{attackers} must be blocked this turn if able")];
        }
        // "Target creature defending player controls blocks it this combat if able." of a
        // trigger in combat, and "Target creature blocks target creature this turn if able."
        // of a spell or activated ability.
        if let (
            Governed::BlocksIfAble {
                blockers,
                attackers,
            },
            Duration::EndOfTurn,
        ) = (rule.what, duration)
        {
            let verb = if self.is_plural(blockers) {
                "block"
            } else {
                "blocks"
            };
            let blockers = self.objects(blockers);
            let (attackers, when) = if self.trigger.is_some() {
                let attackers = if attackers == Objects::This {
                    "it".to_owned()
                } else {
                    self.objects(attackers)
                };
                (attackers, "this combat")
            } else {
                (self.objects(attackers), "this turn")
            };
            return vec![format!("{blockers} {verb} {attackers} {when} if able")];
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
            && let Some(ban) = self.block_ban_this_turn(rule)
        {
            return vec![ban];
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
        // "This creature assigns no combat damage this turn."
        if let (Governed::AssignsCombatDamage { creatures, by }, Duration::EndOfTurn) =
            (rule.what, duration)
        {
            return vec![self.damage_assignment(creatures, by, " this turn")];
        }
        if let (
            Governed::Attack {
                attackers: attackers @ Objects::Target(_),
                unless_defender_controls: None,
            },
            Duration::UntilYourNextTurn,
        ) = (rule.what, duration)
        {
            return vec![format!(
                "{} can't attack until your next turn",
                self.objects(attackers)
            )];
        }
        // "Players can't gain life this turn", "they can't gain life for the rest of the game".
        if let Governed::Player(changes) = rule.what
            && changes == PlayerRules::CANT_GAIN_LIFE
        {
            return vec![self.cant_gain_life(rule.players, Some(duration))];
        }
        vec![self.lasting_change(rule, duration)]
    }

    /// "Until end of turn, [change]", and "you have no maximum hand size for the rest of the
    /// game" of a change to a player's rules that never ends.
    fn lasting_change(&mut self, rule: &RuleChange, duration: Duration) -> String {
        let prefix = self.duration_prefix(duration);
        let clause = if let Governed::Player(changes) = rule.what {
            self.player_rules(rule.players, changes, true)
        } else {
            self.rule_change(rule)
        };
        if matches!(rule.what, Governed::Player(_)) && duration == Duration::Indefinite {
            format!("{clause} for the rest of the game")
        } else {
            format!("{prefix}{clause}")
        }
    }

    /// "It can't be blocked this turn." and "Target creature can't block this turn."
    fn block_ban_this_turn(&mut self, rule: &RuleChange) -> Option<String> {
        if let Governed::BeBlocked(attackers) = rule.what {
            let attackers = self.objects(attackers);
            return Some(format!("{attackers} can't be blocked this turn"));
        }
        if let (Governed::Block(blockers), crate::When::Never) = (rule.what, rule.when) {
            let blockers = self.objects(blockers);
            return Some(format!("{blockers} can't block this turn"));
        }
        None
    }

    /// A mana change clause, used by both [`Effect::ChangeMana`] and [`AbilityKind::ManaChange`].
    pub(super) fn mana_change_clause(&mut self, change: &ManaChange) -> String {
        match *change {
            ManaChange::Adds { tapped, added } => match tapped {
                Tapped::AttachedTo => {
                    let what = self.attached_to();
                    let mana = match added {
                        Added::Of(set) => format!("an additional {}", super::words::mana_set(set)),
                        Added::TypeProduced => {
                            let noun = what.strip_prefix("enchanted ").unwrap_or("permanent");
                            format!("one mana of any type that {noun} produced")
                        }
                        Added::ChosenColor => {
                            "an additional one mana of the chosen color".to_owned()
                        }
                        Added::AnyColor(1) => "an additional one mana of any color".to_owned(),
                        Added::AnyColor(n) => format!(
                            "an additional {} mana in any combination of colors",
                            super::words::number(n)
                        ),
                    };
                    format!("whenever {what} is tapped for mana, its controller adds {mana}")
                }
                Tapped::A(filter) | Tapped::Your(filter) => {
                    let noun = self.noun(filter, Kind::Permanent);
                    let what = noun.indefinite(Kind::Permanent);
                    let mana = match added {
                        Added::Of(set) => format!("an additional {}", super::words::mana_set(set)),
                        Added::TypeProduced => format!(
                            "one mana of any type that {} produced",
                            noun.singular(Kind::Permanent)
                        ),
                        Added::ChosenColor => {
                            "an additional one mana of the chosen color".to_owned()
                        }
                        Added::AnyColor(1) => "an additional one mana of any color".to_owned(),
                        Added::AnyColor(n) => format!(
                            "an additional {} mana in any combination of colors",
                            super::words::number(n)
                        ),
                    };
                    if matches!(tapped, Tapped::Your(_)) {
                        format!("whenever you tap {what} for mana, add {mana}")
                    } else {
                        format!("whenever a player taps {what} for mana, that player adds {mana}")
                    }
                }
            },
            ManaChange::ReplaceIfAtLeast {
                tapped,
                min_amount,
                replacement,
            } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let quantity = super::words::number(min_amount);
                let mana = super::words::mana_set(replacement);
                format!(
                    "if {what} is tapped for {quantity} or more mana, it produces {mana} instead of any other type and amount"
                )
            }
            ManaChange::Multiplies { tapped, by } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let times = match by {
                    2 => "twice".to_owned(),
                    3 => "three times".to_owned(),
                    n => format!("{n} times"),
                };
                format!(
                    "if you tap {what} for mana, it produces {times} as much of that mana instead"
                )
            }
        }
    }

    /// A mana change from a resolving spell or ability, with how long it lasts:
    /// "until end of turn, whenever a player taps an Island for mana, that player adds an
    /// additional {U}".
    pub(super) fn change_mana(&mut self, change: &ManaChange, duration: Duration) -> Vec<String> {
        let prefix = self.duration_prefix(duration);
        vec![format!("{prefix}{}", self.mana_change_clause(change))]
    }

    /// "Target instant card in your graveyard gains flashback until end of turn. The
    /// flashback cost is equal to its mana cost."
    pub(super) fn gain_flashback(&mut self, cards: Objects) -> Vec<String> {
        let plural = self.is_plural(cards);
        let what = self.objects(cards);
        let gains = if plural { "gain" } else { "gains" };
        vec![
            format!("{what} {gains} flashback until end of turn"),
            "the flashback cost is equal to its mana cost".to_owned(),
        ]
    }

    /// How long a permission for `cards`, said as `what`, lasts: what goes before the clause,
    /// how the clause names the cards, and what goes after it.
    fn permitted_when(
        &self,
        cards: Objects,
        what: String,
        duration: Duration,
        terms: CastTerms,
    ) -> (String, String, String) {
        match duration {
            // "You may play the exiled cards for as long as they remain exiled."
            Duration::Indefinite if what == "them" && cards == Objects::Those => (
                String::new(),
                "the exiled cards".to_owned(),
                " for as long as they remain exiled".to_owned(),
            ),
            Duration::Indefinite => {
                let card = if what == "it" {
                    "that card".to_owned()
                } else {
                    what
                };
                (
                    format!("for as long as {card} remains exiled, "),
                    "it".to_owned(),
                    String::new(),
                )
            }
            Duration::EndOfTurn
                if cards == Objects::Those && what == "it" && !terms.worded_this_turn =>
            {
                (
                    "until end of turn, ".to_owned(),
                    "that card".to_owned(),
                    String::new(),
                )
            }
            Duration::EndOfTurn if what == "it" && cards == Objects::Those => (
                String::new(),
                "that card".to_owned(),
                " this turn".to_owned(),
            ),
            // "Exile the top X cards of your library ... You may play those cards this turn."
            Duration::EndOfTurn if what == "them" && cards == Objects::Those => (
                String::new(),
                "those cards".to_owned(),
                " this turn".to_owned(),
            ),
            Duration::EndOfTurn => (String::new(), what, " this turn".to_owned()),
            Duration::UntilYourNextTurn => {
                (String::new(), what, " until your next turn".to_owned())
            }
            Duration::UntilYourNextEndStep if what == "it" && cards == Objects::Those => (
                String::new(),
                "that card".to_owned(),
                " until your next end step".to_owned(),
            ),
            Duration::UntilYourNextEndStep if what == "them" && cards == Objects::Those => (
                String::new(),
                "those cards".to_owned(),
                " until your next end step".to_owned(),
            ),
            Duration::UntilYourNextEndStep => {
                (String::new(), what, " until your next end step".to_owned())
            }
            // "Until the end of your next turn, you may play that card", ahead of the clause.
            Duration::EndOfYourNextTurn if what == "it" && cards == Objects::Those => (
                "until the end of your next turn, ".to_owned(),
                "that card".to_owned(),
                String::new(),
            ),
            Duration::EndOfYourNextTurn if what == "them" && cards == Objects::Those => (
                "until the end of your next turn, ".to_owned(),
                "those cards".to_owned(),
                String::new(),
            ),
            Duration::EndOfYourNextTurn => (self.duration_prefix(duration), what, String::new()),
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
            // "For as long as you control Hama, you may cast the exiled card."
            Duration::WhileSource(_) if what == "it" && cards == Objects::Those => (
                self.duration_prefix(duration),
                "the exiled card".to_owned(),
                String::new(),
            ),
            Duration::EndOfCombat | Duration::WhileSource(_) => {
                (self.duration_prefix(duration), what, String::new())
            }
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
        let what = self.taken_from(cards);
        // "It becomes plotted." (see CR 702.170c): the card's owner may cast it as a plotted
        // card, which the reminder text says.
        if terms == CastTerms::PLOTTED && duration == Duration::Indefinite {
            return vec![format!("{what} becomes plotted")];
        }
        let (before, it, after) = self.permitted_when(cards, what, duration, terms);
        self.may = true;
        let several = it == "them" || it.ends_with("cards");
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
        let free = instead_of_mana_cost(terms, several);
        let only_if = terms
            .only_if
            .map(|condition| format!(" if {}", self.condition(*condition)))
            .unwrap_or_default();
        let cast = self.clause(player, verb, |_| {
            format!("{it}{after}{timing}{free}{only_if}")
        });
        let mut clauses = vec![format!("{before}{cast}")];
        if terms.costs_more > 0 {
            clauses.push(format!(
                "a spell cast this way costs {{{}}} more to cast",
                terms.costs_more
            ));
        }
        if terms.lands_tapped {
            clauses.push("each land played this way enters tapped".to_owned());
        }
        if terms.any_mana {
            let spells = if several {
                "spells this way"
            } else {
                "that spell"
            };
            clauses.push(format!("mana of any type can be spent to cast {spells}"));
        }
        if terms.exiled_instead {
            let graveyard = self.possessive(player);
            clauses.push(format!(
                "if that spell would be put into {graveyard} graveyard, exile it instead"
            ));
        }
        clauses
    }

    /// "You may cast that card without paying its mana cost", or with `copy`, "copy that
    /// card. You may cast the copy without paying its mana cost" (see CR 707.12).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn may_cast(
        &mut self,
        player: Players,
        card: Objects,
        free: bool,
        free_below: Option<Amount>,
        copy: bool,
        face: CastFace,
        within_x: bool,
    ) -> Vec<String> {
        if within_x || face != CastFace::Up {
            return self.cast_face_down(player, card, free, face, within_x);
        }
        let mut clauses = self.cast_offer(player, card, free, free_below);
        if copy {
            let named = self.objects(card);
            for clause in &mut clauses {
                *clause = clause.replacen(&format!(" {named}"), " the copy", 1);
            }
            // A new sentence names a card an instruction before moved as "that card".
            let copied = if named == "it" { "that card" } else { &named };
            clauses.insert(0, format!("copy {copied}"));
        }
        clauses
    }

    /// "You may choose a creature card in your hand whose mana cost could be paid by some
    /// amount of, or all of, the mana you spent on {X}. If you do, you may cast that card face
    /// down as a 2/2 creature spell without paying its mana cost", and the replacement effect
    /// of the permanent that spell becomes. Or "you may play [card]" ([`CastFace::Played`]).
    fn cast_face_down(
        &mut self,
        player: Players,
        card: Objects,
        free: bool,
        face: CastFace,
        within_x: bool,
    ) -> Vec<String> {
        let mut clauses = Vec::new();
        let it = if within_x {
            let what = self.one_of(card);
            let whose = format!(
                "{what} whose mana cost could be paid by some amount of, or all of, the mana \
                 you spent on {{X}}"
            );
            self.may = true;
            clauses.push(self.clause(player, ("choose", "chooses"), |_| whose));
            let they = if self.player(player) == "you" {
                "you"
            } else {
                "they"
            };
            format!("if {they} do, {they} may cast that card")
        } else if face == CastFace::Played {
            // "You may play the exiled card", as hideaway's lands say of the card hidden with
            // them.
            self.may = true;
            let what = if card == Objects::ExiledWithThis {
                "the exiled card".to_owned()
            } else {
                self.objects(card)
            };
            self.clause(player, ("play", "plays"), |_| what)
        } else {
            self.may = true;
            let what = self.objects(card);
            self.clause(player, ("cast", "casts"), |_| what)
        };
        let down = match face {
            CastFace::Up | CastFace::Played => "",
            CastFace::DownTurnedUpWhenUsed => " face down as a 2/2 creature spell",
            CastFace::Transformed => " transformed",
        };
        let free = if free {
            " without paying its mana cost"
        } else {
            ""
        };
        clauses.push(format!("{it}{down}{free}"));
        if face == CastFace::DownTurnedUpWhenUsed {
            clauses.push(
                "if the creature that spell becomes as it resolves has not been turned face up \
                 and would assign or deal damage, be dealt damage, or become tapped, instead \
                 it's turned face up and assigns or deals damage, is dealt damage, or becomes \
                 tapped"
                    .to_owned(),
            );
        }
        clauses
    }
}

/// What a permission has its player do rather than pay the mana cost (see CR 118.9), after
/// "you may cast it", of one card or of `several`: "you may play them this turn without paying
/// their mana costs", "by paying {2} rather than its mana cost" as airbend's reminder means,
/// "by waterbending {X} rather than paying its mana cost, where X is its mana value".
fn instead_of_mana_cost(terms: CastTerms, several: bool) -> String {
    if let Some(cost) = terms.instead {
        format!(" by paying {} rather than its mana cost", mana_text(cost))
    } else if terms.waterbends_mana_value {
        " by waterbending {X} rather than paying its mana cost, where X is its mana value"
            .to_owned()
    } else if !terms.free {
        String::new()
    } else if several {
        " without paying their mana costs".to_owned()
    } else {
        " without paying its mana cost".to_owned()
    }
}
