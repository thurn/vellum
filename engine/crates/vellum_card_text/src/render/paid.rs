//! Conditions on the costs paid for a spell: "if it was kicked", "if it escaped", "if the
//! gift was promised".

use std::borrow::Cow;

use super::Ctx;
use super::filters::Kind;
use super::words::mana_text;
use crate::CounterKind;
use crate::ability::AbilityKind;
use crate::characteristics::Types;
use crate::continuous::Governed;
use crate::cost::{CastingKind, CastingOption, CostAction, CostPart};
use crate::effect::{Amount, Condition, Objects};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::{DealtTo, Subject, TriggerEvent};

/// Loyalty or devotion rule wording ([`Governed::LoyaltyCosts`],
/// [`Governed::ExtraLoyaltyActivations`], [`Governed::ExtraDevotion`]).
pub(super) fn numeric_rule(what: Governed, who: &str) -> String {
    match what {
        Governed::LoyaltyCosts(added) => {
            let sign = if added < 0 { '\u{2212}' } else { '+' };
            let added = added.unsigned_abs();
            format!(
                "planeswalkers' loyalty abilities {who} activate cost an additional \
                 [{sign}{added}] to activate"
            )
        }
        Governed::ExtraLoyaltyActivations(added) => extra_loyalty(added, who, "each turn"),
        Governed::ExtraPowerUpActivations(added) => {
            let times = if added == 1 {
                "an additional time".to_owned()
            } else {
                format!("{} additional times", super::words::number(added))
            };
            format!("each power-up ability of permanents {who} control can be activated {times}")
        }
        Governed::ExtraDevotion(added) => {
            let possessive = if who == "you" {
                "your".to_owned()
            } else {
                super::words::possessive(who)
            };
            let word = u8::try_from(added).map_or_else(|_| added.to_string(), super::words::number);
            format!(
                "{possessive} devotion to each color and each combination of colors is increased \
                 by {word}"
            )
        }
        _ => unreachable!(),
    }
}

/// "For each planeswalker you control, you may activate one of its loyalty abilities once this turn
/// as though none of its loyalty abilities have been activated this turn": `added` times in `span`
/// ([`Governed::ExtraLoyaltyActivations`]).
pub(super) fn extra_loyalty(added: u8, who: &str, span: &str) -> String {
    let times = match added {
        1 => "once".to_owned(),
        2 => "twice".to_owned(),
        more => format!("{} times", super::words::number(more)),
    };
    let control = if who == "you" { "control" } else { "controls" };
    format!(
        "for each planeswalker {who} {control}, {who} may activate one of its loyalty abilities \
         {times} {span} as though none of its loyalty abilities have been activated this turn"
    )
}

/// The words of a condition on a spell's own cost where they are not those it has once the spell
/// is cast: "This spell costs {2} less to cast if it's bargained." is said while its caster still
/// chooses, and "if it was bargained" after.
pub(super) const fn while_casting(condition: &Condition) -> Option<&'static str> {
    if let Condition::Paid(CastingKind::Bargain) = condition {
        Some("it's bargained")
    } else if let Condition::Not(Condition::Paid(CastingKind::Bargain)) = condition {
        Some("it isn't bargained")
    } else {
        None
    }
}

impl Ctx {
    /// An object of the `quality` a cost beholds, a card or a permanent alike: "a Dragon".
    pub(super) fn beheld(&mut self, quality: Filter) -> String {
        self.noun(quality, Kind::Permanent)
            .indefinite(Kind::Permanent)
    }

    /// The quality the face's optional additional cost beholds ([`CostPart::Behold`]), if it
    /// does.
    fn additional_behold(&self) -> Option<Filter> {
        (self.face?.casting.iter())
            .filter(|option| matches!(option, CastingOption::Additional { .. }))
            .flat_map(|option| option.parts())
            .find_map(|part| {
                if let CostPart::Behold(quality) = part {
                    Some(**quality)
                } else {
                    None
                }
            })
    }

