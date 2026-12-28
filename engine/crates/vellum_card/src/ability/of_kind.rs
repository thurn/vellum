//! What only one kind of ability has, in one field of [`Ability`]: a triggered ability's
//! trigger, a static ability's continuous effect, a replacement ability's replacement, or a
//! mana ability's terms. The builders and readers of each are here.

use super::{Ability, AbilityKind, NEEDY};
use crate::continuous::{LayerSpec, ManaChange, Replacement};
use crate::effect::{Amount, Condition, Effect};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::mana::ManaRestriction;
use crate::trigger::Trigger;

mod each_turn;
mod kinds;
mod mulligan;
mod spend_only;
pub use each_turn::EachTurnCast;
pub(super) use kinds::{HandAction, OfKind};

/// An action a player may take with a card from their opening hand before the first turn
/// ([`Ability::opening_hand`]): "If this card is in your opening hand, you may begin the game
/// with it on the battlefield", or "you may reveal this card from your opening hand. If you
/// do, ...".
#[derive(Clone, Copy, Debug)]
pub struct OpeningHand {
    /// A condition the action is offered under, read for the card's owner as "you" before the
    /// first turn, as "and you're not the starting player" says.
    pub only_if: Option<&'static Condition>,
    /// What taking the action does, with the card as "this" and its owner as "you".
    pub action: &'static Effect,
}

/// "This ability costs `mana` less to activate if `condition`"
/// ([`Ability::costs_less_mana_if`]).
#[derive(Clone, Copy, Debug)]
pub struct ActivationReduction {
    pub mana: crate::ManaCost,
    pub condition: Condition,
}

impl OfKind {
    /// The control and spending restrictions of a mana ability.
    const fn mana(self) -> (Option<&'static Filter>, Option<&'static ManaRestriction>) {
        match self {
            OfKind::Mana(filter, spend) => (filter, spend),
            OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..) => (None, None),
        }
    }
}

impl Ability {
    /// "You can't spend mana to cast this spell." The restriction applies as it is cast,
    /// including when it is cast for an alternative cost.
    pub const fn cant_spend_mana() -> Ability {
        Ability {
            of_kind: OfKind::CantSpendMana,
            zones: ZoneSet::STACK,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// Whether this is a spell's restriction on spending mana to cast it.
    pub const fn forbids_spending_mana(&self) -> bool {
        matches!(self.of_kind, OfKind::CantSpendMana)
    }

    /// "You may cast this card from your graveyard." The graveyard is the only zone where the
    /// engine looks for this ability. For "from exile", write [`crate::CastingOption::FromExile`].
    /// Cast it using its normal costs and timing. Use [`Ability::only_if`] to restrict the
    /// permission to positions where a condition holds.
    pub const fn cast_self_from(zone: Zone) -> Ability {
        assert!(
            matches!(zone, Zone::Graveyard),
            "only a graveyard is searched for this ability: use `CastingOption::FromExile`"
        );
        Ability {
            of_kind: OfKind::CastSelfFrom(zone),
            zones: ZoneSet::of(zone),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The zone from which this ability permits casting its own card.
    pub const fn self_cast_zone(&self) -> Option<Zone> {
        match self.of_kind {
            OfKind::CastSelfFrom(zone) => Some(zone),
            OfKind::None
            | OfKind::PlaySelfFrom(_)
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..) => None,
        }
    }

    /// "Channel — [mana], Discard this card: [effect]."
    pub const fn channel(mana: crate::ManaCost) -> Ability {
        Ability {
            of_kind: OfKind::Channel(None),
            ..Ability::activated(crate::Cost::of(mana, &[crate::CostPart::DISCARD])).in_hand()
        }
    }

    /// Whether the ability's Oracle text labels it Channel.
    pub const fn is_channel(&self) -> bool {
        matches!(self.of_kind, OfKind::Channel(_))
    }

    /// "This ability costs {4}{B} less to activate if [condition]": the mana, symbols and all,
    /// that `reduction` takes off this activation's cost while its condition holds as the
    /// activation begins. A symbol the cost has none of takes generic mana ([CR 118.7b]): "If a
    /// cost is reduced by an amount of colored or colorless mana, but the cost doesn't require
    /// mana of that type, the cost is reduced by that amount of generic mana."
    ///
    /// [CR 118.7b]: https://yawgatog.com/resources/magic-rules/#R1187b
    #[must_use]
    pub const fn costs_less_mana_if(self, reduction: &'static ActivationReduction) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated)
                && matches!(self.of_kind, OfKind::None | OfKind::CostLessIf(_)),
            "an activated ability that uses no other kind-specific data"
        );
        Ability {
            of_kind: OfKind::CostLessIf(reduction),
            ..self
        }
    }

    /// The mana its cost is reduced by on a condition ([`Ability::costs_less_mana_if`]).
    #[inline]
    pub const fn mana_reduction(&self) -> Option<&'static ActivationReduction> {
        if let OfKind::CostLessIf(reduction) = self.of_kind {
            Some(reduction)
        } else {
            None
        }
    }

    /// "This ability costs {1} less to activate if it targets a creature with power 3 or
    /// less": `generic` mana less if one of its targets is a permanent that `filter` accepts.
    /// The targets are chosen before the total cost is found
    /// ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f)): "The player determines
    /// the total cost of the spell."
    #[must_use]
    pub const fn costs_less_if_targets(self, generic: u8, filter: &'static Filter) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated) && matches!(self.of_kind, OfKind::None),
            "an activated ability that uses no other kind-specific data"
        );
        let ability = Ability {
            of_kind: OfKind::CostLessIfTarget(generic, filter),
            ..self
        };
        ability.flagged(super::AIMED_REDUCTION, true)
    }

