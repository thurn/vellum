//! The templates of a rule change to what spells cost, and of the alternative costs one gives.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::paid::cost_name;
use super::super::words::{list, number};
use crate::CostPart;
use crate::continuous::{Governed, RuleChange, SpellCost, When};
use crate::effect::{Amount, Effect, Players};
use crate::filter::Filter;

pub(in crate::render) mod affinity;
mod less;

impl Ctx {
    /// Renders a cost change with the affected spells as the subject.
    #[allow(clippy::too_many_lines, reason = "one arm per cost change")]
    pub(super) fn spell_cost_change(
        &mut self,
        spells: Filter,
        change: SpellCost,
        nth: Option<u8>,
        players: Players,
        who: &str,
    ) -> String {
        if matches!(
            change,
            SpellCost::MoreBy(&Amount::Tally(
                Players::You,
                crate::Tally::SpellsCast,
                crate::Span::ThisTurn,
            ))
        ) && spells == Filter::Any
            && players == Players::EachPlayer
        {
            return "each spell a player casts costs {1} more to cast for each other spell that player has cast this turn".to_owned();
        }
        let cast = match players {
            Players::EachPlayer => String::new(),
            Players::You => "you cast".to_owned(),
            Players::EachOpponent => "your opponents cast".to_owned(),
            Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::Who(..)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::EachOther(_) => format!("{who} casts"),
        };
        let mut noun = if spells == Filter::Chosen(crate::ChosenKind::CardName) {
            let mut noun = self.noun(Filter::Any, Kind::Spell);
            noun.prepend_suffix("with the chosen name".to_owned());
            noun
        } else if spells == Filter::Chosen(crate::ChosenKind::CardType) {
            let mut noun = self.noun(Filter::Any, Kind::Spell);
            noun.prepend_suffix("of the chosen type".to_owned());
            noun
        } else if spells == Filter::Not(&Filter::OwnedByController) && players == Players::You {
            let mut noun = self.noun(Filter::Any, Kind::Spell);
            noun.suffix("but don't own".to_owned());
            noun
        } else {
            self.noun(spells, Kind::Spell)
        };
        // "Spells you cast from your graveyard": the zone follows the caster.
        let from = self.cast_from(spells, players);
        let cast = [cast, from];
        let cast: Vec<&str> = (cast.iter().map(String::as_str))
            .filter(|part| !part.is_empty())
            .collect();
        let cast = cast.join(" ");
        if nth.is_some()
            || change.is_of_the_next_spell()
            || names_a_keyword(spells)
            || spells == Filter::Chosen(crate::ChosenKind::CreatureType)
        {
            // In "creature spells with flying you cast" and "spells of the chosen type you cast",
            // the caster follows the description of the spell.
            noun.suffix(cast.clone());
        } else if !cast.is_empty() {
            noun.prepend_suffix(cast.clone());
        }
        if let Some(nth) = nth {
            return self.nth_spell_cost_change(nth, &noun.singular(Kind::Spell), change);
        }
        if change == SpellCost::NextUndaunted {
            return format!(
                "the next {} this turn has undaunted",
                noun.singular(Kind::Spell)
            );
        }
        if let SpellCost::NextLessBy(amount) = change {
            return self.next_spell_costs_less(&noun.singular(Kind::Spell), *amount);
        }
        // "The next noncreature spell you cast this turn has affinity for artifacts."
        if let SpellCost::NextAffinity(permanents) = change {
            let spell = noun.singular(Kind::Spell);
            let quality = self.affinity_quality(*permanents);
            return format!("the next {spell} this turn has affinity for {quality}");
        }
        // "Each creature spell you cast costs {1} less to cast if it has mutate."
        if let (Filter::All(&[kind, Filter::HasMutate]), SpellCost::Less(n)) = (spells, change) {
            let mut noun = self.noun(kind, Kind::Spell);
            noun.prepend_suffix(cast);
            let spell = noun.singular(Kind::Spell);
            return format!("each {spell} costs {{{n}}} less to cast if it has mutate");
        }
        // "Each creature spell you cast with toughness greater than its power costs {1} less to
        // cast": each is compared with its own power.
        if let SpellCost::Less(n) = change
            && spells.compares_with_own_power()
        {
            let spell = noun.singular(Kind::Spell);
            return format!("each {spell} costs {{{n}}} less to cast");
        }
        // "Your commander costs {1} less to cast for each time it's been cast".
        if let SpellCost::LessByItsOwn(amount) = change {
            let spell = if spells == Filter::YOUR_COMMANDER_CARD {
                "your commander".to_owned()
            } else {
                format!("each {}", noun.singular(Kind::Spell))
            };
            return format!("{spell} costs {}", self.less_by(*amount, "cast"));
        }
        let plural = self.kinds_of_spells(&spells, &noun.every(Kind::Spell, true));
        match change {
            SpellCost::More(n) => {
                format!("{plural} cost {{{n}}} more to cast")
            }
            SpellCost::MoreOffTurn(n) => {
                let spell = noun.singular(Kind::Spell);
                format!(
                    "each {spell} costs {{{n}}} more to cast except during its controller's turn"
                )
            }
            SpellCost::MoreForKind(kind, n)
                if players == Players::EachOpponent && spells == Filter::Any =>
            {
                format!(
                    "{} costs your opponents pay cost {{{n}}} more",
                    cost_name(kind)
                )
            }
            SpellCost::MoreForKind(kind, n) => {
                format!(
                    "{plural} cost {{{n}}} more to cast if you pay their {} costs",
                    cost_name(kind)
                )
            }
            SpellCost::LessForKind(kind, n) if players == Players::You && spells == Filter::Any => {
                format!("{} costs you pay cost {{{n}}} less", cost_name(kind))
            }
            SpellCost::LessForKind(kind, n) => {
                format!(
                    "{plural} cost {{{n}}} less to cast if you pay their {} costs",
                    cost_name(kind)
                )
            }
            SpellCost::LessForBuyback(n) if spells == Filter::Any => match players {
                Players::You => format!("buyback costs you pay cost {{{n}}} less"),
                _ => format!("buyback costs cost {{{n}}} less"),
            },
            SpellCost::LessForBuyback(n) => {
                format!("buyback costs of {plural} cost {{{n}}} less")
            }
            SpellCost::Less(n) => {
                format!("{plural} cost {{{n}}} less to cast")
            }
            SpellCost::MoreBy(amount) => {
                let amount = self.amount(*amount);
                format!("{plural} cost {{X}} more to cast, where X is {amount}")
            }
            SpellCost::LessBy(amount) | SpellCost::NextLessBy(amount) => {
                let less = self.less_by(*amount, "cast");
                format!("{plural} cost {less}")
            }
            // "Blitz costs you pay cost {1} less for each time you've cast your commander".
            SpellCost::LessByForKind(kind, amount)
                if players == Players::You && spells == Filter::Any =>
            {
                let less = self.less_by(*amount, "cast").replacen(" to cast", "", 1);
                format!("{} costs you pay cost {less}", cost_name(kind))
            }
            SpellCost::LessByForKind(kind, amount) => {
                let paying = format!("cast if you pay their {} costs", cost_name(kind));
                let less = self.less_by(*amount, &paying);
                format!("{plural} cost {less}")
            }
            SpellCost::NextAffinity(_) | SpellCost::LessByItsOwn(_) => {
                unreachable!("said above")
            }
            SpellCost::LessMana(mana) => format!(
                "{plural} cost {} less to cast",
                super::super::words::mana_text(*mana)
            ),
            SpellCost::LessColoredMana(mana) => {
                format!("{plural} cost {}", less_colored(mana))
            }
            SpellCost::MoreColoredMana(mana) => format!(
                "{plural} cost {} more to cast",
                super::super::words::mana_text(*mana)
            ),
            SpellCost::LessManaForEach((mana, amount)) => {
                let less = self.less_mana_for_each(mana, *amount);
                format!("{plural} cost {less}")
            }
            SpellCost::LessPerSharedCardType(objects) => {
                format!(
                    "{plural} cost {}",
                    self.less_per_type(*objects, "they share")
                )
            }
            SpellCost::LessPerChosenColor => format!(
                "each {} costs {{1}} less to cast for each of the chosen colors it is",
                noun.singular(Kind::Spell)
            ),
            SpellCost::LessPerSameNameInGraveyard { whose } => {
                format!("{plural} cost {}", less_per_same_name(whose))
            }
            SpellCost::NextUndaunted => format!("{plural} have undaunted"),
            SpellCost::AtLeast(n) => {
                let n = number(n);
                format!(
                    "each {} that would cost less than {n} mana to cast costs \
                     {n} mana to cast",
                    noun.singular(Kind::Spell)
                )
            }
            SpellCost::PartPerSymbol(part, color) => {
                let part =
                    super::super::words::capitalized(&self.cost_part(*part).unwrap_or_default());
                let color = crate::naming::mana_color(color);
                format!(
                    "{plural} cost an additional \"{part}\" to cast for each {color} mana symbol in their mana costs"
                )
            }
            SpellCost::PerExtraTarget(_) => unreachable!("the load check keeps it on the spell"),
            SpellCost::Life(n) => format!("{plural} cost an additional {n} life to cast"),
            SpellCost::LessPerTarget(n) => {
                format!("{plural} cost {{{n}}} less to cast for each target")
            }
            SpellCost::LessPerCreatureTarget(n) => {
                let singular = self.kinds_of_spells(&spells, &noun.singular(Kind::Spell));
                format!("each {singular} costs {{{n}}} less to cast for each creature it targets")
            }
            SpellCost::MorePerTarget(n) => {
                format!("{plural} cost {{{n}}} more to cast for each target")
            }
            SpellCost::LessIfTargetController { .. } | SpellCost::LifePerTarget(_) => {
                unreachable!("the load check keeps it on the spell")
            }
        }
    }

