//! The keyword lines of abilities: an ability that a keyword stands for is said as its keyword,
//! with Oracle's reminder text where `reminder` asks for it.

use super::encore::encore_line;
use super::{Ability, AbilityKind, Amount, Behavior, Ctx, Effect, Filter, Objects};
use super::{Measure, Replacement, Rewrite, TriggerEvent, mana_text};
use crate::Limit;
use crate::continuous::Governed;
use crate::render::filters::Kind;
use crate::render::words::{capitalized, counted, supertypes};

impl Ctx {
    pub(super) fn keyword_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        if let Some(line) = replacement_keyword(ability, reminder) {
            return Some(line);
        }
        if let Some((quality, cost)) = ability.splice() {
            return Some(self.splice(quality, cost, reminder));
        }
        if let Some(line) = (plot(ability, reminder).or_else(|| pay_to_ignore(ability)))
            .or_else(|| self.exert_line(ability, reminder))
        {
            return Some(line);
        }
        if let Some(line) = self.suspend(ability, reminder) {
            return Some(line);
        }
        if let Some(line) = cast_keyword(ability) {
            return Some(line);
        }
        if let Some(line) = self.counter_keyword_line(ability, reminder) {
            return Some(line);
        }
        if let Some(line) = self.entry_keyword_line(ability, reminder) {
            return Some(line);
        }
        if let Some(line) = (self.block_keyword_line(ability, reminder))
            .or_else(|| crate::render::attack_keywords::attack_keyword(ability, reminder))
            .or_else(|| crate::render::combat_triggers::combat_trigger_keyword(ability, reminder))
            .or_else(|| self.dies_line(ability, reminder))
            .or_else(|| super::growth::growth_keyword(ability, reminder))
            .or_else(|| self.two_ability_line(ability, reminder))
            .or_else(|| self.hideaway_line(ability, reminder))
            .or_else(|| self.ward(ability))
            .or_else(|| game_keyword(ability, reminder))
            .or_else(|| self.firebending_line(ability, reminder))
        {
            return Some(line);
        }
        if let Some(line) = storm_line(ability) {
            return Some(line);
        }
        if let Some(line) = self.spells_have_storm_line(ability) {
            return Some(line);
        }
        if let Some(line) = self.attach_to_new_token(ability, reminder) {
            return Some(line);
        }
        // Affinity's whole ability (CR 702.41a), with Oracle's reminder text.
        if ability.is_affinity()
            && let Some(rule) = ability.rule()
            && let Some(&quality) = Ability::affinity_quality(rule)
        {
            return Some(self.affinity(rule, quality, reminder));
        }
        if ability.is_cumulative_upkeep() {
            return Some(self.cumulative_upkeep(ability, reminder));
        }
        if ability.is_echo() {
            return Some(super::permanent_costs::echo_line(self, ability, reminder));
        }

