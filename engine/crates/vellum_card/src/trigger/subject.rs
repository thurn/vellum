//! The object a trigger's event is about.

use crate::ChosenKind;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::ids::Zone;

/// The object a trigger's event is about.
#[derive(Clone, Copy, Debug)]
pub enum Subject {
    /// The object the ability is on: "this creature"
    /// ([CR 201.5](https://yawgatog.com/resources/magic-rules/#R2015)): "Text that refers to
    /// the object it's on by name means just that particular object".
    This,
    /// An object the filter accepts, read for the ability's controller: "a creature you
    /// control", "a noncreature spell". [`Filter::Any`] is any object, and what a trigger
    /// says of an event that is about none.
    A(Filter),
    /// An object the filter accepts, excluding the object the ability is on: "another creature".
    Another(Filter),
    /// The permanent the source is attached to: "equipped creature" or "enchanted permanent".
    /// A trigger that looks back sees the attachment just before the event (see CR 603.10a).
    AttachedTo,
    /// A creature that attacks the ability's controller or a planeswalker they control:
    /// "whenever a creature attacks you or a planeswalker you control". Each such attacker
    /// is its own event, so the ability triggers once for each. Revenge of Ravens has it as
    /// an enchantment's triggered ability, and a delayed trigger can have it for a time
    /// ([`super::Trigger::until`]).
    AttackingYouOrYourPlaneswalkers,
    /// The specific object stored by a synthetic delayed ability. The filter supplies
    /// its name in the trigger text, such as "that land".
    Carried(Filter),
    /// The object the ability is on, or another object the filter accepts: "this creature or
    /// another artifact you control", "this creature or another Ally you control". The object
    /// the ability is on matches whatever it is, so Kappa Cannoneer's ability triggers on its
    /// own entering even if it is no longer an artifact. Kappa Cannoneer, Hero of Goma Fada,
    /// Angelic Accord's rally creatures (Tajuru Warcaller). With [`Filter::OneOf`] of
    /// [`Objects::AttachedTo`] it is "this creature or enchanted creature"
    /// ([`Subject::is_this_or_host`]), and of [`Objects::Pair`] "this creature or a creature it's
    /// paired with" ([`Subject::THIS_OR_PARTNER`]).
    ThisOr(Filter),
}

impl Subject {
    /// Whether the filter is only "with the chosen name", which an object in any zone may have. Of
    /// an activated ability it describes a source and not a permanent
    /// ([`super::Trigger::activates_ability_of_the_named`]).
    pub const fn is_the_named(&self) -> bool {
        matches!(self, Subject::A(Filter::Chosen(ChosenKind::CardName)))
    }

    /// Whether the filter is only "a card in a graveyard". Of an activated ability it describes a
    /// card and not a permanent ([`super::Trigger::activates_ability_of_a_graveyard_card`]).
    pub const fn is_a_graveyard_card(&self) -> bool {
        matches!(self, Subject::A(Filter::InZone(Zone::Graveyard)))
    }

    /// Whether this is "this creature or enchanted creature": the object the ability is on, or the
    /// permanent it is attached to. A creature with bestow says it, which is an Aura instead while
    /// it is bestowed ([CR 702.103b]): "As a spell cast bestowed is put onto the stack, it becomes
    /// an Aura enchantment and gains enchant creature." Heliod's Emissary.
    ///
    /// [CR 702.103b]: https://yawgatog.com/resources/magic-rules/#R702103b
    pub const fn is_this_or_host(&self) -> bool {
        matches!(self, Subject::ThisOr(Filter::OneOf(Objects::AttachedTo)))
    }

    /// "This creature or a creature it's paired with": the object the ability is on, or the
    /// creature soulbond has paired it with ([CR 702.95d]): "A creature can be paired with only one
    /// other creature." While it is unpaired, it is the object alone. An event about each of the
    /// two is two events, even if they happen at once (see CR 603.2c). Donna Noble.
    ///
    /// [CR 702.95d]: https://yawgatog.com/resources/magic-rules/#R70295d
    pub const THIS_OR_PARTNER: Subject = Subject::ThisOr(Filter::OneOf(&Objects::Pair));

    /// Whether this is [`Subject::THIS_OR_PARTNER`].
    pub const fn is_this_or_partner(&self) -> bool {
        matches!(self, Subject::ThisOr(Filter::OneOf(Objects::Pair)))
    }

    /// Whether the filter names spells: it has [`Filter::InZone`] of the stack, alone or among its
    /// parts or alternatives, as "a creature you control or a creature spell you control" says of
    /// what becomes a target (Surrak, Elusive Hunter). Any other description means a permanent
    /// ([CR 109.2]): "If a spell or ability uses a description of an object that includes a card
    /// type or subtype, but doesn't refer to a specific zone or include the word 'card,' 'spell,'
    /// 'source,' or 'scheme,' it means a permanent of that card type or subtype on the
    /// battlefield."
    ///
    /// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
    pub fn names_spells(&self) -> bool {
        match self {
            Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) => {
                names_spells(filter)
            }
            Subject::This
            | Subject::AttachedTo
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::Carried(_) => false,
        }
    }
}

fn names_spells(filter: &Filter) -> bool {
    if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        filters.iter().any(names_spells)
    } else {
        *filter == Filter::InZone(Zone::Stack)
    }
}