    /// "It was kicked", "its impending cost was paid" (CR 702.33d).
    pub(super) fn paid_condition(&mut self, kind: CastingKind, paid: bool) -> String {
        let it = if self.this_is_it || self.trigger.is_some() {
            "it".to_owned()
        } else {
            self.this.clone()
        };
        let it = self.naming(crate::effect::Objects::This, it);
        let name = match kind {
            CastingKind::Kicker | CastingKind::SecondKicker => {
                let mut kickers = self
                    .face
                    .into_iter()
                    .flat_map(|f| f.casting)
                    .filter_map(|&o| {
                        if let CastingOption::Kicker { cost, .. } = o {
                            Some(cost)
                        } else {
                            None
                        }
                    });
                let verb = if paid { "was" } else { "wasn't" };
                if let (Some(first), Some(second)) = (kickers.next(), kickers.next()) {
                    let cost = if matches!(kind, CastingKind::Kicker) {
                        first
                    } else {
                        second
                    };
                    return format!("{it} {verb} kicked with its {} kicker", mana_text(cost));
                }
                return format!("{it} {verb} kicked");
            }
            CastingKind::WebSlinging | CastingKind::Teamwork => {
                let verb = if paid { "was" } else { "wasn't" };
                return format!("{it} {verb} cast using {}", cost_name(kind));
            }
            CastingKind::Evidence => {
                return if paid {
                    "evidence was collected".to_owned()
                } else {
                    "evidence wasn't collected".to_owned()
                };
            }
            CastingKind::Additional => {
                let verb = if paid { "was" } else { "wasn't" };
                if let Some(quality) = self.additional_behold() {
                    return format!("{} {verb} beheld", self.beheld(quality));
                }
                return format!("this spell's additional cost {verb} paid");
            }
            CastingKind::Foretell | CastingKind::Bargain => {
                let verb = if paid { "was" } else { "wasn't" };
                let participle = if matches!(kind, CastingKind::Foretell) {
                    "foretold"
                } else {
                    "bargained"
                };
                return format!("{it} {verb} {participle}");
            }
            CastingKind::Gift | CastingKind::FromGraveyard => {
                return choice_made(kind, paid).to_owned();
            }
            CastingKind::Escape => {
                return if paid {
                    format!("{it} escaped")
                } else {
                    format!("{it} didn't escape")
                };
            }
            CastingKind::Offspring
            | CastingKind::Replicate
            | CastingKind::Awaken
            | CastingKind::Impending
            | CastingKind::Overload
            | CastingKind::Evoke
            | CastingKind::Dash
            | CastingKind::Warp
            | CastingKind::Miracle
            | CastingKind::Alternative
            | CastingKind::Mutate
            | CastingKind::Flashback
            | CastingKind::Madness
            | CastingKind::Blitz
            | CastingKind::Spectacle
            | CastingKind::Surge
            | CastingKind::Sneak
            | CastingKind::Mayhem
            | CastingKind::Freerunning
            | CastingKind::Prowl => cost_name(kind),
        };
        let whose = if super::words::is_it(&it) {
            "its".to_owned()
        } else {
            format!("{it}'s")
        };
        format!(
            "{whose} {name} cost {} paid",
            if paid { "was" } else { "wasn't" }
        )
    }
}

/// What is said of a choice made as the spell was cast rather than of the spell: "the gift was
/// promised", or the "if you do" that follows "You may cast this card from your graveyard by paying
/// [cost] rather than paying its mana cost."
const fn choice_made(kind: CastingKind, made: bool) -> &'static str {
    match (kind, made) {
        (CastingKind::FromGraveyard, true) => "you do",
        (CastingKind::FromGraveyard, false) => "you don't",
        (_, true) => "the gift was promised",
        (_, false) => "the gift wasn't promised",
    }
}

