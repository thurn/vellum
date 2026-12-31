//! What a filter that compares names says it compares with: "that card", "another permanent you
//! control", "a token you control".

use super::Kind;
use crate::CastNumber;
use crate::characteristics::Types;
use crate::effect::{Objects, Players};
use crate::filter::{Filter, SharedQuality, Stat};
use crate::ids::Zone;
use crate::render::Ctx;
use crate::render::conditions::without_you;
use crate::render::words::with_article;
use crate::render::words::{list, number, ordinal};
use crate::target::TargetKind;

impl Ctx {
    /// The object a name is compared with ([`Filter::SameNameAs`]): a target said before is
    /// "that card" in a graveyard, "that spell" on the stack and "that permanent" otherwise,
    /// as Surgical Extraction and Maelstrom Pulse word it.
    pub(in crate::render) fn same_name_as(&mut self, objects: Objects) -> String {
        // One of the others is enough: "the same name as another creature you control".
        if let Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = objects
        {
            return self.another_named(filter);
        }
        // "A legendary permanent you control", of which one is enough.
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
            && matches!(filter, Filter::All(parts) if parts.contains(&Filter::Whose(&Players::You)))
        {
            let kind = Kind::Permanent;
            return self.noun(filter, kind).indefinite(kind);
        }
        let Objects::Target(n) = objects else {
            // One name in common is enough: "the same name as a card exiled with this enchantment".
            // Where one card at most is exiled with it, that one is "the exiled card".
            if objects == Objects::ExiledWithThis && !self.exiles_one_card() {
                return format!("a card exiled with {}", self.this);
            }
            // "Their" is the player who casts the spell, the graveyard's owner.
            if let Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::ThatPlayer,
                filter: Filter::Any,
            } = objects
            {
                return "a card in their graveyard".to_owned();
            }
            // "For each tapped nonland permanent target opponent controls, search that player's
            // library for a card with the same name as that permanent."
            if objects == Objects::Each && self.each.as_ref().is_some_and(|e| e.reference == "it") {
                return "that permanent".to_owned();
            }
            return self.objects(objects);
        };
        if let Some(phrase) = self.target(n) {
            return phrase;
        }
        match self.targets.get(n.index()).map(|spec| spec.kind) {
            Some(TargetKind::GraveyardCard) => "that card",
            Some(TargetKind::Spell | TargetKind::SpellOrTriggeredAbility) => "that spell",
            Some(TargetKind::SpellOrAbility) => "that spell or ability",
            // "The same name as that creature", of a target that had to be one.
            _ => match self.targets.get(n.index()).map(|spec| spec.filter) {
                Some(Filter::Types(Types::CREATURE)) => "that creature",
                _ => "that permanent",
            },
        }
        .to_owned()
    }

    /// The clause after the noun of a filter about how a spell was cast, or about what a spell could
    /// target or an Aura enchant: "one or more other creatures that spell could target", "Aura
    /// cards that could enchant it", "target spell that's the second spell cast this turn".
    pub(super) fn which(&mut self, filter: Filter) -> String {
        if let Filter::CouldBeTargetedBy(&spell) = filter {
            self.objects(spell) + " could target"
        } else if let Filter::CouldEnchant(&hosts) = filter {
            format!("that could enchant {}", self.objects(hosts))
        } else if let Filter::EnchantableByAll(&auras) = filter {
            format!("that {} could enchant", self.objects(auras))
        } else if let Filter::SpellCastOrdinalThisTurn(number) = filter {
            format!("that's {}", nth_spell(number))
        } else if let Filter::PaidWithManaFrom(types) = filter {
            format!("that {} was spent to cast", mana_from(types))
        } else if filter == Filter::SameNameAsSpellCastThisTurn {
            "with the same name as a spell that was cast this turn".to_owned()
        } else if filter == Filter::LastCardDrawnThisTurn {
            "you drew last this turn".to_owned()
        } else if let Filter::Greatest(stat, _) = filter {
            // The noun says which permanents: "each creature with the greatest mana value".
            format!("with the greatest {}", stat_name(stat))
        } else if let Filter::Least(stat, ..) = filter {
            // Oracle text says "the lowest mana value" and "the least power".
            let least = if stat == Stat::ManaValue {
                "lowest"
            } else {
                "least"
            };
            format!("with the {least} {}", stat_name(stat))
        } else {
            "that was cast".to_owned()
        }
    }

    /// The permanent a [`Filter::SharesNameWithAnother`] compares names with: "another permanent
    /// you control", and "a token you control" of tokens, which The Apprentice's Folly's nontoken
    /// creature is never one of.
    pub(super) fn another_named(&mut self, other: Filter) -> String {
        let kind = Kind::Permanent;
        let tokens = other == Filter::Token
            || matches!(other, Filter::All(parts) if parts.contains(&Filter::Token));
        let noun = self.noun(other, kind);
        if tokens {
            noun.indefinite(kind)
        } else {
            format!("another {}", noun.singular(kind))
        }
    }

    /// The source of an ability ([`Filter::TargetedByAbilityOf`]): "another creature named
    /// Wolves", where one part says "other" of the object the text is on.
    pub(in crate::render) fn ability_source(&mut self, source: Filter) -> String {
        const OTHER: Filter = Filter::Not(&Filter::OneOf(&Objects::This));
        let kind = Kind::Permanent;
        let Filter::All(parts) = source else {
            return with_article(&self.noun(source, kind).singular(kind));
        };
        let mut noun = self.noun(Filter::Any, kind);
        for &part in parts.iter().filter(|&&part| part != OTHER) {
            self.add(&mut noun, part, kind);
        }
        if parts.contains(&OTHER) {
            format!("another {}", noun.singular(kind))
        } else {
            with_article(&noun.singular(kind))
        }
    }

    /// What a permanent met earlier in the turn: "a legendary creature", and "a Spider you
    /// controlled" of one that was yours then, and may no longer be.
    pub(in crate::render) fn met_earlier(&mut self, other: Filter) -> String {
        match without_you(other) {
            Some(yours) => format!("{} you controlled", self.met_kind(yours)),
            None => self.met_kind(other),
        }
    }

    /// What dealt a permanent damage: "this turn by a Spider you controlled", or "by that creature"
    /// of the one a delayed ability carries, whose trigger says "this turn" after its verb.
    pub(super) fn damaged_by(&mut self, other: Filter) -> String {
        if matches!(other, Filter::OneOf(Objects::Carried)) {
            if self.delays_over_this_spell() {
                return "this way".to_owned();
            }
            return "by that creature".to_owned();
        }
        // "Dealt damage by equipped creature this turn".
        if matches!(other, Filter::OneOf(Objects::AttachedTo)) {
            return format!("by {} this turn", self.objects(Objects::AttachedTo));
        }
        format!("this turn by {}", self.met_earlier(other))
    }

    /// "Controlled by a player who was dealt combat damage by three or more Pirates this turn"
    /// ([`Filter::ControlledByDealtCombatDamageBy`]).
    pub(super) fn damaged_controller(&mut self, sources: Filter, at_least: u8) -> String {
        let noun = self.noun(sources, Kind::Permanent);
        let by = if at_least <= 1 {
            noun.indefinite(Kind::Permanent)
        } else {
            format!(
                "{} or more {}",
                number(at_least),
                noun.plural(Kind::Permanent)
            )
        };
        format!("controlled by a player who was dealt combat damage by {by} this turn")
    }

    /// "A legendary creature", or "a Giant, Wizard, or spell" of a filter that names spells beside
    /// permanents.
    fn met_kind(&mut self, other: Filter) -> String {
        let kind = Kind::Permanent;
        let named = match other {
            Filter::AnyOf(kinds) if other.names_spells() => kinds,
            _ => return self.noun(other, kind).indefinite(kind),
        };
        let mut words: Vec<String> = (named.iter())
            .map(|&each| match each {
                Filter::InZone(Zone::Stack) => "spell".to_owned(),
                each => self.noun(each, kind).singular(kind),
            })
            .collect();
        let last = words.pop().unwrap_or_default();
        let comma = if words.len() > 1 { "," } else { "" };
        with_article(&format!("{}{comma} or {last}", words.join(", ")))
    }
}