    /// `plural`, the spells whose cost changes, with both kinds counted in as Oracle text says
    /// them: "Kithkin spells and Soldier spells", "instant and sorcery spells".
    fn kinds_of_spells(&mut self, spells: &Filter, plural: &str) -> String {
        let named = |f: &Filter| matches!(f, Filter::SubtypeWord(_) | Filter::ColorWords(_));
        let parts = if let Filter::All(parts) = spells {
            parts
        } else {
            std::slice::from_ref(spells)
        };
        let pair = parts.iter().find_map(|part| {
            if let Filter::AnyOf([a, b]) = part
                && named(a)
                && named(b)
            {
                Some((*a, *b))
            } else {
                None
            }
        });
        if let Some((a, b)) = pair {
            let a = self.noun(a, Kind::Spell).plural(Kind::Spell);
            let b = self.noun(b, Kind::Spell).plural(Kind::Spell);
            if let (Some(first), Some(second)) =
                (a.strip_suffix(" spells"), b.strip_suffix(" spells"))
            {
                let each = format!("{a} and {b}");
                return plural
                    .replacen(&format!("{first} or {second} spells"), &each, 1)
                    .replacen(&format!("{first} and {second} spells"), &each, 1);
            }
        }
        plural.replacen("instant or sorcery", "instant and sorcery", 1)
    }