/// The name of the cost of `kind`: "its [name] cost".
pub(super) const fn cost_name(kind: CastingKind) -> &'static str {
    match kind {
        CastingKind::Kicker | CastingKind::SecondKicker => "kicker",
        CastingKind::Offspring => "offspring",
        CastingKind::Replicate => "replicate",
        CastingKind::Awaken => "awaken",
        CastingKind::Impending => "impending",
        CastingKind::Overload => "overload",
        CastingKind::Evoke => "evoke",
        CastingKind::Dash => "dash",
        CastingKind::Warp => "warp",
        CastingKind::Miracle => "miracle",
        CastingKind::Alternative => "alternative",
        CastingKind::Mutate => "mutate",
        CastingKind::Flashback => "flashback",
        CastingKind::Madness => "madness",
        CastingKind::Blitz => "blitz",
        CastingKind::Spectacle => "spectacle",
        CastingKind::Surge => "surge",
        CastingKind::Sneak => "sneak",
        CastingKind::Mayhem => "mayhem",
        CastingKind::Freerunning => "freerunning",
        CastingKind::Prowl => "prowl",
        CastingKind::WebSlinging => "web-slinging",
        CastingKind::Foretell => "foretell",
        CastingKind::Escape => "escape",
        CastingKind::FromGraveyard => "graveyard",
        CastingKind::Bargain => "bargain",
        CastingKind::Teamwork => "teamwork",
        CastingKind::Gift => "gift",
        CastingKind::Evidence | CastingKind::Additional => "additional",
    }
}

impl Ctx {
    /// "That creature was cast for its warp cost" ([`crate::Condition::WasCastWith`]).
    pub(super) fn was_cast_with(
        &mut self,
        objects: Objects,
        kind: CastingKind,
        was: bool,
    ) -> String {
        let what = self.objects(objects);
        let verb = if was { "was" } else { "wasn't" };
        let name = cost_name(kind);
        format!("{what} {verb} cast for its {name} cost")
    }
}

/// What a cost did it to, such as "the sacrificed permanent" or "the discarded card"
/// ([CR 608.2k](https://yawgatog.com/resources/magic-rules/#R6082k)).
pub(super) fn paid_object(action: CostAction) -> &'static str {
    match action {
        CostAction::Tap => "the tapped permanent",
        CostAction::Untap => "the untapped permanent",
        CostAction::Sacrifice => "the sacrificed permanent",
        CostAction::ReturnToHand | CostAction::BeamUp { .. } => "the returned permanent",
        CostAction::Bottom => "the permanent put into a library",
        CostAction::PutOnTop => "the card put on top of a library",
        CostAction::Discard => "the discarded card",
        CostAction::Exile | CostAction::ExileAny => "the exiled card",
        CostAction::Reveal => "the revealed card",
        CostAction::RevealChoice => "the creature type you chose",
        CostAction::Choose => "the chosen creature or card",
        CostAction::Exert => "the exerted permanent",
        CostAction::Unattach => "the unattached permanent",
        CostAction::Process => "the processed card",
        CostAction::PutExiledWithThis => "that card",
        CostAction::RemoveCounter(_)
        | CostAction::RemoveCounters(..)
        | CostAction::RemoveCountersFromOne => "it",
        // CR 701.68c: "This phrase refers to the object that the player who was instructed to
        // blight chose to put -1/-1 counters on when blighting."
        CostAction::PutCounters(CounterKind::MinusOne, _)
        | CostAction::PutXCounters(CounterKind::MinusOne) => "the blighted creature",
        CostAction::PutCounters(..) | CostAction::PutXCounters(_) => "the chosen creature",
    }
}

/// The part of `filter` that says a card type, if it has one.
fn card_type(filter: Filter) -> Option<Filter> {
    if let Filter::All(parts) = filter {
        return parts.iter().copied().find_map(card_type);
    }
    matches!(filter, Filter::Types(_)).then_some(filter)
}

impl super::Ctx {
    /// Whether the spell's additional cost is "discard X cards", whose effect speaks of all of them.
    pub(super) fn discards_x(&self) -> bool {
        self.face.is_some_and(|face| {
            face.additional_cost
                .iter()
                .any(|part| *part == CostPart::discard_x())
        })
    }