        if let Some(line) = (self.annihilator_line(ability, reminder))
            .or_else(|| self.recover_line(ability, reminder))
            .or_else(|| self.commander_line(ability, reminder))
        {
            return Some(line);
        }
        if let Some(n) = ability.toxic_value() {
            return Some(toxic(n, reminder));
        }
        if ability.is_split_second() {
            return Some(self.split_second(ability, reminder));
        }
        if (ability.rule()).is_some_and(|rule| matches!(rule.what, Governed::UmbraArmor(_)))
            && ability.condition().is_none()
        {
            return Some(umbra_armor(reminder));
        }
        if let Some(line) = self.upkeep_spell_line(ability, reminder) {
            return Some(line);
        }
        if ability.kind() != AbilityKind::Activated {
            return self.mobilize(ability, reminder);
        }
        if let Some(line) =
            encore_line(ability, reminder).or_else(|| self.graveyard_return_line(ability, reminder))
        {
            return Some(line);
        }
        outlast(ability, reminder).or_else(|| self.activated_keyword_line(ability, reminder))
    }

    /// The keywords of a spell that comes back at its controller's upkeep: rebound and epic.
    fn upkeep_spell_line(&self, ability: &Ability, reminder: bool) -> Option<String> {
        if ability.is_rebound() {
            Some(rebound(reminder))
        } else if ability.is_epic() {
            Some(self.epic(reminder))
        } else {
            None
        }
    }

    /// Epic's whole ability (CR 702.50a), with Oracle's reminder text, which speaks of new targets
    /// only on a card that has a target.
    fn epic(&self, reminder: bool) -> String {
        let mut text = "Epic".to_owned();
        if reminder {
            text += " (For the rest of the game, you can't cast spells. At the beginning of each \
                     of your upkeeps, copy this spell except for its epic ability.";
            let targets = (self.face.iter().flat_map(|face| face.abilities))
                .any(|ability| !ability.targets().is_empty());
            if targets {
                text += " You may choose a new target for the copy.";
            }
            text += ")";
        }
        text
    }

    /// "[Spells] you cast have storm.": an emblem's triggered ability that does what storm
    /// (CR 702.40a) would do for each such spell ([`crate::Ability::spells_have_storm`]).
    fn spells_have_storm_line(&mut self, ability: &Ability) -> Option<String> {
        let Behavior::Data(Effect::CopySpell {
            spells: Objects::TriggeredOn,
            count: Amount::SpellsCastBefore,
            except: None,
            new_targets: true,
            controller: crate::Players::You,
        }) = ability.body()
        else {
            return None;
        };
        let trigger = ability.trigger()?;
        let crate::trigger::Subject::A(filter) = trigger.subject else {
            return None;
        };
        if trigger.event != TriggerEvent::Casts || trigger.whose != crate::Players::You {
            return None;
        }
        let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
        Some(format!("{} you cast have storm.", capitalized(&spells)))
    }

    /// The keyword lines of activated abilities: level up, crew, equip, ninjutsu and cycling.
    fn activated_keyword_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        let cost = ability.cost();
        // Level up's whole ability (CR 702.87a).
        if ability.is_level_up() && cost.parts().is_empty() {
            return Some(format!("Level up {}", mana_text(cost.mana)));
        }
        // Saddle's and station's whole abilities (CR 702.171a, CR 702.184a), before crew,
        // whose cost saddle's is.
        if let Some(n) = ability.saddle_value() {
            return Some(format!("Saddle {n}"));
        }
        if ability.is_station() {
            return Some("Station".to_owned());
        }
        if ability.is_crew()
            && let Some(Measure::TotalPower(n)) = cost.measure()
        {
            if let Some((_, other)) = cost.crew_alternative() {
                let payment = self.cost_actions(*other).join(", ");
                return Some(format!(
                    "Crew {n}\nYou may {payment} rather than pay {}'s crew cost.",
                    self.this
                ));
            }
            // "Crew 1. Activate only once each turn."
            let limit = if ability.limit() == crate::Limit::OnceEachTurn {
                ". Activate only once each turn"
            } else {
                ""
            };
            return Some(format!("Crew {n}{limit}"));
        }
        // Craft's whole ability (CR 702.167a).
        if ability.is_craft() {
            return self.craft_line(ability, reminder);
        }
        // A variant of equip (see CR 702.6e).
        if ability.is_equip_planeswalker() && cost.parts().is_empty() {
            return Some(format!("Equip planeswalker {}", mana_text(cost.mana)));
        }
        // Equip's whole ability (CR 702.6a): "[Cost]: Attach this permanent to target creature
        // you control. Activate only as a sorcery."
        // With a quality (see CR 702.6c), as Dúnedain Blade's Equip Human {1} and Blackblade
        // Reforged's Equip legendary creature {3}.
        if let Some(quality) = ability.equip_quality_filter()
            && cost.parts().is_empty()
        {
            let mana = mana_text(cost.mana);
            let mut line = match quality {
                Some(Filter::SubtypeWord(word)) => {
                    format!("Equip {} {mana}", word.read(&self.words).name())
                }
                Some(&Filter::Supertypes(set)) => {
                    format!("Equip {} creature {mana}", supertypes(set).join(" "))
                }
                Some(&Filter::Token) => format!("Equip creature token {mana}"),
                _ => format!("Equip {mana}"),
            };
            // "Equip {4}. This ability costs {1} less to activate for each ...".
            if ability.cost_reduction().is_some() {
                line.push('.');
                self.reduction_sentence(ability, &mut line);
            }
            return Some(line);
        }
        // "Equip {X}. X is this Equipment's mana value.", or "Equip {3}" once the mana it comes to is
        // known.
        if ability.equip_quality_filter() == Some(None)
            && matches!(cost.parts(), [crate::CostPart::GenericMana(_)])
        {
            let mut line = format!("Equip {}", self.cost_text(cost));
            let mut x = String::new();
            self.define_cost_x(ability, &mut x);
            if !x.is_empty() {
                line.push('.');
                line.push_str(&x);
            }
            return Some(line);
        }
        // "Equip—Pay 3 life." (CR 702.6a), a cost that is not mana alone.
        if ability.equip_quality_filter() == Some(None) {
            let mut line = format!("Equip—{}.", self.cost_text(cost));
            if ability.limit() == Limit::OnceEachTurn {
                line.push_str(" Activate only once each turn.");
            }
            return Some(line);
        }
        // Reconfigure's first ability, whose line says the second too (CR 702.151a).
        if ability.is_reconfigure() {
            let mana = mana_text(cost.mana);
            return Some(if reminder {
                format!(
                    "Reconfigure {mana} ({mana}: Attach to target creature you control; or \
                     unattach from a creature. Reconfigure only as a sorcery. While attached, \
                     this isn't a creature.)"
                )
            } else {
                format!("Reconfigure {mana}")
            });
        }
        if let Some(line) = counter_keyword_line(ability, reminder) {
            return Some(line);
        }
        // Ninjutsu's whole ability (CR 702.49a), with Oracle's reminder text.
        if ability.is_ninjutsu() {
            let mana = mana_text(cost.mana);
            return Some(if reminder {
                format!(
                    "Ninjutsu {mana} ({mana}, Return an unblocked attacker you control to hand: \
                     Put this card onto the battlefield from your hand tapped and attacking.)"
                )
            } else {
                format!("Ninjutsu {mana}")
            });
        }
        self.cycling_line(ability, reminder)
            .or_else(|| self.mana_keyword_line(ability, reminder))
    }

    /// "Affinity for artifacts (This spell costs {1} less to cast for each artifact you
    /// control.)" ([CR 702.41a]).
    ///
    /// [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a
    fn affinity(&mut self, rule: &crate::RuleChange, quality: Filter, reminder: bool) -> String {
        let quality = self.noun(quality, Kind::Permanent).plural(Kind::Permanent);
        if !reminder {
            return format!("Affinity for {quality}");
        }
        let crate::Governed::SpellCosts {
            change: crate::SpellCost::LessBy(&Amount::Count(&objects)),
            ..
        } = rule.what
        else {
            unreachable!("affinity counts permanents");
        };
        let each = self.one_of_counted(objects);
        format!("Affinity for {quality} (This spell costs {{1}} less to cast for each {each}.)")
    }

    /// Flanking's, rampage's, frenzy's, provoke's or bushido's line. A card that spells bushido out,
    /// calling its creature "it", keeps its words.
    fn block_keyword_line(&self, ability: &Ability, reminder: bool) -> Option<String> {
        let spelled_out = ability.bushido_n().is_some()
            && (self.wording).is_some_and(|wording| !wording.references().is_empty());
        crate::render::block_keywords::block_keyword(ability, reminder).filter(|_| !spelled_out)
    }
}

