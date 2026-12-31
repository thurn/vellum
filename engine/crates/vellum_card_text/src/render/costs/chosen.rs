//! The words of a cost that takes chosen objects: "sacrifice two creatures", "tap an untapped
//! artifact you control".

use super::super::Ctx;
use super::super::filters::{Kind, zone_name};
use super::super::words::{color_words, counted, list, number, with_article};
use super::blight::blight_chosen;
use super::exiles;
use crate::cost::{Chosen, CostAction, Measure};
use crate::ids::Zone;
use crate::{CounterKind, Filter, Objects};

impl Ctx {
    /// A cost part that acts on objects its payer chooses: "sacrifice another creature",
    /// "exile a blue card from your hand", "tap any number of untapped creatures you
    /// control with total power 5 or greater".
    pub(super) fn chosen(&mut self, action: CostAction, chosen: Chosen) -> Option<String> {
        if let CostAction::PutCounters(kind, n) = action {
            return self.put_counters(kind, n, chosen);
        }
        if let CostAction::PutXCounters(kind) = action {
            return self.put_x_counters(kind, chosen);
        }
        if let CostAction::RemoveCounter(kind) = action {
            return Some(format!("remove {}", self.counters_among(kind, chosen)?));
        }
        if action == CostAction::RemoveCountersFromOne {
            return Some(format!("remove {}", self.counters_from_one("X", chosen)));
        }
        if action == CostAction::Process {
            return exiles::process(chosen);
        }
        if action == CostAction::PutExiledWithThis {
            return Some(self.exiled_with_this_put(chosen.filter));
        }
        let verb = match action {
            CostAction::Tap => "tap",
            CostAction::Untap => "untap",
            CostAction::Sacrifice => "sacrifice",
            CostAction::ReturnToHand | CostAction::BeamUp { .. } => "return",
            CostAction::Bottom | CostAction::PutOnTop => "put",
            CostAction::Discard => "discard",
            CostAction::Exile | CostAction::ExileAny | CostAction::ExileFromOneGraveyard => "exile",
            CostAction::Reveal | CostAction::RevealChoice | CostAction::RevealChosenOpponent => {
                "reveal"
            }
            CostAction::Choose => "choose",
            CostAction::Exert => "exert",
            CostAction::Unattach => "unattach",
            CostAction::RemoveCounters(..) => "remove counters from",
            CostAction::RemoveCounter(_)
            | CostAction::RemoveCountersFromOne
            | CostAction::PutCounters(..)
            | CostAction::PutXCounters(_)
            | CostAction::Process
            | CostAction::PutExiledWithThis => {
                unreachable!("said by `counters_among`, `put_counters` or `exiles`")
            }
        };
        // "Sacrifice that artifact": the one permanent the trigger kept.
        if chosen.filter == Filter::OneOf(&Objects::TriggeredOn) {
            return Some(format!("{verb} {}", self.triggered_on()));
        }
        // "Sacrifice enchanted creature".
        if chosen.is_host() {
            return Some(format!("{verb} {}", self.attached_to()));
        }
        let kind = match chosen.zone {
            Zone::Stack => Kind::Spell,
            Zone::Battlefield | Zone::Nowhere => Kind::Permanent,
            Zone::Library
            | Zone::Hand
            | Zone::Graveyard
            | Zone::Exile
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command => Kind::Card(None),
        };
        let from = match chosen.zone {
            Zone::Graveyard if action == CostAction::ExileAny => " from a graveyard".to_owned(),
            Zone::Graveyard if action == CostAction::ExileFromOneGraveyard => {
                " from a single graveyard".to_owned()
            }
            Zone::Library | Zone::Graveyard | Zone::Exile => {
                format!(" from your {}", zone_name(chosen.zone))
            }
            Zone::Hand if action != CostAction::Discard => " from your hand".to_owned(),
            Zone::Stack => " you control".to_owned(),
            Zone::Hand
            | Zone::Battlefield
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command => String::new(),
        };
        // "Tap two untapped creatures and/or lands you control": more than one taken from
        // either of two card types.
        if action == CostAction::Tap
            && matches!(chosen.measure, Measure::Count(2..))
            && let Filter::AnyOf(kinds) = chosen.filter
            && kinds.iter().all(|kind| matches!(kind, Filter::Types(_)))
        {
            return Some(format!("tap {}", self.untapped_things(chosen)));
        }
        if let Measure::SharedCreatureType(n) = chosen.measure {
            return Some(self.taps_sharing_a_type(chosen, n));
        }
        let mut noun = self.noun(chosen.filter, kind);
        // "Tap an untapped Ally you control": a player pays with a permanent they control that
        // can still be tapped (see CR 118.3).
        if matches!(
            chosen.measure,
            Measure::Count(_) | Measure::ExactlyX | Measure::AtLeast(0)
        ) {
            if action == CostAction::Tap {
                noun.of_yours("untapped");
            } else if action == CostAction::Untap {
                noun.of_yours("tapped");
            }
        }
        if let Measure::TotalPower(n) = chosen.measure {
            let nouns = noun.plural(kind);
            // Only what is tapped has to be untapped first.
            let nouns = if action == CostAction::Tap {
                format!("untapped {nouns}")
            } else {
                nouns
            };
            return Some(self.total_power(verb, &nouns, chosen.other, n));
        }
        // "Sacrifice up to three permanents", which need not be untapped as those tapped do.
        let up_to = match chosen.measure {
            Measure::UpTo(n) if action == CostAction::Sacrifice => {
                Some(format!("up to {} {}", number(n), noun.plural(kind)))
            }
            _ => None,
        };
        let things = up_to
            .or_else(|| self.one_for_each_kind(chosen, kind))
            .or_else(|| Self::chosen_nouns(chosen, &noun, kind))?;
        if verb == "return" {
            let hand = if chosen.measure == Measure::Count(1) {
                "its owner's hand"
            } else {
                // They are all the payer's, so one owner in the words of the cards.
                "their owner's hand"
            };
            // The filter may already say whose they are: "a tapped creature you control".
            let yours = if super::super::references::mentions_owner(chosen.filter) {
                ""
            } else {
                " you control"
            };
            return Some(format!("{verb} {things}{yours} to {hand}"));
        }
        if action == CostAction::Bottom {
            return Some(format!(
                "{verb} {things}{from} on the bottom of your library"
            ));
        }
        if action == CostAction::PutOnTop {
            return Some(format!("{verb} {things}{from} on top of your library"));
        }
        // "with four or more card types among them" follows where the cards come from.
        let among = match chosen.measure {
            Measure::CardTypes(n) => format!(" with {} or more card types among them", number(n)),
            Measure::TotalManaValue(n) => format!(" with total mana value {n} or greater"),
            Measure::TotalManaValueX => " with total mana value X".to_owned(),
            Measure::ManaSymbols(n, colors) => format!(
                " with {} or more {} mana symbols among their mana costs",
                number(n),
                color_words(colors)
            ),
            Measure::SharedColor(_) => " that share a color".to_owned(),
            Measure::CountOf(amount) => format!(" equal to {}", self.amount(*amount)),
            Measure::Count(_)
            | Measure::TotalPower(_)
            | Measure::ForGeneric(_)
            | Measure::ForGenericX
            | Measure::ForMana
            | Measure::AtLeast(_)
            | Measure::DifferentNames(_)
            | Measure::SameName(_)
            | Measure::SharedCreatureType(_)
            | Measure::SharedCardType(_)
            | Measure::EachOf(_)
            | Measure::UpTo(_)
            | Measure::All
            | Measure::HalfUp
            | Measure::ExactlyX
            // Only evidence of a spell's targets has it, whose words are above.
            | Measure::TargetsManaValue => String::new(),
        };
        Some(format!("{verb} {things}{from}{among}"))
    }