    /// What a cost took, named by the noun of the part of the ability's cost that took it:
    /// "the sacrificed creature", "the tapped creature" (see CR 608.2k). A cost with no such
    /// part, or one that takes any permanent or a choice between several kinds of permanent
    /// ("sacrifice another creature or artifact"), says "the sacrificed permanent".
    pub(super) fn paid_noun(&mut self, action: CostAction) -> String {
        // "Exile any number of black cards ...: Copy those exiled cards."
        if (self.ability).is_some_and(|ability| ability.cost().exiles_by_symbols()) {
            return "those exiled cards".to_owned();
        }
        // "Exile a creature you control: ... the exiled creature's mana value." A card exiled from
        // another zone is "the exiled card".
        let base = if action == CostAction::Exile
            && (self.ability).is_some_and(|ability| ability.cost().chosen_exile().is_some())
        {
            "the exiled permanent"
        } else {
            paid_object(action)
        };
        // "The creature you chose or the card you revealed", of a cost that takes either.
        let reveals = |face: &crate::Face| {
            face.additional_cost.iter().any(|part| {
                matches!(
                    part,
                    crate::CostPart::Choose(Objects::And(
                        _,
                        Objects::All {
                            zone: Zone::Hand,
                            ..
                        }
                    ))
                )
            })
        };
        if action == CostAction::Choose && self.face.is_some_and(reveals) {
            return "the creature you chose or the card you revealed".to_owned();
        }
        // "Exile a creature card from your graveyard and pay its mana cost: Create a token that's a
        // copy of that card."
        if action == CostAction::Exile
            && (self.ability).is_some_and(|ability| ability.cost().is_paid_card_mana_cost())
        {
            return "that card".to_owned();
        }
        // "Unattach an Equipment from Captain America: He deals damage equal to that Equipment's
        // mana value..."
        if action == CostAction::Unattach
            && let Some(filter) = self
                .ability
                .and_then(|ability| ability.cost().unattach_from_source())
        {
            let kind = super::filters::Kind::Permanent;
            let noun = self.noun(*filter, kind).singular(kind);
            return format!("that {noun}");
        }
        let filter = self.ability.and_then(|ability| {
            // A replacement as a spell's permanent enters reads what the spell's own keyword
            // cost took: web-slinging's "the returned creature".
            let keyed = self
                .face
                .filter(|_| ability.replacement().is_some())
                .into_iter()
                .flat_map(|face| face.casting)
                .flat_map(|option| option.parts());
            let taken = |part: &crate::cost::CostPart| {
                if let crate::cost::CostPart::Chosen(taken, chosen) = part
                    && *taken == action
                {
                    Some(chosen.filter)
                } else {
                    None
                }
            };
            // A spell's own additional cost: "As an additional cost to cast this spell,
            // sacrifice a creature."
            let additional = (self.face)
                .filter(|_| ability.kind() == crate::AbilityKind::Spell)
                .into_iter()
                .flat_map(|face| face.additional_cost);
            // Only the card type of the keyword's object is said, not that it was tapped.
            (ability.cost().parts().iter().find_map(taken))
                .or_else(|| additional.into_iter().find_map(taken))
                .or_else(|| keyed.filter_map(taken).find_map(card_type))
        });
        // A creature type sacrificed as a cost was "the sacrificed creature".
        let creature_type = matches!(filter, Some(Filter::SubtypeWord(word))
            if word.read(&self.words).card_type().contains(Types::CREATURE));
        match (base.strip_suffix(" permanent"), filter) {
            (Some(verb), _) if action == CostAction::Sacrifice && creature_type => {
                format!("{verb} creature")
            }
            (Some(verb), Some(filter))
                if filter != crate::filter::Filter::Any
                    && !matches!(filter, Filter::AnyOf(_))
                    && !matches!(filter, Filter::Types(types) if types.0.count_ones() > 1) =>
            {
                let kind = super::filters::Kind::Permanent;
                let noun = self.noun(filter, kind).singular(kind);
                // "Sacrifice a nontoken creature: ... the sacrificed creature's toughness."
                let noun = ["nontoken ", "colorless "]
                    .iter()
                    .fold(noun.as_str(), |noun, said| {
                        noun.strip_prefix(said).unwrap_or(noun)
                    });
                let noun = noun.strip_suffix(" you control").unwrap_or(noun);
                if action == CostAction::Tap
                    && self.ability.is_some_and(|a| a.kind() == AbilityKind::Spell)
                {
                    return format!("the {noun} tapped to pay this spell's additional cost");
                }
                if action == CostAction::Tap && self.ability.is_some_and(|a| a.reads_each_paid()) {
                    return format!("each {noun} tapped this way");
                }
                format!("{verb} {noun}")
            }
            _ => base.to_owned(),
        }
    }