impl Ctx {
    /// Split second's whole ability (CR 702.61a), with Oracle's reminder text, after "if
    /// [condition]" where it has one.
    fn split_second(&mut self, ability: &Ability, reminder: bool) -> String {
        let said = match ability.condition() {
            Some(&condition) => {
                format!("If {}, it has split second.", self.condition(condition))
            }
            None => "Split second".to_owned(),
        };
        if reminder {
            format!(
                "{said} (As long as this spell is on the stack, players can't cast spells or \
                     activate abilities that aren't mana abilities.)"
            )
        } else {
            said
        }
    }

    /// Splice's keyword line ([CR 702.47a]), "Splice onto Arcane {1}{R}", with Oracle's
    /// reminder text. The quality is said as the spell's adjectives, as Oracle says "Arcane".
    ///
    /// [CR 702.47a]: https://yawgatog.com/resources/magic-rules/#R70247a
    fn splice(&mut self, quality: &Filter, cost: crate::ManaCost, reminder: bool) -> String {
        // The keyword names the quality alone ("Splice onto Arcane"), and its reminder the
        // spell that has it ("an Arcane spell").
        let spell = self.noun(*quality, Kind::Spell).singular(Kind::Spell);
        let named = spell.strip_suffix(" spell").unwrap_or(&spell);
        let cost = mana_text(cost);
        if !reminder {
            return format!("Splice onto {named} {cost}");
        }
        let article = crate::render::words::article(&spell);
        format!(
            "Splice onto {named} {cost} (As you cast {article} {spell}, you may reveal this card \
             from your hand and pay its splice cost. If you do, add this card's effects to that \
             spell.)"
        )
    }

