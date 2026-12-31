//! Naming the object a cost took: "the sacrificed creature", "the exiled creature", "the
//! discarded card" (see CR 608.2k).

use super::super::Ctx;
use crate::CounterKind;
use crate::ability::AbilityKind;
use crate::characteristics::Types;
use crate::cost::{CostAction, CostPart};
use crate::effect::Objects;
use crate::filter::Filter;
use crate::ids::Zone;

/// What a cost did it to, such as "the sacrificed permanent" or "the discarded card"
/// ([CR 608.2k](https://yawgatog.com/resources/magic-rules/#R6082k)).
pub(in crate::render) fn paid_object(action: CostAction) -> &'static str {
    match action {
        CostAction::Tap => "the tapped permanent",
        CostAction::Untap => "the untapped permanent",
        CostAction::Sacrifice => "the sacrificed permanent",
        CostAction::ReturnToHand | CostAction::BeamUp { .. } => "the returned permanent",
        CostAction::Bottom => "the permanent put into a library",
        CostAction::PutOnTop => "the card put on top of a library",
        CostAction::Discard => "the discarded card",
        CostAction::Exile | CostAction::ExileAny | CostAction::ExileFromOneGraveyard => {
            "the exiled card"
        }
        CostAction::Reveal => "the revealed card",
        CostAction::RevealChoice => "the creature type you chose",
        CostAction::RevealChosenOpponent => "the player you chose",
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

/// Trims qualifiers Oracle omits when referring back to a paid permanent ("nontoken creature"
/// becomes "creature"; an exiled "artifact creature" becomes "creature").
fn paid_permanent_noun(action: CostAction, noun: &str) -> &str {
    let noun = ["nontoken ", "colorless "]
        .iter()
        .fold(noun, |noun, said| noun.strip_prefix(said).unwrap_or(noun));
    let noun = noun.strip_suffix(" you control").unwrap_or(noun);
    // "Sacrifice a Goblin creature: ... the sacrificed creature's power."
    if action == CostAction::Sacrifice && noun.ends_with(" creature") {
        return "creature";
    }
    if action == CostAction::Exile && noun == "artifact creature" {
        "creature"
    } else {
        noun
    }
}

impl Ctx {
    /// Whether the spell's additional cost is "discard X cards", whose effect speaks of all of them.
    pub(in crate::render) fn discards_x(&self) -> bool {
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
    #[allow(clippy::too_many_lines, reason = "one arm per action")]
    pub(in crate::render) fn paid_noun(&mut self, action: CostAction) -> String {
        // "Sacrifice this artifact and any number of creatures you control" put cards in graveyards.
        if action == CostAction::Sacrifice
            && self
                .ability
                .is_some_and(|a| a.cost().sacrifices_this_and_others())
        {
            return format!("{} and those creature cards", self.this);
        }
        // "Sacrifice up to three permanents" took "the sacrificed permanents".
        if action == CostAction::Sacrifice
            && self.ability.is_some_and(|a| a.cost().sacrifices_up_to())
            && let Some(filter) = self.paid_noun_filter(action)
        {
            let kind = super::super::filters::Kind::Permanent;
            let nouns = self.noun(filter, kind).plural(kind);
            let nouns = paid_permanent_noun(action, &nouns);
            return format!("the sacrificed {nouns}");
        }
        // "Exile any number of black cards ...: Copy those exiled cards."
        if (self.ability).is_some_and(|ability| ability.cost().exiles_by_symbols()) {
            return "those exiled cards".to_owned();
        }
        // "Exile a spell you control: ... the exiled spell's mana value."
        let from_stack = |part: &CostPart| matches!(part, CostPart::Chosen(CostAction::Exile, chosen) if chosen.zone == Zone::Stack);
        if action == CostAction::Exile
            && (self.ability).is_some_and(|ability| ability.cost().parts().iter().any(from_stack))
        {
            return "the exiled spell".to_owned();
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
        // "{X}, {T}: Create a token that's a copy of a card you exiled with cards named Caller of
        // the Untamed": the card chosen as X is announced, named by the effect alone.
        if action == CostAction::Choose
            && let Some(filter) = (self.ability)
                .and_then(|a| (a.cost().parts().iter()).find_map(CostPart::exiled_cards_chosen))
        {
            let kind = super::super::filters::Kind::Card(None);
            let noun = self.noun(filter, kind).singular(kind);
            return super::super::words::with_article(&noun);
        }
        if action == CostAction::Choose && self.face.is_some_and(chooses_or_reveals) {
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
            let kind = super::super::filters::Kind::Permanent;
            let noun = self.noun(*filter, kind).singular(kind);
            return format!("that {noun}");
        }
        let filter = self.paid_noun_filter(action);
        // "Sacrifice enchanted creature": afterwards "the sacrificed creature".
        if let (Some(verb), Some(Filter::OneOf(Objects::AttachedTo))) =
            (base.strip_suffix(" permanent"), filter)
        {
            let host = self.attached_to();
            let noun = host.strip_prefix("enchanted ").unwrap_or("permanent");
            return format!("{verb} {noun}");
        }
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
                let kind = super::super::filters::Kind::Permanent;
                let noun = self.noun(filter, kind).singular(kind);
                let noun = paid_permanent_noun(action, &noun);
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

    fn paid_noun_filter(&self, action: CostAction) -> Option<Filter> {
        let ability = self.ability?;
        let taken = |part: &CostPart| {
            if let CostPart::Chosen(taken, chosen) = part
                && *taken == action
            {
                Some(chosen.filter)
            } else {
                None
            }
        };
        // A spell's own additional cost: "As an additional cost to cast this spell,
        // sacrifice a creature."
        let mut additional = self
            .face
            .filter(|_| ability.kind() == AbilityKind::Spell)
            .into_iter()
            .flat_map(|face| face.additional_cost);
        // A replacement as a spell's permanent enters reads what the spell's own keyword
        // cost took: web-slinging's "the returned creature".
        let keyed = self
            .face
            .filter(|_| ability.replacement().is_some())
            .into_iter()
            .flat_map(|face| face.casting)
            .flat_map(|option| option.parts());
        // Only the card type of the keyword's object is said, not that it was tapped.
        ability
            .cost()
            .parts()
            .iter()
            .find_map(taken)
            .or_else(|| additional.find_map(taken))
            .or_else(|| keyed.filter_map(taken).find_map(card_type))
    }
}

/// Whether an additional cost of `face` takes either a creature the player chooses or a card they
/// reveal: "the creature you chose or the card you revealed".
fn chooses_or_reveals(face: &crate::Face) -> bool {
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
}