    /// The generic mana and the filter of [`Ability::costs_less_if_targets`].
    #[inline]
    pub const fn target_reduction(&self) -> Option<(u8, &'static Filter)> {
        if let OfKind::CostLessIfTarget(generic, filter) = self.of_kind {
            Some((generic, filter))
        } else {
            None
        }
    }

    /// Reduces the generic mana in this activation's cost by the given amount.
    #[must_use]
    pub const fn costs_less_by(self, amount: &'static Amount) -> Ability {
        assert!(matches!(self.kind, AbilityKind::Activated));
        let of_kind = if self.is_channel() {
            OfKind::Channel(Some(amount))
        } else {
            assert!(
                matches!(self.of_kind, OfKind::None | OfKind::CostLessBy(_)),
                "this ability already uses its kind-specific data"
            );
            OfKind::CostLessBy(amount)
        };
        // Settled as the definition compiles: the engine asks at every priority.
        let aimed = amount.needs_a_resolution();
        Ability { of_kind, ..self }.flagged(super::AIMED_REDUCTION, aimed)
    }

    /// The amount of generic mana this activation's cost is reduced by.
    pub const fn cost_reduction(&self) -> Option<&'static Amount> {
        match self.of_kind {
            OfKind::CostLessBy(amount) => Some(amount),
            OfKind::Channel(amount) => amount,
            OfKind::None
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..) => None,
        }
    }

    /// "While you're searching your library, you may cast this card from your library."
    /// This static ability works in the library ([CR 113.6b]): "An ability that states
    /// which zones it functions in functions only from those zones." It allows only the
    /// owner searching their own library to cast this card, before finding a card. The cast
    /// card leaves the library. The search continues with the remaining cards in their
    /// existing order until the effect shuffles.
    ///
    /// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
    pub const fn cast_while_searching() -> Ability {
        Ability {
            of_kind: OfKind::CastWhileSearching,
            zones: ZoneSet::of(Zone::Library),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "If this card is in your opening hand, you may [take `opening.action`]" ([CR 103.6]):
    /// "Some cards allow a player to take actions with them from their opening hand. Once the
    /// mulligan process (see rule 103.5) is complete, the starting player may take any such
    /// actions in any order. Then each other player in turn order may do the same." The action
    /// is the ability's body, carried out with no stack entry and the card in its owner's hand
    /// as its source, and its condition is `opening.only_if`. The ability works in no zone:
    /// the rules read it of the cards in the opening hands, once, before the first turn.
    ///
    /// [CR 103.6]: https://yawgatog.com/resources/magic-rules/#R1036
    pub const fn opening_hand(opening: &'static OpeningHand) -> Ability {
        let needy = match opening.action.needs() {
            Some(objects) => !objects.needs_a_resolution(),
            None => false,
        };
        Ability {
            of_kind: OfKind::OpeningHand(HandAction::AfterMulligans),
            zones: ZoneSet::NONE,
            body: crate::Behavior::Data(opening.action),
            condition: opening.only_if,
            ..Ability::of(AbilityKind::Static)
        }
        .flagged(NEEDY, needy)
    }

    /// Whether it acts from an opening hand, kept or not ([`Ability::opening_hand`],
    /// [`Ability::any_time_you_could_mulligan`]).
    pub const fn acts_from_opening_hand(&self) -> bool {
        matches!(self.of_kind, OfKind::OpeningHand(_))
    }

    /// The action of an ability that acts from an opening hand ([`Ability::opening_hand`]),
    /// and the condition it is offered under.
    pub const fn opening_hand_action(&self) -> Option<OpeningHand> {
        match self.of_kind {
            OfKind::OpeningHand(HandAction::AfterMulligans) => match self.body {
                crate::Behavior::Data(action) => Some(OpeningHand {
                    only_if: self.condition,
                    action,
                }),
                crate::Behavior::Custom(_) => None,
            },
            OfKind::OpeningHand(HandAction::InsteadOfMulligan)
            | OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..) => None,
        }
    }

    /// "Once during each of your turns, you may cast a [spell `spells` accepts] from your
    /// graveyard." A static ability of a permanent: its controller may cast a card they own
    /// from their graveyard, with the usual timing and costs, once in each of their turns for
    /// each permanent with the ability. The filter is read of the spell as it would be cast,
    /// with the value of X chosen. A spell cast from the graveyard under another permission,
    /// such as flashback, leaves the permission unused. Lurrus of the Dream-Den and Karador,
    /// Ghost Chieftain have it.
    pub const fn cast_from_graveyard_each_turn(spells: &'static Filter) -> Ability {
        Ability {
            of_kind: OfKind::CastFromGraveyard(spells, None),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "During each of your turns, you may play a land and cast a permanent spell of each permanent
    /// type from your graveyard.": a static ability of a permanent, whose controller may in each of
    /// their turns, for each permanent with the ability, play one land card and cast one spell of
    /// each other permanent type ([CR 110.4]): "There are six permanent types: artifact, battle,
    /// creature, enchantment, land, and planeswalker." A spell with several of the types is cast as
    /// one of them, which its caster chooses. The usual timing, costs and land plays apply.
    /// Muldrotha, the Gravetide.
    ///
    /// [CR 110.4]: https://yawgatog.com/resources/magic-rules/#R1104
    pub const PLAY_FROM_GRAVEYARD_EACH_TYPE: Ability = Ability {
        of_kind: OfKind::PlayFromGraveyardEachType,
        ..Ability::of(AbilityKind::Static)
    };

    /// Whether this is [`Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE`].
    pub const fn grants_each_type_from_graveyard(&self) -> bool {
        matches!(self.of_kind, OfKind::PlayFromGraveyardEachType)
    }

    /// The spells a permission to cast from a graveyard once each turn for their own costs accepts
    /// ([`Ability::cast_from_graveyard_each_turn`], [`Ability::play_from_graveyard_each_turn`], and
    /// [`Ability::cast_from_graveyard_each_turn_paying`] with no parts).
    pub const fn graveyard_cast(&self) -> Option<&'static Filter> {
        match self.of_kind {
            OfKind::CastFromGraveyard(spells, _) => Some(spells),
            OfKind::PlayFromGraveyard(play, _) => Some(&play.spells),
            OfKind::CastFromGraveyardPaying(terms) if terms.parts.is_empty() => Some(&terms.spells),
            OfKind::PlayFromGraveyardEachType
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::BandsWithOther(_)
            | OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..) => None,
        }
    }

    /// "Bands with other [creatures `quality` accepts]" ([CR 702.22c]): "They may also declare
    /// that one or more attacking [quality] creatures with “bands with other [quality]” and any
    /// number of other attacking [quality] creatures are all in a band." The same quality
    /// decides who assigns combat damage ([CR 702.22j]): an attacker blocked by a creature
    /// that has this ability and passes `quality` and by another creature that passes it has
    /// its damage assigned by the defending player, and [CR 702.22k] says the same of a
    /// blocker for the active player.
    ///
    /// It is a form of banding ([CR 702.22b]): "If an effect causes a permanent to lose
    /// banding, the permanent loses all “bands with other” abilities as well." It is an
    /// ability of its own, not a keyword bit, so that a face can print it, grant it
    /// ([`crate::Modification::Grant`]) and lose it with its other abilities in layer 6.
    ///
    /// [CR 702.22b]: https://yawgatog.com/resources/magic-rules/#R70222b
    /// [CR 702.22c]: https://yawgatog.com/resources/magic-rules/#R70222c
    /// [CR 702.22j]: https://yawgatog.com/resources/magic-rules/#R70222j
    /// [CR 702.22k]: https://yawgatog.com/resources/magic-rules/#R70222k
    pub const fn bands_with_other(quality: &'static Filter) -> Ability {
        Ability {
            of_kind: OfKind::BandsWithOther(quality),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The quality of a "bands with other" ability ([`Ability::bands_with_other`]).
    pub const fn bands_with(&self) -> Option<&'static Filter> {
        match self.of_kind {
            OfKind::BandsWithOther(quality) => Some(quality),
            OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..) => None,
        }
    }

    /// Whether this ability permits casting this card from its owner's library while they search.
    pub const fn permits_cast_while_searching(&self) -> bool {
        matches!(self.of_kind, OfKind::CastWhileSearching) && self.zones.contains(Zone::Library)
    }

    /// "Activate only if you control a [permanent `filter` accepts]" (CR 602.5), of a mana
    /// ability that makes one mana. One that makes several takes a condition instead
    /// ([`Ability::only_if`]): its permanent may also make one mana of the same color, and the
    /// plain mana options, which name only a permanent and a color, can't tell the two apart.
    ///
    /// # Panics
    ///
    /// If this is not a mana ability, or it makes more than one mana.
    #[must_use]
    pub const fn if_you_control(self, filter: &'static Filter) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Mana),
            "only a mana ability is restricted by what you control"
        );
        assert!(
            self.produces().amount <= 1,
            "a mana ability that makes several mana says what you must control with `only_if`"
        );
        let spend = self.spend();
        Ability {
            of_kind: OfKind::Mana(Some(filter), spend),
            ..self
        }
    }

    /// "Spend this mana only to [`restriction`'s spells], and [its rider]" ([CR 106.6]): "Some
    /// spells or abilities that produce mana restrict how that mana can be spent, have an
    /// additional effect that affects the spell or ability that mana is spent on", of a mana
    /// ability.
    ///
    /// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
    #[must_use]
    pub const fn spent_only(self, restriction: &'static ManaRestriction) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Mana),
            "only a mana ability's mana is restricted"
        );
        let only_if_you_control = self.only_if_you_control();
        Ability {
            of_kind: OfKind::Mana(only_if_you_control, Some(restriction)),
            ..self
        }
    }

    /// Changes what a triggered ability listens to, keeping its effect and restrictions.
    /// Used when comparing a definition to one with a different trigger.
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability.
    #[must_use]
    pub const fn with_trigger(self, trigger: &'static Trigger) -> Self {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        Self {
            of_kind: OfKind::Trigger(trigger),
            ..self
        }
    }

    /// A triggered ability: what it triggers on.
    #[inline]
    pub const fn trigger(&self) -> Option<&'static Trigger> {
        match self.of_kind {
            OfKind::Trigger(trigger) => Some(trigger),
            OfKind::Rebound => Some(&super::keywords::REBOUND_TRIGGER),
            OfKind::Echo => Some(&super::keywords::ECHO_TRIGGER),
            OfKind::Recover => Some(&super::keywords::RECOVER_TRIGGER),
            OfKind::UnearthExile => Some(&super::keywords::UNEARTH_EXILE_TRIGGER),
            OfKind::Firebending => Some(&Trigger::ATTACKS),
            OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Layer(_)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::CastSelfUsing(..) => None,
        }
    }

    /// A replacement ability: what it replaces and how; `None` for any other kind.
    #[inline]
    pub const fn replacement(&self) -> Option<&'static Replacement> {
        match self.of_kind {
            OfKind::Replacement(replacement) => Some(replacement),
            OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..) => None,
        }
    }

    /// A permanent's mana-changing ability ([`Ability::mana_change`]); `None` for any other kind.
    #[inline]
    pub const fn changes_mana(&self) -> Option<&'static ManaChange> {
        match self.of_kind {
            OfKind::ManaChange(change) => Some(change),
            OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::Replacement(_)
            | OfKind::Mana(..)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..) => None,
        }
    }

    /// A static ability: the continuous effect it generates.
    #[inline]
    pub const fn layer(&self) -> Option<&'static LayerSpec> {
        match self.of_kind {
            OfKind::Layer(layer) => Some(layer),
            OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..) => None,
        }
    }

    /// A mana ability: what its controller must control to activate it
    /// ([`Ability::if_you_control`]).
    #[inline]
    pub const fn only_if_you_control(&self) -> Option<&'static Filter> {
        self.of_kind.mana().0
    }

    /// A mana ability: what the mana it makes may be spent on, and what it does to the spell
    /// it pays for ([`Ability::spent_only`]).
    #[inline]
    pub const fn spend(&self) -> Option<&'static ManaRestriction> {
        self.of_kind.mana().1
    }
}
