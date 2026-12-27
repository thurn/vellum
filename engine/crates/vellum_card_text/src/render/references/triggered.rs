//! The object a trigger is about, in the zone it went to: "that card from your
//! graveyard".

use super::super::Ctx;
use super::super::filters::zone_name;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::{Subject, TriggerEvent};

impl Ctx {
    /// The object of the trigger, where it went: "that card from your graveyard".
    pub(super) fn triggered_on_in(&self, zone: Zone) -> String {
        // "When this creature dies, put it on the bottom of its owner's library", and "whenever
        // another nontoken creature dies, you may exile it": the card it became.
        if zone == Zone::Graveyard
            && (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::Dies)
        {
            return "it".to_owned();
        }
        // "When you cycle this card, shuffle it into your library from your graveyard."
        if zone == Zone::Graveyard
            && (self.trigger).is_some_and(|trigger| {
                trigger.event == TriggerEvent::Cycles && matches!(trigger.subject, Subject::This)
            })
        {
            return format!("it from {}", owners_zone(zone));
        }
        // "Exile that spell instead of putting it into your graveyard as it resolves".
        if zone == Zone::Stack && self.trigger.is_some_and(|trigger| trigger.event.is_cast()) {
            return self.triggered_on();
        }
        // "Whenever a creature card is put into an opponent's graveyard from anywhere, you may have
        // Lazav become a copy of that card": it is in no zone of yours.
        if (self.trigger).is_some_and(|trigger| trigger.whose == Players::EachOpponent) {
            return self.triggered_on();
        }
        format!("{} from {}", self.triggered_on(), owners_zone(zone))
    }

    /// Whether `objects` is the card of a creature "you own" whose death triggered the ability, so
    /// that "return it to your hand" names its owner's hand: "Whenever another creature you own
    /// dies, return it to your hand".
    pub(in super::super) fn your_own_creature_died(&self, objects: Objects) -> bool {
        objects == Objects::TriggeredOnIn(Zone::Graveyard)
            && (self.trigger).is_some_and(|trigger| {
                trigger.event == TriggerEvent::Dies
                    && matches!(
                        trigger.subject,
                        Subject::A(filter) | Subject::Another(filter) if you_own(&filter)
                    )
            })
    }
}

/// "Your graveyard": a zone of the controller's own, where a card they own is.
fn owners_zone(zone: Zone) -> String {
    format!("your {}", zone_name(zone))
}

/// Whether the filter says "you own", alone or among its parts.
fn you_own(filter: &Filter) -> bool {
    match filter {
        Filter::Owned(Players::You) => true,
        Filter::All(parts) => parts.iter().any(you_own),
        _ => false,
    }
}