    /// "Artifact cards and red creature cards in your hand have warp {2}{R}"
    /// ([`crate::Governed::GrantWarp`]).
    pub(super) fn hand_has_warp(&mut self, cards: Filter, cost: crate::mana::ManaCost) -> String {
        let kind = super::filters::Kind::Card(None);
        let either = if let Filter::AnyOf(filters) = cards {
            filters
        } else {
            &[cards]
        };
        let nouns: Vec<String> = either
            .iter()
            .map(|&filter| self.noun(filter, kind).plural(kind))
            .collect();
        format!(
            "{} in your hand have warp {}",
            super::words::list(&nouns, "and"),
            mana_text(cost)
        )
    }

    /// "Creature cards in your graveyard have sneak {3}{B}. You may cast creature spells from your
    /// graveyard using their sneak abilities" ([`crate::Governed::GraveyardKeyed`]).
    pub(super) fn graveyard_keyed(
        &mut self,
        players: crate::Players,
        cards: Filter,
        keyword: crate::CostKeyword,
        cost: crate::mana::ManaCost,
    ) -> String {
        let kind = super::filters::Kind::Card(None);
        let given = self.noun(cards, kind).plural(kind);
        let spells =
            (self.noun(cards, super::filters::Kind::Spell)).plural(super::filters::Kind::Spell);
        let who = super::words::capitalized(&self.player(players));
        let whose = self.possessive(players);
        let name = keyword.words().0.to_lowercase();
        format!(
            "{given} in {whose} graveyard have {name} {}. {who} may cast {spells} from {whose} \
             graveyard using their {name} abilities",
            mana_text(cost)
        )
    }

    /// A keyword that pays for spells with objects, which a rule gives them: "spells you cast
    /// have delve. (Each card you exile from your graveyard while casting those spells pays for
    /// {1}.)"
    pub(super) fn granted_payment(
        &mut self,
        spells: Filter,
        players: crate::Players,
        who: &str,
        keyword: crate::Keywords,
    ) -> String {
        let spells_from = spells;
        let spells = self
            .noun(spells, super::filters::Kind::Spell)
            .plural(super::filters::Kind::Spell);
        let name = crate::continuous::payment_keyword(keyword);
        let reminder = if keyword.contains(crate::Keywords::DELVE) {
            ". (Each card you exile from your graveyard while casting those spells pays for {1}.)"
        } else {
            ""
        };
        let from = self.cast_from(spells_from, players);
        let from = if from.is_empty() {
            from
        } else {
            format!(" {from}")
        };
        format!("{spells} {who} cast{from} have {name}{reminder}")
    }

    /// Emerge a rule gives spells, its cost their mana cost.
    pub(super) fn granted_emerge(&mut self, spells: Filter, who: &str) -> String {
        let spell = self
            .noun(spells, super::filters::Kind::Spell)
            .singular(super::filters::Kind::Spell);
        format!("each {spell} {who} cast has emerge. The emerge cost is equal to its mana cost")
    }

    /// "each Vampire creature card you own that isn't on the battlefield has madness. The madness
    /// cost is equal to its mana cost" ([`crate::Governed::GrantMadness`]).
    pub(super) fn granted_madness(&mut self, cards: Filter) -> String {
        let kind = super::filters::Kind::Card(None);
        let card = self.noun(cards, kind).singular(kind);
        format!(
            "each {card} you own that isn't on the battlefield has madness. The madness cost is \
             equal to its mana cost"
        )
    }

    /// "instant and sorcery spells you control have rebound" ([`crate::Governed::GrantRebound`]), or
    /// split second ([`crate::Governed::GrantSplitSecond`]).
    pub(super) fn granted_keyword(&mut self, spells: Filter, keyword: &str) -> String {
        let kind = super::filters::Kind::Spell;
        let spells = self.noun(spells, kind).plural(kind);
        format!("{spells} you control have {keyword}")
    }

    /// "each red or green instant or sorcery spell you cast has conspire"
    /// ([`crate::Governed::GrantConspire`]).
    pub(super) fn granted_conspire(&mut self, spells: Filter) -> String {
        let kind = super::filters::Kind::Spell;
        let spell = self.noun(spells, kind).singular(kind);
        format!("each {spell} you cast has conspire")
    }