    /// Suspend's keyword line (CR 702.62a), which says its three abilities, with Oracle's
    /// reminder text. A creature card's reminder adds the haste its cast gets.
    fn suspend(&self, ability: &Ability, reminder: bool) -> Option<String> {
        let cost = mana_text(ability.cost().mana);
        // The number paid for {X} is how many counters it gets ([`Ability::suspend_x`]).
        let (line, counters) = if ability.is_suspend_x() {
            let line = format!("Suspend X\u{2014}{cost}");
            (line, "X time counters".to_owned())
        } else {
            let n = ability.suspend_time()?;
            let line = format!("Suspend {n}\u{2014}{cost}");
            (line, counted(n, "time counter", "time counters"))
        };
        if !reminder {
            return Some(line);
        }
        let line = if ability.is_suspend_x() {
            line + ". X can't be 0."
        } else {
            line
        };
        let creature = self
            .face
            .is_some_and(|face| face.types.contains(crate::Types::CREATURE));
        let haste = if creature { " It has haste." } else { "" };
        Some(format!(
            "{line} (Rather than cast this card from your hand, you may pay {cost} and exile it \
             with {counters} on it. At the beginning of your upkeep, remove a time counter. When \
             the last is removed, you may cast it without paying its mana cost.{haste})"
        ))
    }
}

/// Arena shows just the keyword and mana cost on the stack (`K4pLirrqGmg` 51:11 and
/// `5gOyVPr9K7s` 52:28.5). The card keeps the reminder text.
pub fn outlast_label(ability: &Ability) -> Option<String> {
    outlast(ability, false)
}

/// Outlast's whole ability ([CR 702.107a](https://yawgatog.com/resources/magic-rules/#R702107a)):
/// "“Outlast [cost]” means “[Cost], {T}: Put a +1/+1 counter on this creature. Activate only as a
/// sorcery.”"
fn outlast(ability: &Ability, reminder: bool) -> Option<String> {
    ability.is_outlast().then(|| {
        let mana = mana_text(ability.cost().mana);
        if reminder {
            format!(
                "Outlast {mana} ({mana}, {{T}}: Put a +1/+1 counter on this creature. Outlast \
                 only as a sorcery.)"
            )
        } else {
            format!("Outlast {mana}")
        }
    })
}