    /// "The next instant or sorcery spell you cast this turn costs {X} less to cast, where X is this
    /// creature's power as this ability resolves": an amount is read once, as the effect begins (see
    /// CR 608.2h). `spell` is its singular noun.
    fn next_spell_costs_less(&mut self, spell: &str, amount: Amount) -> String {
        if let Amount::Fixed(n) = amount {
            return format!("the next {spell} this turn costs {{{n}}} less to cast");
        }
        let less = self.less_by(amount, "cast");
        // What a scry looked at was counted before the ability resolves.
        let settled = if less.contains("where X is") && amount != Amount::Carried {
            " as this ability resolves"
        } else {
            ""
        };
        format!("the next {spell} this turn costs {less}{settled}")
    }

    /// "The next artifact creature spell and the next Spacecraft spell you cast this turn have
    /// undaunted": two instructions in a row that each give the next spell of a kind undaunted.
    pub(in crate::render) fn both_undaunted(
        &mut self,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let spells = |effect: &Effect| {
            if let Effect::ChangeRule {
                rule:
                    RuleChange {
                        players: Players::You,
                        what:
                            Governed::SpellCosts {
                                spells,
                                change: SpellCost::NextUndaunted,
                                nth: None,
                            },
                        ..
                    },
                duration: crate::Duration::EndOfTurn,
            } = *effect
            {
                Some(*spells)
            } else {
                None
            }
        };
        let (first, second) = (spells(effect)?, spells(next)?);
        let first = self.noun(first, Kind::Spell).singular(Kind::Spell);
        let second = self.noun(second, Kind::Spell).singular(Kind::Spell);
        Some(format!(
            "the next {first} and the next {second} you cast this turn have undaunted"
        ))
    }