    /// "Elemental permanent spells you cast from your hand gain evoke {4} as you cast them"
    /// ([`crate::Governed::GrantEvoke`]).
    pub(super) fn granted_evoke(
        &mut self,
        spells: Filter,
        from: crate::Zone,
        cost: crate::ManaCost,
    ) -> String {
        let kind = super::filters::Kind::Spell;
        let spells = self.noun(spells, kind).plural(kind);
        let from = match from {
            crate::Zone::Exile => "exile",
            crate::Zone::Library => "your library",
            _ => "your hand",
        };
        let cost = super::words::mana_text(cost);
        format!("{spells} you cast from {from} gain evoke {cost} as you cast them")
    }

    /// "artifact spells you cast have replicate {2}{U}" ([`crate::Governed::GrantReplicateCost`]).
    pub(super) fn granted_replicate(&mut self, spells: Filter, cost: crate::ManaCost) -> String {
        let kind = super::filters::Kind::Spell;
        let spells = self.noun(spells, kind).plural(kind);
        let cost = super::words::mana_text(cost);
        format!("{spells} you cast have replicate {cost}")
    }

    /// A rule about paying life for spells and abilities ([`Governed::LifeForMana`],
    /// [`Governed::PayLifeForMana`], [`Governed::LifeForLess`], [`Governed::PayLifeToCastOrActivate`] and
    /// [`Governed::ManaAbilitiesCostLife`]).
    pub(super) fn life_rule(&mut self, rule: &crate::RuleChange, who: &str) -> String {
        const SYMBOLS: [&str; 6] = ["{W}", "{U}", "{B}", "{R}", "{G}", "{C}"];
        const COLORS: [&str; 6] = ["white", "blue", "black", "red", "green", "colorless"];
        if let Governed::LifeForMana(color) = rule.what {
            let symbol = SYMBOLS[color.index()];
            format!("for each {symbol} in a cost, {who} may pay 2 life rather than pay that mana")
        } else if let Governed::PayLifeForMana { life, color } = rule.what {
            let symbol = SYMBOLS[color.index()];
            format!(
                "any time {who} could activate a mana ability, {who} may pay {life} life. If {who} \
                 do, add {symbol}"
            )
        } else if let Governed::LifeForLess { spells, color } = rule.what {
            let spells = self
                .noun(spells, super::filters::Kind::Spell)
                .plural(super::filters::Kind::Spell);
            let (symbol, color) = (SYMBOLS[color.index()], COLORS[color.index()]);
            format!(
                "as an additional cost to cast {spells}, {who} may pay 2 life. Those spells cost \
                 {symbol} less to cast if {who} paid life this way. This effect reduces only the \
                 amount of {color} mana {who} pay"
            )
        } else if let Governed::ManaAbilitiesCostLife { of, life } = rule.what {
            let of = self.objects(of);
            format!("mana abilities of {of} cost an additional {life} life to activate")
        } else {
            let who = if rule.players == crate::Players::EachPlayer {
                "players"
            } else {
                who
            };
            if matches!(rule.what, Governed::ForbidManaLifeAndNonlandSacrifice) {
                return format!(
                    "{who} can't pay life or sacrifice nonland permanents to cast spells or activate abilities"
                );
            }
            if matches!(rule.what, Governed::ForbidLifeAndCreatureSacrifice) {
                return format!(
                    "{who} can't pay life or sacrifice creatures to cast spells or activate abilities"
                );
            }
            format!(
                "{who} can't pay life to cast spells or to activate abilities that aren't mana \
                 abilities"
            )
        }
    }