/// The keyword lines of the activated abilities that put +1/+1 counters on a creature from a
/// card in a hand or graveyard: scavenge and reinforce.
fn counter_keyword_line(ability: &Ability, reminder: bool) -> Option<String> {
    let cost = ability.cost();
    // Scavenge's whole ability (CR 702.97a), with Oracle's reminder text.
    if ability.is_scavenge() {
        let mana = mana_text(cost.mana);
        return Some(if reminder {
            format!(
                "Scavenge {mana} ({mana}, Exile this card from your graveyard: Put a number \
                     of +1/+1 counters equal to this card's power on target creature. Scavenge \
                     only as a sorcery.)"
            )
        } else {
            format!("Scavenge {mana}")
        });
    }
    if ability.is_reinforce_x() {
        let mana = mana_text(cost.mana);
        return Some(if reminder {
            format!(
                "Reinforce X—{mana} ({mana}, Discard this card: Put X +1/+1 counters on \
                     target creature.)"
            )
        } else {
            format!("Reinforce X—{mana}")
        });
    }
    // Reinforce's whole ability (CR 702.77a), with Oracle's reminder text.
    if let Some(n) = ability.is_reinforce() {
        let mana = mana_text(cost.mana);
        let counters = counted(n, "+1/+1 counter", "+1/+1 counters");
        return Some(if reminder {
            format!(
                "Reinforce {n}—{mana} ({mana}, Discard this card: Put {counters} on target \
                     creature.)"
            )
        } else {
            format!("Reinforce {n}—{mana}")
        });
    }
    None
}

impl Ctx {
    /// The lines of the keywords whose whole text is the keyword and a mana cost: fortify (CR
    /// 702.67a), aura swap (CR 702.65a), transmute (CR 702.53a) and transfigure (CR 702.71a), with
    /// Oracle's reminder text.
    fn mana_keyword_line(&self, ability: &Ability, reminder: bool) -> Option<String> {
        let mana = mana_text(ability.cost().mana);
        let (keyword, means) = if ability.is_fortify() {
            let means = format!(
                "{mana}: Attach to target land you control. Fortify only as a sorcery. This card \
                 enters unattached and stays on the battlefield if the land leaves."
            );
            ("Fortify", means)
        } else if ability.is_aura_swap() {
            let means = format!("{mana}: Exchange this Aura with an Aura card in your hand.");
            ("Aura swap", means)
        } else if ability.is_transmute() {
            let means = format!(
                "{mana}, Discard this card: Search your library for a card with the same mana \
                 value as this card, reveal it, put it into your hand, then shuffle. Transmute \
                 only as a sorcery."
            );
            ("Transmute", means)
        } else if ability.is_transfigure() {
            let this = self.this_word();
            let means = format!(
                "{mana}, Sacrifice {this}: Search your library for a creature card with the same \
                 mana value as {this}, put that card onto the battlefield, then shuffle. \
                 Transfigure only as a sorcery."
            );
            ("Transfigure", means)
        } else {
            return None;
        };
        Some(if reminder {
            format!("{keyword} {mana} ({means})")
        } else {
            format!("{keyword} {mana}")
        })
    }
}

/// "Any player may pay {2} for that player to ignore this effect until end of turn." (CR 116.2d).
fn pay_to_ignore(ability: &Ability) -> Option<String> {
    ability.is_special_action_of_a_permanent().then(|| {
        format!(
            "Any player may pay {} for that player to ignore this effect until end of turn.",
            mana_text(ability.cost().mana)
        )
    })
}

/// The keyword lines of replacement and prevention effects: dredge, and absorb's whole ability
/// (CR 702.64a) with Oracle's reminder text.
fn replacement_keyword(ability: &Ability, reminder: bool) -> Option<String> {
    if let Some(&Replacement {
        rewrite: Rewrite::Dredge(n),
        ..
    }) = ability.replacement()
    {
        return Some(format!("Dredge {n}"));
    }
    let n = ability.absorb_n()?;
    Some(if reminder {
        format!(
            "Absorb {n} (If a source would deal damage to this creature, prevent {n} of that \
             damage.)"
        )
    } else {
        format!("Absorb {n}")
    })
}

