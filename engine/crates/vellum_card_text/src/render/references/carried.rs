//! What a triggered ability carries, named by what it was: "it", "those tokens", "those
//! creatures".

use super::super::Ctx;
use super::super::filters::Kind;
use crate::cost::CostAction;
use crate::effect::{Effect, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::trigger::{Subject, TriggerEvent};
use crate::{Reference, ReferenceNoun};

impl Ctx {
    /// What the text calls `one` and `other` together, where it lists neither: "both creatures", the
    /// one that blocked or was blocked and the one on the other side, or a creature "and each other
    /// creature that shares a color with it".
    pub(super) fn pair_by_name(&mut self, one: Objects, other: Objects) -> Option<String> {
        let of_a_block = (self.trigger)
            .is_some_and(|t| matches!(t.event, TriggerEvent::BlocksOrBecomesBlocked { .. }));
        if of_a_block && matches!((one, other), (Objects::Carried, Objects::TriggeredOn)) {
            return Some("both creatures".to_owned());
        }
        // "Whenever this creature blocks a creature, destroy both creatures."
        let blocks = (self.trigger).is_some_and(|t| matches!(t.event, TriggerEvent::Blocks { .. }));
        if blocks && matches!((one, other), (Objects::This, Objects::TriggeredOn)) {
            return Some("both creatures".to_owned());
        }
        self.and_each_other_sharing_a_color(one, other)
            .or_else(|| self.and_all_other_namesakes(one, other))
    }

    /// "That artifact or creature": what the triggering spell targets
    /// ([`Objects::TriggeringSpellTarget`]), named by the types the trigger asks of it.
    pub(super) fn spell_target(&mut self) -> String {
        let filter = self.trigger.and_then(|trigger| match trigger.subject {
            Subject::A(Filter::Targets {
                what: Recipients::Permanents(Objects::All { filter, .. }),
                ..
            }) => Some(*filter),
            _ => None,
        });
        let types = match filter {
            Some(Filter::All(parts)) => {
                (parts.iter().copied()).find(|part| matches!(part, Filter::Types(_)))
            }
            other => other,
        };
        let noun = types.map_or_else(
            || "permanent".to_owned(),
            |types| self.noun(types, Kind::Permanent).singular(Kind::Permanent),
        );
        format!("that {noun}")
    }

    /// "That Archer": the source of the damage the trigger is about
    /// ([`Objects::TriggeredDealer`]), named by the first word the trigger has for it.
    pub(super) fn damage_dealer(&mut self) -> String {
        let filter = self.trigger.and_then(|trigger| match trigger.subject {
            Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) => Some(filter),
            _ => None,
        });
        let kind = match filter {
            Some(Filter::All(parts)) => (parts.iter().copied())
                .find(|part| matches!(part, Filter::SubtypeWord(_) | Filter::Types(_))),
            other => other.filter(|filter| *filter != Filter::Any),
        };
        let noun = match kind {
            // Only a spell is a source on the stack.
            Some(Filter::InZone(crate::Zone::Stack)) => "spell".to_owned(),
            Some(kind) => self.noun(kind, Kind::Permanent).singular(Kind::Permanent),
            None => "source".to_owned(),
        };
        format!("that {noun}")
    }

    /// "That creature's", of the permanent dealt the damage, where "its" would be the source's.
    pub(super) fn damaged_possessive(&mut self) -> Option<String> {
        let trigger = self
            .trigger
            .filter(|trigger| matches!(trigger.subject, Subject::A(_) | Subject::Another(_)))?;
        let TriggerEvent::DealsDamage {
            to: crate::DealtTo::Permanent(filter),
            ..
        } = trigger.event
        else {
            return None;
        };
        let noun = self
            .noun(*filter, Kind::Permanent)
            .singular(Kind::Permanent);
        Some(format!("that {noun}'s"))
    }

    /// How a carried object is named once the carried tokens are known: "it", "them",
    /// "that creature" or "that card".
    pub(super) fn carried_reference(&self) -> String {
        if self.carried_object() == Some(Objects::CreatedThisWay) {
            return "all tokens created this way".to_owned();
        }
        if let Some(attached) = self.attached_noun() {
            return attached.to_owned();
        }
        if let Some(sacrificed) = &self.carried_sacrificed {
            return format!("that {sacrificed}");
        }
        if (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::ReturnedByThis) {
            return "it".to_owned();
        }
        if self.carried_cast_spell {
            return "that spell".to_owned();
        }
        // "You may play those cards", those exiled from one library.
        if (self.trigger)
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::ExiledFromLibrary { .. }))
        {
            return "those cards".to_owned();
        }
        if self.carries_entrants()
            || self
                .trigger
                .is_some_and(|trigger| trigger.is_batched_exile() || trigger.is_batched_dies())
        {
            return "them".to_owned();
        }
        // "Exile those tokens when this creature leaves the battlefield."
        let leaves = (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::Leaves);
        // "Return that card and the sacrificed card to the battlefield."
        if let Some(Objects::And(Objects::Target(_), Objects::Paid(CostAction::Sacrifice))) =
            self.carried_object()
        {
            return "that card and the sacrificed card".to_owned();
        }
        match self.carried_tokens_plural {
            Some(false) if leaves => "that token",
            Some(true) if leaves => "those tokens",
            Some(false) if self.carried_the_tokens => "the token",
            Some(true) if self.carried_the_tokens => "the tokens",
            Some(false) => "it",
            Some(true) => "them",
            // "Choose target creature. Whenever you attack this turn, ... that creature."
            None if self
                .trigger
                .is_some_and(super::super::phases::attacks_later)
                && matches!(self.carried_object(), Some(Objects::Target(_))) =>
            {
                "that creature"
            }
            None if self.carries_attackers() => "those creatures",
            None if self.carries_dealers() || self.carries_opposing() => "those creatures",
            // "Those cards", where the card says so of what it exiled.
            None if self.carried_exiled
                && self.wording.is_some_and(|wording| {
                    let those = Reference::That(ReferenceNoun::Card);
                    wording.references().iter().any(|&(_, word)| word == those)
                }) =>
            {
                "those cards"
            }
            // "Destroy that permanent", where the card says so of what its ability carries.
            None if self.wording.is_some_and(|wording| {
                let that = Reference::That(ReferenceNoun::Permanent);
                wording.references().iter().any(|&(_, word)| word == that)
            }) =>
            {
                "that permanent"
            }
            None if self.carried_exiled => "the exiled cards",
            None if self.carried_milled => "those creatures",
            // "Exile this creature. Return it", "Target creature gets +2/+2. Sacrifice it".
            None if matches!(
                self.carried_object(),
                Some(Objects::This | Objects::Target(_))
            ) =>
            {
                "it"
            }
            None if self.carried_noun() == "creature" => "that creature",
            None if self.carried_noun() == "artifact" => "that artifact",
            None => "that card",
        }
        .to_owned()
    }

    /// Whether the trigger is about a declaration of attackers, so that what it carries is
    /// those attackers: "whenever one or more creatures attack you, those creatures ...".
    pub(in super::super) fn carries_attackers(&self) -> bool {
        self.trigger
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::PlayerAttacks(_)))
    }

    /// Whether the trigger is about creatures that dealt combat damage together, so that what it
    /// carries is those creatures.
    pub(in super::super) fn carries_dealers(&self) -> bool {
        self.trigger
            .is_some_and(|trigger| trigger.event == TriggerEvent::CombatDamageBatchOrBattle)
    }

    /// "Those Dragons": the creatures that dealt the combat damage, by the word the trigger has for
    /// them ([`Ctx::carries_dealers`]).
    pub(in super::super) fn those_dealers(&mut self) -> Option<String> {
        let trigger = self.trigger.filter(|_| self.carries_dealers())?;
        let Subject::A(filter) = trigger.subject else {
            return None;
        };
        let dealers = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        let dealers = dealers.strip_suffix(" you control").unwrap_or(&dealers);
        Some(format!("those {dealers}"))
    }

    /// "You may return one of those Dragons to its owner's hand", of the creatures that dealt the
    /// combat damage.
    pub(in super::super) fn dealer_return(
        &mut self,
        player: Players,
        optional: bool,
        bounce: &Effect,
    ) -> Option<String> {
        if !matches!(bounce, Effect::ReturnToHand(Objects::Those)) {
            return None;
        }
        let those = self.those_dealers()?;
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.may |= optional;
        Some(self.clause(player, ("return", "returns"), |_| {
            format!("one of {those} to its owner's hand")
        }))
    }

    /// Whether the trigger is about all the creatures on the other side of a block, so that what
    /// it carries is those creatures: "blocks or becomes blocked by one or more creatures".
    fn carries_opposing(&self) -> bool {
        self.trigger
            .is_some_and(|trigger| trigger.event == TriggerEvent::BlocksOrBecomesBlockedOnce)
    }

    /// "You may exile one of those creatures", of the creatures on the other side of a block.
    pub(in super::super) fn opposing_exile(
        &mut self,
        choose: &Effect,
        exile: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player,
                among: Objects::Carried,
                optional,
                hidden: false,
                ..
            },
            Effect::Exile(Objects::Those) | Effect::ExileLinked(Objects::Those),
        ) = (choose, exile)
        else {
            return None;
        };
        if !self.carries_opposing() {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.may |= optional;
        Some(self.clause(player, ("exile", "exiles"), |_| {
            "one of those creatures".to_owned()
        }))
    }

    /// Whether the trigger is about permanents that entered together, so that what it carries is
    /// all of them: "whenever one or more tokens enter, for each of them, ...".
    pub(in crate::render) fn carries_entrants(&self) -> bool {
        self.trigger.is_some_and(crate::Trigger::is_batched_entry)
    }
}