    /// "blight 2" (see CR 701.68a), or "put a +1/+1 counter on a creature you control".
    fn put_counters(&mut self, kind: CounterKind, n: u8, chosen: Chosen) -> Option<String> {
        if chosen == blight_chosen() && kind == CounterKind::MinusOne {
            return Some(format!("blight {n}"));
        }
        let things = self.chosen_things(chosen, Kind::Permanent)?;
        let counters = if n == 1 {
            format!("{} counter", with_article(kind.name()))
        } else {
            format!("{} {} counters", number(n), kind.name())
        };
        Some(format!("put {counters} on {things} you control"))
    }

    /// "a +1/+1 counter from a creature you control", "two +1/+1 counters from among artifacts you
    /// control", or with no kind "six counters from among creatures you control".
    pub(in crate::render) fn counters_among(
        &mut self,
        kind: Option<CounterKind>,
        chosen: Chosen,
    ) -> Option<String> {
        let kind = kind.map_or_else(String::new, |kind| format!("{} ", kind.name()));
        let (counters, single) = match chosen.measure {
            Measure::Count(n) => (
                counted(n, &format!("{kind}counter"), &format!("{kind}counters")),
                n == 1,
            ),
            Measure::ExactlyX => (format!("{} {kind}counters", self.x_among()), false),
            _ => return None,
        };
        if chosen.zone == Zone::Exile {
            return self.permanent_or_suspended(&counters, chosen.filter);
        }
        let permanents = self.noun(chosen.filter, Kind::Permanent);
        if single {
            // "From another creature you control".
            let permanent = if chosen.other {
                format!("another {}", permanents.singular(Kind::Permanent))
            } else {
                permanents.indefinite(Kind::Permanent)
            };
            return Some(format!("{counters} from {permanent} you control"));
        }
        let other = if chosen.other { "other " } else { "" };
        // "From among other artifacts, creatures, and planeswalkers": the kinds are listed with
        // "and", since the counters may come from several of them.
        let permanents = if let Filter::Types(types) = chosen.filter
            && let kinds = super::super::words::types(types)
            && kinds.len() > 1
        {
            let kinds: Vec<String> = kinds.iter().map(|kind| format!("{kind}s")).collect();
            list(&kinds, "and")
        } else {
            permanents.plural(Kind::Permanent)
        };
        let among = format!("{other}{permanents} you control");
        Some(format!("{counters} from among {among}"))
    }