/// Plot's whole ability (CR 702.170a), with Oracle's reminder text.
fn plot(ability: &Ability, reminder: bool) -> Option<String> {
    if !ability.is_plot() {
        return None;
    }
    let cost = mana_text(ability.cost().mana);
    Some(if reminder {
        format!(
            "Plot {cost} (You may pay {cost} and exile this card from your hand. Cast it as a \
             sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)"
        )
    } else {
        format!("Plot {cost}")
    })
}

impl Ctx {
    /// Living weapon's, job select's and For Mirrodin!'s whole ability: "When this Equipment
    /// enters, create [a token], then attach this Equipment to it." Living weapon's token is a
    /// Phyrexian Germ (CR 702.92a), job select's a Hero (CR 702.182a) and For Mirrodin!'s a
    /// Rebel (CR 702.163a). With another token the ability is
    /// said in full.
    fn attach_to_new_token(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        let (keyword, token) = attachment_keyword(ability, &self.words)?;
        if !reminder {
            return Some(keyword.to_owned());
        }
        let made = self.tokens(token, Amount::Fixed(1));
        Some(format!(
            "{keyword} (When this Equipment enters, create {made}, then attach this to it.)"
        ))
    }
}

/// Both the printed reminder and the trigger on the stack name the keyword by the
/// subtype of the token the Equipment creates.
pub(in crate::render) fn attachment_keyword(
    ability: &Ability,
    words: &crate::words::Words,
) -> Option<(&'static str, &'static crate::CardDef)> {
    let Behavior::Data(Effect::Sequence(
        [
            Effect::CreateTokens {
                token,
                count: Amount::Fixed(1),
                ..
            },
            Effect::Attach {
                objects: Objects::This,
                to: Objects::Those,
            },
        ],
    )) = ability.body()
    else {
        return None;
    };
    if !ability
        .trigger()
        .is_some_and(|trigger| trigger.is_this(TriggerEvent::Enters))
    {
        return None;
    }
    let face = token.faces.first()?;
    let subtypes = face.subtypes.read(words);
    let named = |name: &str| subtypes.iter().any(|s| s.name() == name);
    let keyword = if named("Germ") {
        "Living weapon"
    } else if named("Hero") {
        "Job select"
    } else if named("Rebel") {
        "For Mirrodin!"
    } else {
        return None;
    };
    Some((keyword, token))
}

impl Ctx {
    /// Cumulative upkeep's whole ability (CR 702.24a): a mana cost follows the keyword after a
    /// space, and any other cost or an action after a dash, as a sentence. A lone symbol of two
    /// colors is said as a choice of them, "{G} or {W}".
    fn cumulative_upkeep(&mut self, ability: &Ability, reminder: bool) -> String {
        let cost = ability.cost();
        let keyword = if let Behavior::Data(Effect::Keyword(
            crate::KeywordEffect::CumulativeUpkeepAction(upkeep),
        )) = ability.body()
        {
            let action = self.cumulative_upkeep_action_text(upkeep);
            format!("Cumulative upkeep\u{2014}{action}")
        } else if cost.parts().is_empty() {
            let mana = mana_text(cost.mana);
            let lone = cost.mana.hybrid.pairs().count() == 1 && cost.mana.symbol_count() == 1;
            let mana = if lone {
                mana.replace('/', "} or {")
            } else {
                mana
            };
            format!("Cumulative upkeep {mana}")
        } else {
            format!("Cumulative upkeep\u{2014}{}.", self.cost_text(cost))
        };
        if !reminder {
            return keyword;
        }
        let snow = if cost.mana.snow() > 0 {
            " {S} can be paid with one mana from a snow source."
        } else {
            ""
        };
        format!(
            "{keyword} (At the beginning of your upkeep, put an age counter on this permanent, \
             then sacrifice it unless you pay its upkeep cost for each age counter on it.{snow})"
        )
    }

