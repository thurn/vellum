//! The keyword lines of fading, vanishing, sunburst, compleated and bloodthirst, with Oracle's
//! reminder text.
//! Fading and vanishing are several abilities each: the first says the whole keyword, and the
//! ones that follow it say nothing ([`said_by_counter_keyword`]).

use super::{Ability, Behavior, Ctx};
use crate::ability::{CounterKeyword, counter_keyword};
use crate::characteristics::Types;
use crate::definition::Face;
use crate::render::words::{capitalized, counted};

impl Ctx {
    /// The keyword line of one of the counter keywords, or `None` for any other ability.
    pub(super) fn counter_keyword_line(
        &mut self,
        ability: &Ability,
        reminder: bool,
    ) -> Option<String> {
        if let Behavior::Data(effect) = ability.body()
            && core::ptr::eq(effect, &raw const crate::ability::VANISHING_UPKEEP)
        {
            return Some(self.vanishing_without_number(reminder));
        }
        if let Some(line) = self.bloodthirst_others_line(ability, reminder) {
            return Some(line);
        }
        let (keyword, n) = counter_keyword(ability.replacement()?)?;
        let noun = self.face_noun();
        let this = capitalized(&format!("this {noun}"));
        let line = match keyword {
            CounterKeyword::Fading => {
                let counters = counted(n, "fade counter", "fade counters");
                (
                    format!("Fading {n}"),
                    format!(
                        "{this} enters with {counters} on it. At the beginning of your upkeep, remove \
                     a fade counter from it. If you can't, sacrifice it."
                    ),
                )
            }
            CounterKeyword::Vanishing => {
                let counters = counted(n, "time counter", "time counters");
                (
                    format!("Vanishing {n}"),
                    format!(
                        "{this} enters with {counters} on it. At the beginning of your upkeep, remove \
                     a time counter from it. When the last is removed, sacrifice it."
                    ),
                )
            }
            CounterKeyword::Sunburst => (
                "Sunburst".to_owned(),
                format!("{}.", sunburst_reminder(&this, noun == "creature")),
            ),
            CounterKeyword::Compleated => {
                let cost = self.face.map_or(crate::ManaCost::NONE, |face| face.cost);
                ("Compleated".to_owned(), compleated_reminder(cost))
            }
            CounterKeyword::Graft => {
                let counters = counted(n, "+1/+1 counter", "+1/+1 counters");
                (
                    format!("Graft {n}"),
                    format!(
                        "{this} enters with {counters} on it. Whenever another creature enters, \
                     you may move a +1/+1 counter from this {noun} onto it."
                    ),
                )
            }
            CounterKeyword::BloodthirstX => (
                "Bloodthirst X".to_owned(),
                format!(
                    "{this} enters with X +1/+1 counters on it, where X is the damage dealt to \
                     your opponents this turn."
                ),
            ),
            CounterKeyword::Bloodthirst => {
                let counters = counted(n, "+1/+1 counter", "+1/+1 counters");
                (
                    format!("Bloodthirst {n}"),
                    format!(
                        "If an opponent was dealt damage this turn, this {noun} enters with \
                     {counters} on it."
                    ),
                )
            }
        };
        Some(match line {
            (keyword, text) if reminder => format!("{keyword} ({text})"),
            (keyword, _) => keyword,
        })
    }

    /// "Each other [filter] has bloodthirst N.", for a static entry replacement that gives
    /// counters to other entering permanents when an opponent was dealt damage this turn.
    fn bloodthirst_others_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        let crate::continuous::Replacement {
            replaces:
                crate::continuous::Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite:
                crate::continuous::Rewrite::EntersWithCounters(
                    crate::counter::CounterKind::PlusOne,
                    crate::effect::Amount::Fixed(n),
                ),
        } = ability.replacement()?
        else {
            return None;
        };
        if ability.condition()
            != Some(&crate::Condition::DealtDamageThisTurn(
                crate::effect::Players::EachOpponent,
            ))
        {
            return None;
        }
        let what = self
            .noun(**objects, crate::render::filters::Kind::Permanent)
            .phrase_joined(crate::render::filters::Kind::Permanent, false, "or");
        let line = format!("Each other {what} has bloodthirst {n}.");
        Some(if reminder {
            let counters =
                crate::render::replacements::additional(*n, crate::counter::CounterKind::PlusOne);
            format!(
                "{line} (If an opponent was dealt damage this turn, that creature enters with \
                 {counters} on it.)"
            )
        } else {
            line
        })
    }

    /// "Vanishing (At the beginning of your upkeep, remove a time counter from this creature.
    /// When the last is removed, sacrifice it.)", Tidewalker's vanishing without a number
    /// (see CR 702.63b).
    fn vanishing_without_number(&mut self, reminder: bool) -> String {
        if !reminder {
            return "Vanishing".to_owned();
        }
        let noun = self.face_noun();
        format!(
            "Vanishing (At the beginning of your upkeep, remove a time counter from this {noun}. \
             When the last is removed, sacrifice it.)"
        )
    }

    /// What the face's reminder texts call it: "creature" for a creature, and otherwise its
    /// first card type of artifact, enchantment and land, or "permanent".
    fn face_noun(&self) -> &'static str {
        let types = self.face.map_or(Types::NONE, |face| face.types);
        if types.contains(Types::CREATURE) {
            "creature"
        } else if types.contains(Types::ARTIFACT) {
            "artifact"
        } else if types.contains(Types::ENCHANTMENT) {
            "enchantment"
        } else if types.contains(Types::LAND) {
            "land"
        } else {
            "permanent"
        }
    }

    /// Sunburst's rule as a clause, for the face this renders: +1/+1 counters on a face with a
    /// printed creature type.
    pub(in crate::render) fn sunburst_clause(&self, this: &str) -> String {
        let creature = self
            .face
            .is_some_and(|face| face.types.contains(Types::CREATURE));
        sunburst_reminder(this, creature)
    }
}

