//! Which filters ask what an ability's source, what that is attached to, or the object it
//! carries, dealt damage to this turn.

use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Filter {
    /// Whether it names spells, itself or as one of several kinds of object: the "spell" of "a
    /// Giant, Wizard, or spell you controlled". A filter that names none is of permanents (see
    /// CR 109.2).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter names no zone"
    )]
    pub const fn names_spells(&self) -> bool {
        match self {
            Filter::InZone(Zone::Stack) => true,
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].names_spells() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

    /// Whether it asks what the ability's source dealt damage to
    /// ([`Filter::DealtDamageByThisThisTurn`]).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about what the source damaged"
    )]
    pub const fn reads_damaged_by(&self) -> bool {
        match self {
            Filter::DealtDamageByThisThisTurn => true,
            Filter::Not(filter) => filter.reads_damaged_by(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_damaged_by() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

    /// "Dealt damage by that creature", of the creature a delayed ability carries
    /// ([`crate::Objects::Carried`]): a permanent to which that object dealt damage this turn, in
    /// combat or not, before or after the ability was created. Read only by the subject of a
    /// delayed "dies" trigger that lasts the turn, made with
    /// [`crate::effect::build::delay_with`]. The damage counts when the creature that dealt it has
    /// left since. A creature that left and returned is a new object ([CR 400.7]): "An object that
    /// moves from one zone to another becomes a new object with no memory of, or relation to, its
    /// previous existence." Touch of Moonglove. A spell that carries itself
    /// ([`crate::Objects::This`]) says "dealt damage this way". Reckless Blaze.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    pub const DEALT_DAMAGE_BY_CARRIED: Filter =
        Filter::DealtDamageByMatchingThisTurn(&Filter::OneOf(&Objects::Carried));

    /// "Dealt damage by the targeted creature", of the first target of a resolved ability: a
    /// permanent to which that object dealt damage this turn, as [`Filter::DEALT_DAMAGE_BY_CARRIED`]
    /// says of a carried one, also once either the target or the ability's source has left. Read
    /// by [`Replacement::DIES_DAMAGED_BY_TARGET`],
    /// [`crate::RuleChange::DAMAGED_BY_TARGET_CANT_REGENERATE`] and a set that a resolution finds.
    /// Runesword.
    ///
    /// [`Replacement::DIES_DAMAGED_BY_TARGET`]: crate::Replacement::DIES_DAMAGED_BY_TARGET
    pub const DEALT_DAMAGE_BY_TARGET: Filter = Filter::DealtDamageByMatchingThisTurn(
        &Filter::OneOf(&Objects::Target(crate::SpecIx::new(0))),
    );

    /// Whether it is [`Filter::DEALT_DAMAGE_BY_TARGET`] itself.
    pub const fn is_dealt_damage_by_target(&self) -> bool {
        matches!(
            self,
            Filter::DealtDamageByMatchingThisTurn(Filter::OneOf(Objects::Target(_)))
        )
    }

    /// Whether it is [`Filter::DEALT_DAMAGE_BY_CARRIED`] or [`Filter::DEALT_DAMAGE_BY_TARGET`], which
    /// are answered by the one object an effect keeps.
    pub const fn is_dealt_damage_by_kept(&self) -> bool {
        self.is_dealt_damage_by_carried() || self.is_dealt_damage_by_target()
    }

    /// Whether it is [`Filter::DEALT_DAMAGE_BY_CARRIED`] itself.
    pub const fn is_dealt_damage_by_carried(&self) -> bool {
        matches!(
            self,
            Filter::DealtDamageByMatchingThisTurn(Filter::OneOf(Objects::Carried))
        )
    }

    /// Whether it asks what the object that an effect keeps dealt damage to
    /// ([`Filter::is_dealt_damage_by_kept`]).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about what a carried object damaged"
    )]
    pub const fn reads_damaged_by_carried(&self) -> bool {
        match self {
            Filter::DealtDamageByMatchingThisTurn(_) => self.is_dealt_damage_by_kept(),
            Filter::Not(filter) => filter.reads_damaged_by_carried(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_damaged_by_carried() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

    /// "Dealt damage by equipped creature", of the permanent that the ability's source is attached
    /// to ([`crate::Objects::AttachedTo`]) as the question is asked: a permanent to which that
    /// object dealt damage this turn, in combat or not, whatever the source was attached to then.
    /// Read only by the subject of a "dies" trigger. Unscythe, Killer of Kings.
    pub const DEALT_DAMAGE_BY_HOST: Filter =
        Filter::DealtDamageByMatchingThisTurn(&Filter::OneOf(&Objects::AttachedTo));

    /// Whether it is [`Filter::DEALT_DAMAGE_BY_HOST`] itself.
    pub const fn is_dealt_damage_by_host(&self) -> bool {
        matches!(
            self,
            Filter::DealtDamageByMatchingThisTurn(Filter::OneOf(Objects::AttachedTo))
        )
    }

    /// Whether it is [`Filter::DEALT_DAMAGE_BY_HOST`] or [`Filter::DealtDamageByThisThisTurn`],
    /// which a damaged permanent answers by the object that it remembers dealt the damage.
    pub const fn is_dealt_damage_by_this_or_host(&self) -> bool {
        matches!(self, Filter::DealtDamageByThisThisTurn) || self.is_dealt_damage_by_host()
    }

    /// Whether it asks what the permanent that the ability's source is attached to dealt damage to
    /// ([`Filter::DEALT_DAMAGE_BY_HOST`]).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about what a host damaged"
    )]
    pub const fn reads_damaged_by_host(&self) -> bool {
        match self {
            Filter::DealtDamageByMatchingThisTurn(_) => self.is_dealt_damage_by_host(),
            Filter::Not(filter) => filter.reads_damaged_by_host(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_damaged_by_host() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

    /// Whether it asks which players the ability's source dealt combat damage to
    /// ([`Players::DealtCombatDamageByThisThisTurn`]), which permanents it damaged or was damaged by
    /// ([`super::PastFact::is_about_this`]), or what the ability's target damaged: what a resolution
    /// reads of the source or the target, or as it last was.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other filter asks nothing about the players the source damaged"
    )]
    pub const fn reads_damaged_players(&self) -> bool {
        match self {
            Filter::Whose(Players::DealtCombatDamageByThisThisTurn)
            | Filter::Owned(Players::DealtCombatDamageByThisThisTurn) => true,
            Filter::Past(fact) => fact.is_about_this(),
            Filter::DealtDamageByMatchingThisTurn(_) => self.is_dealt_damage_by_target(),
            Filter::Not(filter) => filter.reads_damaged_players(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_damaged_players() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }

    /// Whether it asks for a creature attacking a player that only the instructions or the
    /// condition of an ability find: "that player" or the player with the most life
    /// ([`Filter::AttackingPlayer`]). The definition check refuses it anywhere else.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "no other filter asks whom a creature attacks"
    )]
    pub const fn attacks_a_player_an_ability_finds(&self) -> bool {
        match self {
            Filter::AttackingPlayer(
                Players::ThatPlayer
                | Players::DefendingPlayer
                | Players::MostLife
                | Players::NotedInDraft(_),
            ) => true,
            Filter::Not(filter) => filter.attacks_a_player_an_ability_finds(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].attacks_a_player_an_ability_finds() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }
}