    fn cumulative_upkeep_action_text(&mut self, upkeep: &crate::UpkeepAction) -> String {
        if let crate::UpkeepLimit::CardsOfOneGraveyard(n) = upkeep.limit
            && matches!(
                upkeep.each,
                Effect::Sequence([
                    Effect::ChooseCards { .. },
                    Effect::PutIntoLibrary {
                        objects: Objects::Those,
                        position: crate::LibraryPosition::Bottom
                            | crate::LibraryPosition::BottomAnyOrder,
                    },
                ])
            )
        {
            let cards = crate::render::words::counted(n, "card", "cards");
            return format!(
                "Put {cards} from a single graveyard on the bottom of their owner's library."
            );
        }
        if let Effect::Sequence(
            [
                Effect::ChooseValue {
                    player: crate::Players::You,
                    kind: crate::ChosenKind::Opponent,
                    among: None,
                },
                Effect::GainLife {
                    player: crate::Players::Chosen,
                    amount,
                },
            ],
        ) = upkeep.each
        {
            return format!("An opponent gains {} life.", self.amount(*amount));
        }
        if let Effect::Sequence(
            [
                Effect::Choose { among, .. },
                Effect::Modify {
                    objects: Objects::Those,
                    modifications: [crate::Modification::ControlBy(crate::Players::You)],
                    ..
                },
            ],
        ) = upkeep.each
        {
            return format!("Gain control of {}.", self.one_of(*among));
        }
        if let Effect::Sequence(
            [
                Effect::Choose { among, .. },
                Effect::AddCounters {
                    objects: Objects::Those,
                    kind,
                    count: Amount::Fixed(n),
                },
            ],
        ) = upkeep.each
        {
            let singular = format!("{} counter", kind.name());
            let plural = format!("{} counters", kind.name());
            let counters = crate::render::words::counted(*n, &singular, &plural);
            return format!("Put {counters} on {}.", self.one_of(*among));
        }
        let clauses = self.effect(upkeep.each);
        super::sentences(&clauses)
    }

    /// Ward's whole ability (CR 702.21a): a cost of mana alone follows the keyword after a
    /// space, "Ward {4}", and any other cost after a dash, as a sentence, "Ward—Pay 2 life.".
    /// Oracle prints no reminder text for it.
    fn ward(&mut self, ability: &Ability) -> Option<String> {
        let cost = ability.ward_cost()?;
        Some(if cost.parts().is_empty() {
            format!("Ward {}", mana_text(cost.mana))
        } else {
            format!("Ward\u{2014}{}.", self.cost_text(&cost))
        })
    }

    /// "Annihilator 2", or with an amount "Ulamog has annihilator X, where X is the number of
    /// +1/+1 counters on it."
    fn annihilator_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        if let Some(n) = ability.annihilator_count() {
            return Some(annihilator(n, reminder));
        }
        let x = ability.annihilator_amount()?;
        let before = std::mem::replace(&mut self.this_is_it, true);
        let x = self.amount(x);
        self.this_is_it = before;
        let this = capitalized(&self.this);
        Some(format!("{this} has annihilator X, where X is {x}."))
    }
}

/// Annihilator's whole ability (CR 702.86a), "Annihilator 2", with Oracle's reminder text.
fn annihilator(n: u8, reminder: bool) -> String {
    if reminder {
        let permanents = crate::render::words::counted(n, "permanent", "permanents");
        format!(
            "Annihilator {n} (Whenever this creature attacks, defending player sacrifices \
             {permanents} of their choice.)"
        )
    } else {
        format!("Annihilator {n}")
    }
}

/// Umbra armor's whole ability (CR 702.89a), with Oracle's reminder text.
fn umbra_armor(reminder: bool) -> String {
    if reminder {
        "Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it \
         and destroy this Aura.)"
            .to_owned()
    } else {
        "Umbra armor".to_owned()
    }
}

