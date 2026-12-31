//! The words of the limits a rule sets: on spells cast, permanents untapped, steps taken, cards in
//! hand and what some costs come to.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{mana_text, number};
use crate::CounterKind;
use crate::continuous::{Governed, HandSize, RuleChange, SpellCost};
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::mana::ManaCost;

impl Ctx {
    /// "[Players] can't cast more than one spell each turn".
    pub(super) fn spell_cap(&mut self, who: &str, spells: Filter, limit: u8) -> String {
        let noun = self.noun(spells, Kind::Spell);
        let name = if limit == 1 {
            noun.singular(Kind::Spell)
        } else {
            noun.plural(Kind::Spell)
        };
        format!(
            "{who} can't cast more than {} {name} each turn",
            number(limit)
        )
    }

    /// Whether the face is an Aura with "enchant creature you control".
    fn enchants_your_creature(&self) -> bool {
        let yours = crate::target::TargetSpec::permanent(crate::phrases::creature_you_control());
        self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| {
                ability.kind() == crate::AbilityKind::Spell && ability.targets() == [yours]
            })
        })
    }

    /// "[Objects] don't untap during their controllers' untap steps".
    pub(super) fn stays_tapped(&mut self, what: Governed, objects: Objects) -> String {
        // "Islands don't untap during their controllers' untap steps."
        if let Some(group) = what.group() {
            // "Each permanent with an hourglass counter on it doesn't untap during its controller's
            // untap step."
            if self.says_each() {
                let kind = Kind::Permanent;
                let permanent = self.noun(group.filter, kind).singular(kind);
                return format!(
                    "each {permanent} doesn't untap during its controller's untap step"
                );
            }
            let permanents = self.banned_creatures(objects);
            return format!("{permanents} don't untap during their controllers' untap steps");
        }
        // An Aura may be on another player's permanent, "this creature" is always yours. One
        // that can only enchant your creature leaves it when control changes (CR 704.5m).
        let whose = if objects == Objects::AttachedTo && !self.enchants_your_creature() {
            "its controller's"
        } else {
            "your"
        };
        format!(
            "{} doesn't untap during {whose} untap step",
            self.objects(objects)
        )
    }

    /// "Players can't untap more than one nonbasic land during their untap steps."
    pub(super) fn untap_at_most(
        &mut self,
        players: Players,
        who: String,
        permanents: Filter,
        limit: u8,
    ) -> String {
        let noun = self.noun(permanents, Kind::Permanent);
        let name = if limit == 1 {
            noun.singular(Kind::Permanent)
        } else {
            noun.plural(Kind::Permanent)
        };
        let (who, during) = match players {
            Players::EachPlayer => ("players".to_owned(), "their untap steps"),
            Players::EachOpponent => ("your opponents".to_owned(), "their untap steps"),
            Players::You => (who, "your untap step"),
            _ => (who, "their untap steps"),
        };
        format!(
            "{who} can't untap more than {} {name} during {during}",
            number(limit)
        )
    }

    /// "Skip your draw step."
    pub(super) fn skipped(&mut self, rule: &RuleChange, who: &str) -> String {
        let step = super::super::words::skipped_noun(rule.what);
        if rule.players == Players::EachPlayer {
            return format!("players skip their {step}s");
        }
        let whose = self.possessive(rule.players);
        let verb = if rule.players == Players::You {
            "skip"
        } else {
            "skips"
        };
        // "Skip your draw step." is an instruction to you, with no subject.
        if rule.players == Players::You {
            return format!("skip your {step}");
        }
        format!("{who} {verb} {whose} {step}s")
    }

    /// "Your maximum hand size is reduced by four."
    pub(super) fn hand_size(&mut self, players: Players, size: HandSize) -> String {
        let whose = self.possessive(players);
        let change = match size {
            HandSize::Set(n) => number(n),
            HandSize::Plus(n) => {
                let verb = if n < 0 { "reduced" } else { "increased" };
                format!("{verb} by {}", number(n.unsigned_abs()))
            }
            HandSize::SetTo(&amount) => format!("equal to {}", self.amount(amount)),
            HandSize::SevenMinus(&amount) => {
                format!("equal to seven minus {}", self.amount(amount))
            }
        };
        format!("{whose} maximum hand size is {change}")
    }

    /// "You may play an additional land on each of your turns."
    pub(super) fn extra_lands(&mut self, players: Players, who: &str, n: u8) -> String {
        let lands = if n == u8::MAX {
            "any number of lands".to_owned()
        } else if n == 1 {
            "an additional land".to_owned()
        } else {
            format!("{} additional lands", number(n))
        };
        let whose = self.possessive(players);
        format!("{who} may play {lands} on each of {whose} turns")
    }

    /// "If you would pay life while your library has at least that many cards in it, exile that
    /// many cards from the top of your library instead."
    pub(super) fn life_from_library(&mut self, players: Players, who: &str) -> String {
        let whose = self.possessive(players);
        format!(
            "if {who} would pay life while {whose} library has at least that many cards \
                     in it, exile that many cards from the top of {whose} library instead"
        )
    }

    /// "As an additional cost to cast creature spells, you may pay any amount of mana."
    pub(super) fn pays_more_for_counters(
        &mut self,
        spells: Filter,
        counter: CounterKind,
    ) -> String {
        let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
        let kind = counter.name();
        format!(
            "as an additional cost to cast {spells}, you may pay any amount of mana. \
                     If you do, that permanent enters with that many additional {kind} counters \
                     on it"
        )
    }

    /// "Each instant and sorcery spell you cast has replicate."
    pub(super) fn granted_replicate_at_mana_cost(&mut self, spells: Filter) -> String {
        let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
        format!(
            "each {spell} you cast has replicate. The replicate cost is equal to its \
                     mana cost"
        )
    }

    /// "creature spells you cast have sticker kicker {1}"
    /// ([`crate::Governed::GrantStickerKicker`]).
    pub(super) fn granted_sticker_kicker(
        &mut self,
        spells: Filter,
        cost: crate::ManaCost,
    ) -> String {
        let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
        let cost = super::super::words::mana_text(cost);
        format!("{spells} you cast have sticker kicker {cost}")
    }

    /// "creature spells you cast gain offspring {2} as you cast them"
    /// ([`crate::Governed::GrantOffspring`]).
    pub(super) fn granted_offspring(&mut self, spells: Filter, cost: crate::ManaCost) -> String {
        let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
        let cost = super::super::words::mana_text(cost);
        format!("{spells} you cast gain offspring {cost} as you cast them")
    }
}

/// "Unlock costs you pay cost {1} less."
pub(super) fn unlock_costs(players: Players, who: &str, change: SpellCost) -> String {
    let pay = if players == Players::You {
        "pay"
    } else {
        "pays"
    };
    let change = if let SpellCost::Less(n) = change {
        format!("{{{n}}} less")
    } else if let SpellCost::More(n) = change {
        format!("{{{n}}} more")
    } else {
        unreachable!("the check accepts a fixed change")
    };
    format!("Unlock costs {who} {pay} cost {change}")
}

/// "All morph costs cost {2} more."
pub(super) fn morph_cost(players: Players, who: &str, cost: ManaCost) -> String {
    if players == Players::EachPlayer {
        return format!("All morph costs cost {} more", mana_text(cost));
    }
    let pay = if players == Players::You {
        "pay"
    } else {
        "pays"
    };
    format!("Morph costs {who} {pay} cost {} more", mana_text(cost))
}