    /// "{1} less to cast for each card type they share with cards exiled with this creature":
    /// `shares` names the spells and says "share".
    fn less_per_type(&mut self, objects: crate::Objects, shares: &str) -> String {
        let with = self.objects(objects);
        let with = with.strip_prefix("the ").unwrap_or(&with);
        format!("{{1}} less to cast for each card type {shares} with {with}")
    }

    /// "The first non-Lemur creature spell with flying you cast each turn costs {1} less to
    /// cast": one spell, whichever way its cost changes. `spell` is its singular noun.
    fn nth_spell_cost_change(&mut self, nth: u8, spell: &str, change: SpellCost) -> String {
        let one = format!(
            "the {} {spell} each turn costs",
            super::super::words::ordinal(nth)
        );
        match change {
            SpellCost::More(n) => format!("{one} {{{n}}} more to cast"),
            SpellCost::MoreOffTurn(n) => {
                format!("{one} {{{n}}} more to cast except during its controller's turn")
            }
            SpellCost::MoreForKind(kind, n) => format!(
                "{one} {{{n}}} more to cast if you pay its {} cost",
                cost_name(kind)
            ),
            SpellCost::LessForKind(kind, n) => format!(
                "{one} {{{n}}} less to cast if you pay its {} cost",
                cost_name(kind)
            ),
            SpellCost::LessForBuyback(n) => {
                format!("{one} {{{n}}} less to cast if you pay its buyback cost")
            }
            SpellCost::Less(n) => format!("{one} {{{n}}} less to cast"),
            SpellCost::MoreBy(amount) => {
                let amount = self.amount(*amount);
                format!("{one} {{X}} more to cast, where X is {amount}")
            }
            SpellCost::NextUndaunted => {
                format!(
                    "the {} {spell} each turn has undaunted",
                    super::super::words::ordinal(nth)
                )
            }
            SpellCost::LessBy(amount)
            | SpellCost::NextLessBy(amount)
            | SpellCost::LessByItsOwn(amount) => {
                format!("{one} {}", self.less_by(*amount, "cast"))
            }
            SpellCost::LessByForKind(kind, amount) => {
                let paying = format!("cast if you pay its {} cost", cost_name(kind));
                format!("{one} {}", self.less_by(*amount, &paying))
            }
            SpellCost::NextAffinity(permanents) => {
                format!("{one} affinity for {}", self.affinity_quality(*permanents))
            }
            SpellCost::LessMana(mana) => format!(
                "{one} {} less to cast",
                super::super::words::mana_text(*mana)
            ),
            SpellCost::LessColoredMana(mana) => format!("{one} {}", less_colored(mana)),
            SpellCost::MoreColoredMana(mana) => format!(
                "{one} {} more to cast",
                super::super::words::mana_text(*mana)
            ),
            SpellCost::LessManaForEach((mana, amount)) => {
                format!("{one} {}", self.less_mana_for_each(mana, *amount))
            }
            SpellCost::LessPerChosenColor => {
                format!("{one} {{1}} less to cast for each of the chosen colors it is")
            }
            SpellCost::LessPerSharedCardType(objects) => {
                format!("{one} {}", self.less_per_type(*objects, "it shares"))
            }
            SpellCost::LessPerSameNameInGraveyard { whose } => {
                format!("{one} {}", less_per_same_name(whose))
            }
            SpellCost::AtLeast(n) => format!("{one} at least {} mana to cast", number(n)),
            SpellCost::PerExtraTarget(_)
            | SpellCost::PartPerSymbol(..)
            | SpellCost::LifePerTarget(_)
            | SpellCost::LessIfTargetController { .. } => {
                unreachable!("the load check keeps it on the spell")
            }
            SpellCost::Life(n) => format!("{one} an additional {n} life to cast"),
            SpellCost::LessPerTarget(_)
            | SpellCost::LessPerCreatureTarget(_)
            | SpellCost::MorePerTarget(_) => {
                unreachable!("the load check keeps it off the stack and off unlock costs")
            }
        }
    }