/// Rebound's whole ability (CR 702.88a), with Oracle's reminder text.
fn rebound(reminder: bool) -> String {
    if reminder {
        "Rebound (If you cast this spell from your hand, exile it as it resolves. At the \
         beginning of your next upkeep, you may cast this card from exile without paying its \
         mana cost.)"
            .to_owned()
    } else {
        "Rebound".to_owned()
    }
}

/// Cascade's, prowess's or extort's whole ability (CR 702.85a, CR 702.108a, CR 702.101a),
/// each triggered by a cast.
fn cast_keyword(ability: &Ability) -> Option<String> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    let trigger = ability.trigger()?;
    if std::ptr::eq(effect, &raw const crate::ability::CASCADE)
        && trigger.is_this(TriggerEvent::Casts)
    {
        return Some("Cascade".to_owned());
    }
    if std::ptr::eq(effect, &raw const crate::ability::PROWESS_BONUS)
        && trigger.event == TriggerEvent::Casts
    {
        return Some("Prowess".to_owned());
    }
    if ability.is_extort() && trigger.event == TriggerEvent::Casts {
        return Some("Extort".to_owned());
    }
    if ability.is_demonstrate() {
        return Some("Demonstrate".to_owned());
    }
    None
}

/// A keyword that gives the game or a player a state of its own: daybound and nightbound (day
/// and night), and start your engines! (a player's speed).
fn game_keyword(ability: &Ability, reminder: bool) -> Option<String> {
    day_night(ability, reminder).or_else(|| start_your_engines(ability, reminder))
}

/// Daybound's or nightbound's whole ability (CR 702.145b, CR 702.145e), with Oracle's
/// reminder text.
fn day_night(ability: &Ability, reminder: bool) -> Option<String> {
    let daybound = ability.is_daybound();
    if !daybound && !ability.is_nightbound() {
        return None;
    }
    Some(match (daybound, reminder) {
        (true, true) => "Daybound (If a player casts no spells during their own turn, it \
                         becomes night next turn.)"
            .to_owned(),
        (false, true) => "Nightbound (If a player casts at least two spells during their own \
                          turn, it becomes day next turn.)"
            .to_owned(),
        (true, false) => "Daybound".to_owned(),
        (false, false) => "Nightbound".to_owned(),
    })
}

/// Toxic's whole ability (CR 702.164a), "Toxic 1", with Oracle's reminder text.
fn toxic(n: u8, reminder: bool) -> String {
    if reminder {
        let counters = crate::render::words::counted(n, "poison counter", "poison counters");
        format!("Toxic {n} (Players dealt combat damage by this creature also get {counters}.)")
    } else {
        format!("Toxic {n}")
    }
}

/// Start your engines! (CR 702.179a), with Oracle's reminder text.
fn start_your_engines(ability: &Ability, reminder: bool) -> Option<String> {
    if !ability.is_start_your_engines() {
        return None;
    }
    Some(if reminder {
        "Start your engines! (If you have no speed, it starts at 1. It increases once on each of \
         your turns when an opponent loses life. Max speed is 4.)"
            .to_owned()
    } else {
        "Start your engines!".to_owned()
    })
}

/// Storm's whole ability (CR 702.40a), or gravestorm's (CR 702.69a).
fn storm_line(ability: &Ability) -> Option<String> {
    if ability.is_gravestorm() {
        return Some("Gravestorm".to_owned());
    }
    if let Behavior::Data(Effect::CopySpell {
        spells: Objects::This,
        count: Amount::SpellsCastBefore,
        except: None,
        new_targets: true,
        controller: crate::Players::You,
    }) = ability.body()
        && ability
            .trigger()
            .is_some_and(|trigger| trigger.is_this(TriggerEvent::Casts))
    {
        return Some("Storm".to_owned());
    }
    None
}