/// Compleated's reminder text on a planeswalker of `cost`, which names its Phyrexian symbol:
/// "{B/P} can be paid with {B} or 2 life. If life was paid, this planeswalker enters with two
/// fewer loyalty counters."
fn compleated_reminder(cost: crate::ManaCost) -> String {
    let text = crate::mana_text(cost);
    let symbol = (text.split_inclusive('}'))
        .find(|symbol| symbol.ends_with("/P}"))
        .unwrap_or("{H}");
    let colors = symbol.trim_start_matches('{').trim_end_matches("/P}");
    let paid = match colors.split_once('/') {
        Some((first, second)) => format!("{{{first}}}, {{{second}}},"),
        None => format!("{{{colors}}}"),
    };
    let fewer = if cost.phyrexian() > 1 {
        format!("For each {symbol} paid with life")
    } else {
        "If life was paid".to_owned()
    };
    format!(
        "{symbol} can be paid with {paid} or 2 life. {fewer}, this planeswalker enters with two \
         fewer loyalty counters."
    )
}

/// Sunburst's rule as a clause (CR 702.44a), with `this` the permanent's name: "This artifact
/// enters with a charge counter on it for each color of mana spent to cast it", or with a +1/+1
/// counter for a creature.
fn sunburst_reminder(this: &str, creature: bool) -> String {
    let counter = if creature { "+1/+1" } else { "charge" };
    format!("{this} enters with a {counter} counter on it for each color of mana spent to cast it")
}

/// Whether the face says `ability` in the keyword line of an ability before it: fading's
/// upkeep trigger, vanishing's upkeep and last-counter triggers, graft's trigger and
/// ravenous's draw, after their keyword's replacement. Vanishing's upkeep trigger says the keyword itself on a face with no vanishing
/// replacement (see CR 702.63b), and its last-counter trigger is said by it.
pub(in crate::render) fn said_by_counter_keyword(face: &Face, ability: &Ability) -> bool {
    // Unleash's "can't block as long as it has a +1/+1 counter on it" follows its replacement.
    if ability
        .rule()
        .is_some_and(|rule| core::ptr::eq(rule, &raw const crate::ability::UNLEASHED_CANT_BLOCK))
    {
        return true;
    }
    let Behavior::Data(effect) = ability.body() else {
        return false;
    };
    if core::ptr::eq(effect, &raw const crate::ability::FADING_UPKEEP)
        || core::ptr::eq(effect, &raw const crate::ability::VANISHING_SACRIFICE)
        || core::ptr::eq(effect, &raw const crate::ability::GRAFT_MOVE)
    {
        return true;
    }
    // "Draw a card" is every such effect's data, and the compiler may keep one copy of equal
    // constants, so the address alone doesn't say that the ability is ravenous's.
    if core::ptr::eq(effect, &raw const crate::ability::RAVENOUS_DRAW)
        && face.abilities.iter().any(|other| {
            other.replacement().is_some_and(|counters| {
                core::ptr::eq(counters, &raw const crate::ability::RAVENOUS_COUNTERS)
            })
        })
    {
        return true;
    }
    core::ptr::eq(effect, &raw const crate::ability::VANISHING_UPKEEP)
        && face.abilities.iter().any(|other| {
            other
                .replacement()
                .and_then(counter_keyword)
                .is_some_and(|(keyword, _)| keyword == CounterKeyword::Vanishing)
        })
}
