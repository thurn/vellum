//! The words of a trigger on playing a card or on playing a land or casting a spell.

use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::ids::ZoneSet;
use crate::render::Ctx;
use crate::render::words::list;
use crate::trigger::{PlayKind, Trigger};

/// The targeted player decides whether to cast the spell. The ability's controller
/// copies it or draws, so the two clauses need separate subjects.
pub(super) fn copy_if_cast(
    previous: Option<&Effect>,
    condition: Condition,
    then: &Effect,
    otherwise: Option<&Effect>,
) -> Option<Vec<String>> {
    if matches!(
        previous,
        Some(Effect::MayCast {
            player: Players::Target(_),
            ..
        })
    ) && condition == Condition::Did
        && matches!(
            then,
            Effect::CopySpell {
                spells: Objects::Those,
                count: Amount::Fixed(1),
                except: None,
                new_targets: true,
                controller: Players::You,
            }
        )
        && matches!(
            otherwise,
            Some(Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(1),
            })
        )
    {
        return Some(vec![
            "if they do, you copy that spell".to_owned(),
            "you may choose new targets for the copy".to_owned(),
            "if they don't, you draw a card".to_owned(),
        ]);
    }
    None
}

impl Ctx {
    /// "Whenever you play a land from exile or cast a spell from exile", or for every zone but
    /// a hand "whenever you play a land or cast a spell from anywhere other than your hand".
    pub(in crate::render) fn plays_from_text(
        &mut self,
        trigger: &Trigger,
        zones: ZoneSet,
        kind: PlayKind,
        play: &str,
        cast: &str,
    ) -> String {
        // "Until end of turn, whenever you play a land or cast a spell this way": a card that the
        // effect before let the player play.
        if let crate::Subject::Carried(filter) = trigger.subject {
            // Of a card that can only be cast: "When you cast it this turn".
            if trigger.until.is_none() && filter != crate::Filter::Any {
                return format!("when {cast} it this turn");
            }
            // Of one card, once: "When you play a card this way".
            if trigger.until.is_none() {
                return format!("when {play} a card this way");
            }
            return format!("until end of turn, whenever {play} a land or cast a spell this way");
        }
        let from = if zones == ZoneSet::ALL {
            String::new()
        } else if zones == ZoneSet::OUTSIDE_HAND {
            let whose = if trigger.whose == Players::You {
                "your"
            } else {
                "their"
            };
            format!(" from anywhere other than {whose} hand")
        } else if zones == ZoneSet::NOT_EXILE {
            " from anywhere other than exile".to_owned()
        } else {
            let names: Vec<String> = zones
                .iter()
                .map(|zone| crate::render::filters::zone_name(zone).to_owned())
                .collect();
            format!(" from {}", list(&names, "or"))
        };
        if kind == PlayKind::Card {
            let card = match trigger.subject {
                crate::Subject::A(crate::Filter::SameNameAs(crate::Objects::ExiledWithThis)) => {
                    "a card with the same name as one of the exiled cards".to_owned()
                }
                crate::Subject::A(filter) => crate::render_card_filter(filter, &self.words),
                _ => "a card".to_owned(),
            };
            return format!("whenever {play} {card}{from}");
        }
        let whenever_cast = self.cast_trigger_text(trigger, cast, None);
        if kind == PlayKind::Spell {
            return format!("{whenever_cast}{from}");
        }
        let spell = whenever_cast
            .split_once(" cast ")
            .or_else(|| whenever_cast.split_once(" casts "))
            .map_or("a spell", |(_, spell)| spell);
        let verb = if trigger.whose == Players::You {
            "cast"
        } else {
            "casts"
        };
        if zones == ZoneSet::ALL || zones == ZoneSet::OUTSIDE_HAND {
            format!("whenever {play} a land or {verb} {spell}{from}")
        } else {
            format!("whenever {play} a land{from} or {verb} {spell}{from}")
        }
    }
}