    /// What a cost that taps a number of permanents taps: "two untapped creatures and/or
    /// Treasures you control".
    pub(in crate::render) fn untapped_things(&mut self, chosen: Chosen) -> String {
        let kind = Kind::Permanent;
        let Measure::Count(n) = chosen.measure else {
            unreachable!("the load check accepts only a number of permanents")
        };
        let kinds = if let Filter::AnyOf(kinds) = chosen.filter {
            kinds
        } else {
            &[chosen.filter]
        };
        let nouns: Vec<String> = (kinds.iter())
            .map(|&filter| {
                // "You control" is said once, after the nouns.
                let noun = (self.noun_without_you(filter, kind))
                    .unwrap_or_else(|| self.noun(filter, kind));
                if n == 1 {
                    noun.singular(kind)
                } else {
                    noun.plural(kind)
                }
            })
            .collect();
        let (many, joined) = if n == 1 {
            let one = if chosen.other { "another" } else { "an" };
            (one.to_owned(), nouns.join(" or "))
        } else if chosen.other {
            (format!("{} other", number(n)), nouns.join(" and/or "))
        } else {
            (number(n), nouns.join(" and/or "))
        };
        format!("{many} untapped {joined} you control")
    }

    /// "three other nonland permanents": what an effect offers to have sacrificed, named as a
    /// sacrifice cost names it.
    pub(in crate::render) fn sacrificed_things(&mut self, chosen: Chosen) -> String {
        self.chosen_things(chosen, Kind::Permanent)
            .unwrap_or_default()
    }

    pub(super) fn chosen_things(&mut self, chosen: Chosen, kind: Kind) -> Option<String> {
        let noun = self.noun(chosen.filter, kind);
        (self.one_for_each_kind(chosen, kind)).or_else(|| Self::chosen_nouns(chosen, &noun, kind))
    }

    /// Craft's materials as its reminder text says them: "exile a creature you
    /// control or a creature card from your graveyard", "exile three creatures you control
    /// and/or creature cards from your graveyard".
    pub(super) fn materials(&mut self, chosen: Chosen) -> Option<String> {
        // The keyword line has just named each of them.
        if let Measure::SharedCardType(n) = chosen.measure {
            return Some(format!(
                "exile the {} from among other permanents you control and/or cards from your \
                 graveyard",
                number(n)
            ));
        }
        if let Measure::EachOf(kinds) = chosen.measure {
            let four = number(u8::try_from(kinds.len()).ok()?);
            return Some(format!(
                "exile the {four} from among permanents you control and/or cards in your graveyard"
            ));
        }
        // The materials are never the object the cost is on, which the cost exiles itself.
        let chosen = Chosen {
            other: false,
            ..chosen
        };
        let mut permanents = self.chosen_things(chosen, Kind::Permanent)?;
        // With no type to tell them from the permanent itself, the reminder text says "one or
        // more other permanents you control".
        if let (Measure::AtLeast(n), Filter::Any) = (chosen.measure, chosen.filter) {
            permanents = format!("{} or more other permanents", number(n));
        }
        let card = Kind::Card(None);
        let noun = self.noun(chosen.filter, card);
        Some(if chosen.measure == Measure::Count(1) {
            let card = noun.indefinite(card);
            format!("exile {permanents} you control or {card} from your graveyard")
        } else {
            let cards = noun.plural(card);
            format!("exile {permanents} you control and/or {cards} from your graveyard")
        })
    }
}