/// What a [`Filter::SharesOneOf`] compares: "a color or mana value".
pub(super) fn shared_qualities(qualities: &[SharedQuality]) -> String {
    let names: Vec<String> = qualities
        .iter()
        .map(|quality| match quality {
            SharedQuality::Color => "color".to_owned(),
            SharedQuality::ManaValue => "mana value".to_owned(),
            SharedQuality::PermanentType => "permanent type".to_owned(),
            SharedQuality::Power => "power".to_owned(),
            SharedQuality::Toughness => "toughness".to_owned(),
            SharedQuality::ManaCouldProduce => "type of mana they could produce".to_owned(),
        })
        .collect();
    with_article(&list(&names, "or"))
}

/// What the text calls `stat`.
pub(super) const fn stat_name(stat: Stat) -> &'static str {
    match stat {
        Stat::ManaValue => "mana value",
        Stat::Power | Stat::PowerParity => "power",
        Stat::Toughness => "toughness",
        Stat::PowerPlusToughness => "total power and toughness",
        Stat::BasePower => "base power",
        Stat::BaseToughness => "base toughness",
    }
}

/// "Mana from an artifact", of a permanent of one of the card types `from`
/// ([`Filter::PaidWithManaFrom`]).
pub(in crate::render) fn mana_from(from: crate::Types) -> String {
    let names: Vec<_> = (crate::render::words::types(from).iter())
        .map(|name| with_article(name))
        .collect();
    format!("mana from {}", names.join(" or "))
}

/// "The second spell cast this turn", and of its caster's alone "the first spell its controller
/// cast this turn" ([`Filter::SpellCastOrdinalThisTurn`]).
pub(super) fn nth_spell(number: CastNumber) -> String {
    let nth = ordinal(number.number());
    if let CastNumber::InTurn(_) = number {
        format!("the {nth} spell cast this turn")
    } else {
        format!("the {nth} spell its controller cast this turn")
    }
}