    /// A keyword cost a rule gives spells: "each legendary spell you cast that's one or more
    /// colors has web-slinging {G}{W}{U}", and "Assassin spells you cast have freerunning
    /// {B}{B}" of spells one quality names.
    pub(super) fn keyed_cost(
        &mut self,
        spells: Filter,
        who: &str,
        keyword: crate::CostKeyword,
        cost: crate::mana::ManaCost,
    ) -> String {
        // A color asked beside something else follows the caster in a clause of its own.
        let (noun, colors) = if let Filter::All(
            &[quality, Filter::Colored] | &[Filter::Colored, quality],
        ) = spells
        {
            (quality, " that's one or more colors")
        } else {
            (spells, "")
        };
        let noun = self.noun(noun, super::filters::Kind::Spell);
        let name = keyword.words().0.to_lowercase();
        let price = mana_text(cost);
        if colors.is_empty() {
            let spells = noun.plural(super::filters::Kind::Spell);
            return format!("{spells} {who} cast have {name} {price}");
        }
        let spell = noun.singular(super::filters::Kind::Spell);
        format!("each {spell} {who} cast{colors} has {name} {price}")
    }
}

impl Ctx {
    /// "The sacrificed creature": what an earlier instruction sacrificed
    /// ([`Objects::Sacrificed`]).
    pub(super) fn sacrificed_noun(&self) -> String {
        // A cost that names a creature or a creature type sacrificed "the sacrificed
        // creature".
        let creature = |filter: Filter| {
            matches!(filter, Filter::Types(Types::CREATURE))
                || matches!(filter, Filter::SubtypeWord(word)
                    if word.read(&self.words).card_type().contains(Types::CREATURE))
        };
        let paid_creature = self.ability.is_some_and(|ability| {
            ability.cost().parts().iter().any(|part| {
                matches!(part, crate::cost::CostPart::Chosen(CostAction::Sacrifice, chosen)
                    if creature(chosen.filter))
            })
        });
        let what = self.sacrificed.as_deref().unwrap_or(if paid_creature {
            "creature"
        } else {
            "permanent"
        });
        format!("the sacrificed {what}")
    }

    /// `said`, what X is, which names the object again after its cost did: "the number of
    /// page counters on Barrin's Codex", not "on it", and "the sacrificed creature's power" of a
    /// sacrificed "Warrior creature".
    fn said_after_its_cost(&self, amount: Amount, said: String) -> String {
        if let Amount::Counters(Objects::This, _) = amount
            && let Some(counted) = said.strip_suffix(" counters on it")
        {
            return format!("{counted} counters on {}", self.this);
        }
        if let Amount::Power(Objects::Paid(CostAction::Sacrifice)) = amount
            && said.ends_with(" creature's power")
        {
            // "Sacrifice another creature: Draw X cards, where X is that creature's power."
            let another = self.ability.is_some_and(|ability| {
                ability.cost().parts().iter().any(|part| {
                    matches!(part, crate::cost::CostPart::Chosen(CostAction::Sacrifice, chosen)
                        if chosen.other && chosen.filter == Filter::Types(Types::CREATURE))
                })
            });
            let the = if another { "that" } else { "the sacrificed" };
            return format!("{the} creature's power");
        }
        said
    }

    /// `amount` as a bare number after a verb: "scry X" where the ability calls it that.
    pub(super) fn number_or_x(&mut self, amount: Amount) -> String {
        if self.where_x && self.says_x(amount) {
            "X".to_owned()
        } else {
            self.amount(amount)
        }
    }

