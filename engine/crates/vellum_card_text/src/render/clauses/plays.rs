//! The words of a trigger on playing a card from somewhere other than a hand.

use crate::effect::Players;
use crate::ids::ZoneSet;
use crate::render::Ctx;
use crate::render::words::list;
use crate::trigger::Trigger;

impl Ctx {
    /// "Whenever you play a land from exile or cast a spell from exile", or for every zone but
    /// a hand "whenever you play a land or cast a spell from anywhere other than your hand".
    pub(in crate::render) fn plays_from_text(
        &mut self,
        trigger: &Trigger,
        zones: ZoneSet,
        lands: bool,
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
        let whenever_cast = self.cast_trigger_text(trigger, cast, None);
        let from = if zones == ZoneSet::OUTSIDE_HAND {
            let whose = if trigger.whose == Players::You {
                "your"
            } else {
                "their"
            };
            format!("from anywhere other than {whose} hand")
        } else {
            let names: Vec<String> = zones
                .iter()
                .map(|zone| crate::render::filters::zone_name(zone).to_owned())
                .collect();
            format!("from {}", list(&names, "or"))
        };
        if !lands {
            return format!("{whenever_cast} {from}");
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
        // From every zone, the trigger names none.
        if zones == ZoneSet::ALL {
            if matches!(
                trigger.subject,
                crate::Subject::A(crate::Filter::SameNameAs(&crate::Objects::ExiledWithThis))
            ) {
                return format!(
                    "whenever {play} a card with the same name as one of the exiled cards"
                );
            }
            // "Whenever you play a card": a land or a spell, whatever it is.
            if matches!(trigger.subject, crate::Subject::A(crate::Filter::Any)) {
                return format!("whenever {play} a card");
            }
            return format!("whenever {play} a land or {verb} {spell}");
        }
        if zones == ZoneSet::OUTSIDE_HAND {
            format!("whenever {play} a land or {verb} {spell} {from}")
        } else {
            format!("whenever {play} a land {from} or {verb} {spell} {from}")
        }
    }
}