    /// "You may pay {X} rather than pay the mana cost for Samurai spells you cast, where X is
    /// that spell's mana value".
    pub(super) fn pay_mana_value_instead(&mut self, spells: Filter, who: &str) -> String {
        let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
        format!(
            "{who} may pay {{X}} rather than pay the mana cost for {spells} {who} cast, where X \
             is that spell's mana value"
        )
    }

    /// An alternative cost a rule gives: "you may cast spells from your hand without paying
    /// their mana costs", or "you may pay {1} rather than pay the mana cost for creature
    /// spells you cast".
    #[allow(
        clippy::too_many_lines,
        reason = "one sentence per kind of alternative cost"
    )]
    pub(super) fn alternative_cost(&mut self, rule: &RuleChange, who: &str) -> String {
        let Governed::AlternativeCost {
            spells,
            from,
            cost,
            parts,
            nth,
            own_turn,
            once_each_turn,
        } = rule.what
        else {
            unreachable!("an alternative cost");
        };
        let players = rule.players;
        if let Some(nth) = nth {
            return self.nth_spell_free(nth, spells, players, own_turn, who);
        }
        let words = self.noun(spells, Kind::Spell);
        let noun = if once_each_turn {
            words.indefinite(Kind::Spell)
        } else {
            words.plural(Kind::Spell)
        };
        let place = match from {
            None => String::new(),
            Some(crate::Zone::Exile) => " from exile".to_owned(),
            Some(zone) => {
                let whose = self.possessive(players);
                let zone = match zone {
                    crate::Zone::Graveyard => "graveyard",
                    crate::Zone::Library => "library",
                    crate::Zone::Hand
                    | crate::Zone::Battlefield
                    | crate::Zone::Exile
                    | crate::Zone::Stack
                    | crate::Zone::Nowhere
                    | crate::Zone::Merged
                    | crate::Zone::Outside
                    | crate::Zone::Ante
                    | crate::Zone::Command => "hand",
                };
                format!(" from {whose} {zone}")
            }
        };
        if parts == [CostPart::discard(Filter::SharesColorWithThis)] {
            let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
            let discard = "discard a card that shares a color with that spell";
            return if players == Players::EachPlayer {
                format!(
                    "rather than pay the mana cost for {spell}{place}, its controller may {discard}"
                )
            } else {
                let caster = if players == Players::You {
                    "you"
                } else {
                    "they"
                };
                format!(
                    "{who} may {discard} rather than pay the mana cost for {spell} {caster} \
                     cast{place}"
                )
            };
        }
        if let &[CostPart::PayCounters(kind, count)] = parts {
            let price = super::super::counter_payment(kind, count);
            if rule.when == When::AsInstant {
                return format!(
                    "{who} may cast {noun}{place} by paying {price} rather than paying their mana \
                     costs. If you cast a spell this way, you may cast it as though it had flash"
                );
            }
            let caster = if players == Players::You {
                "you"
            } else {
                "they"
            };
            return format!(
                "{who} may pay {price} rather than pay the mana cost for {noun} {caster} \
                 cast{place}"
            );
        }
        if let Some(cost) = cost {
            let caster = if players == Players::You {
                "you"
            } else {
                "they"
            };
            let price = super::super::words::mana_text(cost);
            let once = if once_each_turn {
                "once each turn, "
            } else {
                ""
            };
            return format!(
                "{once}{who} may pay {price} rather than pay the mana cost for {noun} {caster} \
                 cast{place}"
            );
        }
        let timing = if rule.when == When::AsInstant {
            " and as though they had flash"
        } else {
            ""
        };
        let who = if rule.when == When::AsInstant && players == Players::EachPlayer {
            "any player"
        } else {
            who
        };
        format!("{who} may cast {noun}{place} without paying their mana costs{timing}")
    }

    /// "Once during each of your turns, you may cast a spell from your hand or the top of your
    /// library without paying its mana cost".
    pub(super) fn free_once_each_turn(&mut self, spells: Filter, from: crate::ZoneSet) -> String {
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        let places: Vec<String> = [
            (crate::Zone::Hand, "your hand"),
            (crate::Zone::Library, "the top of your library"),
            (crate::Zone::Exile, "exile"),
        ]
        .into_iter()
        .filter(|&(zone, _)| from.contains(zone))
        .map(|(_, words)| words.to_owned())
        .collect();
        format!(
            "once during each of your turns, you may cast {spell} from {} without paying its mana \
             cost",
            list(&places, "or")
        )
    }

    /// "You may collect evidence 10 rather than pay the mana cost for spells you cast".
    pub(super) fn evidence_instead(
        &mut self,
        players: Players,
        spells: Filter,
        evidence: u8,
        who: &str,
    ) -> String {
        let noun = self.noun(spells, Kind::Spell).plural(Kind::Spell);
        let caster = if players == Players::You {
            "you"
        } else {
            "they"
        };
        format!(
            "{who} may collect evidence {evidence} rather than pay the mana cost for {noun} \
             {caster} cast"
        )
    }

    /// "The first spell each player casts during each of their turns may be cast without paying its
    /// mana cost".
    fn nth_spell_free(
        &mut self,
        nth: u8,
        spells: Filter,
        players: Players,
        own_turn: bool,
        who: &str,
    ) -> String {
        let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
        let nth = super::super::words::ordinal(nth);
        let (casts, their) = if players == Players::You {
            ("cast", "your")
        } else {
            ("casts", "their")
        };
        let when = if own_turn {
            format!("during each of {their} turns")
        } else {
            "each turn".to_owned()
        };
        format!("the {nth} {spell} {who} {casts} {when} may be cast without paying its mana cost")
    }

    /// What a spell's own static ability makes it cost: "this spell costs {1} less to cast for
    /// each creature on the battlefield".
    ///
    /// `spells` asks what the spell itself targets, if anything ([`Filter::Targets`]): "this
    /// spell costs {1} less to cast if it targets a creature with flying".
    pub(in crate::render) fn own_spell_cost(
        &mut self,
        spells: Filter,
        change: SpellCost,
    ) -> String {
        let cost = self.own_spell_cost_change(change);
        if let Filter::Targets { what, only } = spells {
            let targeted = self.targeted_by_spell(*what, only);
            // "A creature whose controller has eight or more cards in their graveyard".
            let whose = (change.target_controller_condition())
                .map_or_else(String::new, |&c| format!(" {}", self.whose_controller(c)));
            format!("{cost} if it targets {targeted}{whose}")
        } else {
            cost
        }
    }

    fn own_spell_cost_change(&mut self, change: SpellCost) -> String {
        match change {
            SpellCost::More(n) => format!("this spell costs {{{n}}} more to cast"),
            SpellCost::MoreOffTurn(n) => {
                format!("this spell costs {{{n}}} more to cast except during your turn")
            }
            SpellCost::MoreForKind(kind, n) => format!(
                "this spell costs {{{n}}} more to cast if you pay its {} cost",
                cost_name(kind)
            ),
            SpellCost::LessForKind(kind, n) => format!(
                "this spell costs {{{n}}} less to cast if you pay its {} cost",
                cost_name(kind)
            ),
            SpellCost::LessForBuyback(n) => {
                format!("this spell's buyback cost costs {{{n}}} less")
            }
            SpellCost::Less(n) | SpellCost::LessIfTargetController { amount: n, .. } => {
                format!("this spell costs {{{n}}} less to cast")
            }
            SpellCost::MoreBy(amount) => {
                let amount = self.amount(*amount);
                format!("this spell costs {{X}} more to cast, where X is {amount}")
            }
            // "This effect can't reduce the amount of mana this spell costs by more than {5}."
            SpellCost::LessBy(&Amount::AtMost(most, amount)) => format!(
                "this spell costs {}. This effect can't reduce the amount of mana this spell \
                 costs by more than {{{most}}}",
                self.less_by(*amount, "cast")
            ),
            // A spell's own reduction by life gained is said "for each 1 life", unless its ability
            // says "where X is", as reductions of other spells do (Ezzaroot Channeler).
            SpellCost::LessBy(&Amount::Tally(
                Players::You,
                crate::Tally::LifeGained,
                crate::Span::ThisTurn,
            )) if !self.where_x => {
                "this spell costs {1} less to cast for each 1 life you gained this turn".to_owned()
            }
            SpellCost::LessBy(amount)
            | SpellCost::NextLessBy(amount)
            | SpellCost::LessByItsOwn(amount) => {
                format!("this spell costs {}", self.less_by(*amount, "cast"))
            }
            // Said after the line of the cost it reduces (`render::card::reduction`).
            SpellCost::LessByForKind(_, amount) => {
                format!(
                    "this spell costs {}",
                    self.less_by(*amount, "cast this way")
                )
            }
            SpellCost::NextAffinity(permanents) => {
                format!(
                    "this spell has affinity for {}",
                    self.affinity_quality(*permanents)
                )
            }
            SpellCost::LessMana(mana) => format!(
                "this spell costs {} less to cast",
                super::super::words::mana_text(*mana)
            ),
            SpellCost::LessColoredMana(mana) => {
                format!("this spell costs {}", less_colored(mana))
            }
            SpellCost::MoreColoredMana(mana) => format!(
                "this spell costs {} more to cast",
                super::super::words::mana_text(*mana)
            ),
            SpellCost::LessManaForEach((mana, amount)) => {
                format!(
                    "this spell costs {}",
                    self.less_mana_for_each(mana, *amount)
                )
            }
            SpellCost::LessPerChosenColor => {
                "this spell costs {1} less to cast for each of the chosen colors it is".to_owned()
            }
            SpellCost::LessPerSharedCardType(objects) => format!(
                "this spell costs {}",
                self.less_per_type(*objects, "it shares")
            ),
            SpellCost::NextUndaunted => "this spell has undaunted".to_owned(),
            SpellCost::AtLeast(n) => {
                let n = number(n);
                format!("this spell costs at least {n} mana to cast")
            }
            SpellCost::PartPerSymbol(..) => unreachable!("the load check keeps it off the stack"),
            SpellCost::PerExtraTarget(cost) => format!(
                "this spell costs {} more to cast for each target beyond the first",
                super::super::words::mana_text(*cost)
            ),
            SpellCost::Life(n) => format!("this spell costs an additional {n} life to cast"),
            SpellCost::LifePerTarget(n) => {
                format!("this spell costs {n} life more to cast for each target")
            }
            SpellCost::LessPerSameNameInGraveyard { whose } => {
                format!("this spell costs {}", less_per_same_name(whose))
            }
            SpellCost::LessPerTarget(_)
            | SpellCost::LessPerCreatureTarget(_)
            | SpellCost::MorePerTarget(_) => {
                unreachable!("the load check keeps it off the stack and off unlock costs")
            }
        }
    }
}

/// "{R}{G} less to cast. This effect reduces only the amount of colored mana you pay"
/// ([`SpellCost::LessColoredMana`]).
fn less_colored(mana: &crate::mana::ManaCost) -> String {
    format!(
        "{} less to cast. This effect reduces only the amount of colored mana you pay",
        super::super::words::mana_text(*mana)
    )
}

/// Whether the filter asks for a keyword, which is said with the noun: "spells with flying".
fn names_a_keyword(filter: Filter) -> bool {
    match filter {
        Filter::Keywords(_) => true,
        Filter::All(parts) => parts.iter().any(|&part| names_a_keyword(part)),
        _ => false,
    }
}

/// "{1} less to cast for each card with the same name as that spell in your graveyard".
fn less_per_same_name(whose: Players) -> String {
    let graveyard = match whose {
        Players::You => "your graveyard",
        _ => "their graveyard",
    };
    format!("{{1}} less to cast for each card with the same name as that spell in {graveyard}")
}