    /// Whether `amount` is said as X, which the end of the paragraph explains: a number of
    /// what an instruction sacrificed ([`Objects::Sacrificed`]), as "draw X cards, ... where X
    /// is the sacrificed creature's mana value". An ability that says so itself
    /// ([`crate::Ability::where_x`]) calls every amount it measures X.
    pub(super) fn says_x(&mut self, amount: Amount) -> bool {
        if self.carried_x && amount == Amount::Carried {
            return true;
        }
        if self.where_x && amount == Amount::Carried && self.damages_a_player_itself() {
            let said = "the amount of damage it dealt to that player".to_owned();
            self.x_is = Some(said);
            return true;
        }
        let measured = !matches!(
            amount,
            Amount::Fixed(_)
                | Amount::X
                | Amount::ThatMany
                | Amount::CountersPaid
                | Amount::TotalPowerPaid
                | Amount::KeptOnTop
                | Amount::NontokensExiledThisWay
                | Amount::DestroyedMatching(_)
                | Amount::PowerExiledMatching(_)
                | Amount::Votes(_)
                | Amount::DestroyedThisWay
                | Amount::Carried
                | Amount::Divided { .. }
                | Amount::DividedEvenly { .. }
        );
        let says = (self.where_x && measured)
            || matches!(
                amount,
                Amount::Power(Objects::Sacrificed)
                    | Amount::Toughness(Objects::Sacrificed)
                    | Amount::ManaValue(Objects::Sacrificed)
                    | Amount::Plus(_, Amount::ManaValue(Objects::Sacrificed))
                    | Amount::ManaSpent(Objects::This)
            );
        if !says {
            return false;
        }
        // Oracle text puts what was added first after "where X is": "2 plus the number of".
        let mut said = if let Amount::Plus(n, of) = amount {
            format!("{n} plus {}", self.amount(*of))
        } else {
            // "The number of instant and sorcery cards" counts both kinds together.
            self.amount(amount)
                .replace("instant or sorcery card", "instant and sorcery card")
                .replace(", or ", ", and ")
        };
        if counts_every_one(amount) && !said.contains(" on the battlefield") {
            said.push_str(" on the battlefield");
        }
        let said = self.said_after_its_cost(amount, said);
        // One sentence says what one X is; after the first mention, "target player's" reads as
        // "that player's".
        if self.x_is.as_ref().is_some_and(|known| {
            *known != said && *known != said.replace("that player's", "target player's")
        }) {
            return false;
        }
        if self.x_is.is_none() {
            self.x_is = Some(said);
        }
        true
    }

    /// Whether the ability triggers on its own source dealing damage to a player, whose amount
    /// is then what it carries.
    fn damages_a_player_itself(&self) -> bool {
        self.ability.and_then(|a| a.trigger()).is_some_and(|t| {
            matches!(t.subject, Subject::This)
                && matches!(
                    t.event,
                    TriggerEvent::DealsDamage {
                        to: DealtTo::Player,
                        ..
                    }
                )
        })
    }
}

/// Which players may activate `ability`, where it is not its controller alone: " Any player may
/// activate this ability." An ability for opponents alone says its timing in the same sentence, and
/// one of a spell says that the spell, called `this`, must be on the stack.
pub(super) fn who_may_activate(ability: &crate::Ability, this: &str) -> Cow<'static, str> {
    let where_ = (ability.zones() == crate::ZoneSet::STACK)
        .then(|| format!("only if {this} is on the stack"));
    if let Some(where_) = where_ {
        return Cow::Owned(if ability.is_for_any_player() {
            format!(" Any player may activate this ability but {where_}.")
        } else {
            format!(" Activate {where_}.")
        });
    }
    Cow::Borrowed(if ability.is_for_any_player() {
        " Any player may activate this ability."
    } else if !ability.is_for_opponents() {
        ""
    } else if ability.timing() == crate::Timing::Sorcery {
        " Only your opponents may activate this ability and only as a sorcery."
    } else {
        " Only your opponents may activate this ability."
    })
}

/// " and only once each turn" or " and only once", after when an ability may be activated.
pub(super) const fn and_only_once(limit: crate::ability::Limit) -> &'static str {
    use crate::ability::Limit;
    match limit {
        Limit::OnceEachTurn => " and only once each turn",
        Limit::Once => " and only once",
        Limit::None
        | Limit::Boast
        | Limit::Exhaust
        | Limit::PowerUp
        | Limit::FirstTimeEachTurn
        | Limit::TwiceEachTurn
        | Limit::ThriceEachTurn
        | Limit::DoOnceEachTurn => "",
    }
}

/// " Activate no more than twice each turn." or "... three times each turn.", for an ability whose limit is a number of
/// activations above one.
pub(super) const fn no_more_than(limit: crate::ability::Limit) -> &'static str {
    match limit.most_activations() {
        Some(2) => " Activate no more than twice each turn.",
        Some(3) => " Activate no more than three times each turn.",
        _ => "",
    }
}

/// Whether `amount` counts every permanent of a type, whoever controls it, which Oracle text
/// says as "the number of creatures on the battlefield".
fn counts_every_one(amount: Amount) -> bool {
    matches!(
        amount,
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(_) | Filter::SubtypeWord(_),
        })
    )
}
