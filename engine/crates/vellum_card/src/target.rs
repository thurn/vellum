//! Targets: what one instance of the word "target" may choose.

mod scaled;

mod one_each;

use crate::characteristics::Types;
use crate::cost::{CastingKind, CastingKinds};
use crate::effect::{Amount, Players, Quality};
use crate::filter::{Filter, Stat};

/// What kind of thing a target is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TargetKind {
    /// A permanent: an object on the battlefield.
    Permanent,
    /// A spell on the stack.
    Spell,
    /// A spell on the stack or a permanent, such as "target spell or nonland permanent".
    SpellOrPermanent,
    /// A card in a graveyard, such as "target instant or sorcery card from your graveyard".
    GraveyardCard,
    /// A card in a graveyard or in exile, as Sorceress's Schemes' "instant or sorcery card from
    /// your graveyard or exiled card with flashback you own" (see [CR 115.1]). The filter says
    /// which cards of each zone, with [`Filter::InZone`].
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    GraveyardOrExiledCard,
    /// A permanent, or a card in a graveyard, that the filter accepts: "exile up to X other target
    /// creatures from the battlefield and/or creature cards from graveyards" (Aurelia's
    /// Vindicator). One filter is read in both zones, and any mix of the two may be chosen. Each
    /// target stays the object it was where it was chosen ([CR 608.2b]): "A target that's no
    /// longer in the zone it was in when it was targeted is illegal." So a creature that dies
    /// first is not a legal target in the graveyard.
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    PermanentOrGraveyardCard,
    /// A spell, a permanent or a card in a graveyard, such as Endless Detour's "target spell,
    /// nonland permanent, or card in a graveyard" ([CR 115.1]). The filter is read in all three
    /// zones, so "nonland" names the graveyard too: `AnyOf([InZone(Graveyard), nonland()])`.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    SpellPermanentOrGraveyardCard,
    /// A face-up card in exile, whoever owns it, such as "target exiled card with warp"
    /// ([CR 115.2]): "Only permanents are legal targets for spells and abilities, unless a
    /// spell or ability (a) specifies that it can target an object in another zone or a
    /// player". Blade of the Swarm has it. A card exiled face down has no characteristics
    /// ([CR 406.3]), so no filter that asks for any accepts it.
    ///
    /// [CR 115.2]: https://yawgatog.com/resources/magic-rules/#R1152
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    ExiledCard,
    /// A player. The filter is [`Filter::Any`] for "target player" or [`Filter::Whose`], read
    /// for players, for "target opponent".
    Player,
    /// A permanent or a player, such as "any target". The filter applies to the permanents
    /// only: every player may be chosen.
    PermanentOrPlayer,
    /// A permanent the filter accepts or an opponent, as Etched Slith's "another target permanent
    /// or opponent" ([CR 115.1]): "Some spells and abilities require their controller to choose
    /// one or more targets for them. The targets are object(s) and/or player(s) the spell or
    /// ability will affect."
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    PermanentOrOpponent,
    /// An activated or triggered ability on the stack: "target activated or triggered
    /// ability". The filter of this and the next two is [`Filter::Any`]. A mana ability is
    /// never on the stack, so never a target ([CR 605.3b]): "An activated mana ability doesn't
    /// go on the stack, so it can't be targeted, countered, or otherwise responded to."
    ///
    /// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
    Ability,
    /// An activated ability on the stack: "target activated ability".
    ActivatedAbility,
    /// A triggered ability on the stack: "target triggered ability".
    TriggeredAbility,
    /// A loyalty ability of a planeswalker on the stack: "target loyalty ability of a
    /// planeswalker" ([CR 606.2]): "An activated ability with a loyalty symbol in its cost is a
    /// loyalty ability." Verdant Command.
    ///
    /// [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
    LoyaltyAbility,
    /// A triggered ability on the stack or a spell on the stack, such as "target triggered
    /// ability or colorless spell". The filter applies to spells on the stack only; every
    /// triggered ability on the stack may be chosen regardless of its source.
    SpellOrTriggeredAbility,
    /// A spell, or an activated or triggered ability, on the stack: "target spell or
    /// ability", as Bolt Bend, Willbender and Swerve say. The filter applies to spells only;
    /// every activated or triggered ability on the stack may be chosen.
    SpellOrAbility,
}

impl TargetKind {
    /// The kinds of abilities on the stack it may be, if it is an ability: a kind without a
    /// payload, so that a spec stays one byte for the rules that compare kinds.
    pub const fn abilities(self) -> Option<Abilities> {
        match self {
            TargetKind::Ability | TargetKind::SpellOrAbility => {
                Some(Abilities::ActivatedOrTriggered)
            }
            TargetKind::ActivatedAbility => Some(Abilities::Activated),
            TargetKind::LoyaltyAbility => Some(Abilities::Loyalty),
            TargetKind::TriggeredAbility | TargetKind::SpellOrTriggeredAbility => {
                Some(Abilities::Triggered)
            }
            TargetKind::Permanent
            | TargetKind::Spell
            | TargetKind::SpellOrPermanent
            | TargetKind::GraveyardCard
            | TargetKind::GraveyardOrExiledCard
            | TargetKind::PermanentOrGraveyardCard
            | TargetKind::SpellPermanentOrGraveyardCard
            | TargetKind::ExiledCard
            | TargetKind::Player
            | TargetKind::PermanentOrPlayer
            | TargetKind::PermanentOrOpponent => None,
        }
    }

    /// Whether it may be a permanent or a player.
    pub const fn permanent_or_player(self) -> bool {
        matches!(
            self,
            TargetKind::PermanentOrPlayer | TargetKind::PermanentOrOpponent
        )
    }

    /// Whether it may be a spell on the stack.
    pub const fn spells(self) -> bool {
        matches!(
            self,
            TargetKind::Spell
                | TargetKind::SpellOrPermanent
                | TargetKind::SpellPermanentOrGraveyardCard
                | TargetKind::SpellOrTriggeredAbility
                | TargetKind::SpellOrAbility
        )
    }
}

/// The kinds of abilities on the stack a target may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Abilities {
    ActivatedOrTriggered,
    Activated,
    Triggered,
    /// A planeswalker's loyalty abilities, a kind of activated ability.
    Loyalty,
}

impl Abilities {
    /// Whether an ability on the stack, activated or else triggered, is of these kinds.
    pub const fn include(self, triggered: bool) -> bool {
        match self {
            Abilities::ActivatedOrTriggered => true,
            Abilities::Activated | Abilities::Loyalty => !triggered,
            Abilities::Triggered => triggered,
        }
    }

    /// The noun that names them: "activated or triggered ability".
    pub const fn noun(self) -> &'static str {
        match self {
            Abilities::ActivatedOrTriggered => "activated or triggered ability",
            Abilities::Activated => "activated ability",
            Abilities::Triggered => "triggered ability",
            Abilities::Loyalty => "loyalty ability of a planeswalker",
        }
    }
}

/// How an effect takes what it targets from its controller, which a player is told as they
/// choose the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Takes {
    /// A permanent, from the battlefield: destroyed, exiled, sacrificed, returned to a hand
    /// or put into a library.
    Removal,
    /// A spell or an ability, from the stack
    /// ([CR 701.6a](https://yawgatog.com/resources/magic-rules/#R7016a)): "To counter a spell
    /// or ability means to cancel it, removing it from the stack. It doesn't resolve and none
    /// of its effects occur."
    Counter,
}

/// Whether an effect helps or harms what a target chose, read from the card vocabulary to color
/// the live targeting arrow while the player picks a target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TargetTone {
    /// Beneficial to the target (buff, life gain, untap, draw, protection, positive counters).
    Beneficial,
    /// Harmful to the target (destroy, damage, exile, debuff, counter, tap, discard).
    Harmful,
}

/// Whose permanents a spec takes one target each of, as each target is chosen
/// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PerPlayer {
    /// No such restriction.
    No,
    /// "For each opponent".
    Opponent,
    /// "For each player".
    All,
}

/// One instance of the word "target" in a spell or ability: what it may choose and how many
/// ([CR 115.1](https://yawgatog.com/resources/magic-rules/#R1151)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate word of Oracle text: up to, other, other than that, another of the targets, put with this, up to X, up to that many, with a single target, from a single graveyard, for each opponent"
)]
pub struct TargetSpec {
    pub kind: TargetKind,
    pub filter: Filter,
    /// Exactly this many, or at most this many when `optional`
    /// ([CR 115.6](https://yawgatog.com/resources/magic-rules/#R1156)): "A spell or ability
    /// that requires targets may allow zero targets to be chosen."
    pub count: u8,
    pub optional: bool,
    /// The fewest targets in a variable range. Zero for an optional target;
    /// ignored when the count is fixed.
    pub minimum: u8,
    /// "Other target": not the object whose ability this is.
    pub other: bool,
    /// "Other than that creature": not the object the ability triggered on
    /// ([`TargetSpec::other_than_that`]).
    pub other_than_that: bool,
    /// "Another target [kind]" in an ability with several target words: not an object or
    /// player chosen for an earlier spec of the same ability, or of the same mode of a modal
    /// spell (see [CR 115.3]): "If the spell or ability uses the word "target" in multiple
    /// places, the same object or player can be chosen once for each instance of the word
    /// "target" (as long as it fits the targeting criteria)." The word "another" takes that
    /// freedom away. Consume Strength, Bond of Passion ("any other target"), Leeching Bite
    /// ([`TargetSpec::distinct`]).
    ///
    /// [CR 115.3]: https://yawgatog.com/resources/magic-rules/#R1153
    pub distinct: bool,
    /// Only an object an ability of the object with this spec moved ([CR 607.2a]): a permanent it
    /// put onto the battlefield, as Animate Dead's "enchant creature put onto the battlefield
    /// with this Aura" says ([`TargetSpec::put_with_this`]), or, of
    /// [`TargetKind::ExiledCard`], a card it exiled, as The Darkness Crystal's "target creature
    /// card exiled with The Darkness Crystal" says ([`TargetSpec::exiled_with_this`]).
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    pub with_this: bool,
    /// "Up to X target": at most the X announced for the spell or ability, in place of
    /// `count` ([`TargetSpec::up_to_x`]).
    pub up_to_x: bool,
    /// How many targets each point of X allows where `up_to_x`: 1, or 2 for "up to twice X
    /// target" ([`TargetSpec::up_to_scaled_x`]).
    pub x_times: u8,
    /// "Up to that many target": at most the number its triggered ability carries, in place of
    /// `count` ([`TargetSpec::up_to_carried`]).
    pub up_to_carried: bool,
    /// "With a single target" ([CR 115.9a]): only a spell or ability on the stack that was
    /// given exactly one target as it was put there, as Misdirection, Bolt Bend, Shunt and
    /// Willbender say. It "checks the number of times any object or player was chosen as the
    /// target of that spell or ability when it was put on the stack ... If the same object or
    /// player became a target more than once, each of those instances is counted separately"
    /// ([`TargetSpec::with_a_single_target`]).
    ///
    /// [CR 115.9a]: https://yawgatog.com/resources/magic-rules/#R1159a
    pub single_target: bool,
    /// "[Target permanent] that player controls": only one the player its triggered ability
    /// carries controls ([`TargetSpec::that_player_controls`]).
    pub whose_carried: bool,
    /// "That share a creature type": only targets that all have one value of this quality in
    /// common ([`TargetSpec::sharing`]).
    pub sharing: Option<Quality>,
    /// "With total mana value X or less": only targets whose numbers add up to no more than
    /// the amount ([`TargetSpec::total_at_most`]).
    pub total: Option<(Stat, &'static Amount)>,
    /// "X target": exactly the X announced for the spell, in place of `count`
    /// ([`TargetSpec::exactly_x`]).
    pub exactly_x: bool,
    /// "Up to six target creature cards with different names": no two of its targets may have
    /// the same value of this quality ([`TargetSpec::different`]).
    pub different: Option<Quality>,
    /// "If this spell was kicked, ... target": a target the spell has only if this kind of cost
    /// was paid as it was cast ([`TargetSpec::if_paid`]).
    pub if_paid: Option<CastingKind>,
    /// "If the gift was promised, instead [other target]": a target the spell has only if this
    /// kind of cost was NOT paid as it was cast ([`TargetSpec::unless_paid`]).
    pub unless_paid: Option<CastingKind>,
    /// "From a single graveyard": each target after the first has the owner of the first
    /// ([`TargetSpec::same_owner`]).
    pub same_owner: bool,
    /// "For each opponent/player, up to one target ... that player controls": one target at
    /// most for each of them ([`TargetSpec::for_each_opponent`],
    /// [`TargetSpec::for_each_player`]), or exactly one ([`TargetSpec::one_for_each_player`]).
    pub per: PerPlayer,
    /// "Cards from their graveyard": only cards owned by the player who is the target of the
    /// spec at this index ([`TargetSpec::owned_by_target`]).
    pub owned_by_target: Option<u8>,
    /// "Attached to that creature": only permanents attached to the object chosen for the spec
    /// at this index ([`TargetSpec::attached_to_target`]).
    pub attached_to_target: Option<u8>,
    /// "That player controls", after an earlier target permanent or player: only permanents
    /// controlled by that player, or by the controller of the object chosen for the spec at
    /// this index ([`TargetSpec::controlled_by_target`]).
    pub controlled_by_target: Option<u8>,
}

impl TargetSpec {
    /// One target of a kind that passes a filter.
    pub const fn one(kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            kind,
            filter,
            count: 1,
            optional: false,
            minimum: 0,
            other: false,
            other_than_that: false,
            distinct: false,
            with_this: false,
            up_to_x: false,
            x_times: 1,
            up_to_carried: false,
            single_target: false,
            whose_carried: false,
            sharing: None,
            total: None,
            exactly_x: false,
            different: None,
            if_paid: None,
            unless_paid: None,
            same_owner: false,
            per: PerPlayer::No,
            owned_by_target: None,
            attached_to_target: None,
            controlled_by_target: None,
        }
    }

    /// The same spec for "cards from their graveyard" after "target player": only cards the
    /// player who is the target of the earlier spec at `spec` owns, since a graveyard holds
    /// its owner's cards. It is part of what makes a target legal, so it is tested as targets
    /// are chosen ([CR 601.2c]): "The player announces their choice of an appropriate object
    /// or player for each target the spell requires", and again as the spell resolves
    /// ([CR 608.2b]): "If the spell or ability specifies targets, it checks whether the
    /// targets are still legal". Rite of Renewal's "Target player shuffles up to four target
    /// cards from their graveyard into their library."
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn owned_by_target(self, spec: u8) -> TargetSpec {
        TargetSpec {
            owned_by_target: Some(spec),
            ..self
        }
    }

    /// The same spec for "attached to that creature" after "target creature": only permanents
    /// attached to the object chosen for the earlier spec at `spec`. It is part of what makes a
    /// target legal, so it is tested as targets are chosen ([CR 601.2c]): "The same target
    /// can't be chosen multiple times for any one instance of the word "target"", and again as
    /// the spell resolves ([CR 608.2b]): "Illegal targets, if any, won't be affected by parts
    /// of a resolving spell's effect for which they're illegal." Fiery Annihilation's "Exile
    /// up to one target Equipment attached to that creature."
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn attached_to_target(self, spec: u8) -> TargetSpec {
        TargetSpec {
            attached_to_target: Some(spec),
            ..self
        }
    }

    /// The same spec for "another target creature that player controls" after "target creature
    /// an opponent controls": only permanents the controller of the object chosen for the
    /// earlier spec at `spec` controls. It is part of what makes a target legal, so it is tested
    /// as targets are chosen ([CR 601.2c]): "The player announces their choice of an appropriate
    /// object or player for each target the spell requires", and again as the spell resolves
    /// ([CR 115.1]): "The targets are object(s) and/or player(s) the spell or ability will
    /// affect." The spec is also [`TargetSpec::distinct`], and the earlier one is offered only
    /// permanents that leave it a choice. Breaking of the Fellowship.
    ///
    /// The earlier spec may instead be one target player ("target land that player controls"
    /// after "target opponent"): only players who leave the permanent a choice are offered.
    /// The Fall of Kroog.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    #[must_use]
    pub const fn controlled_by_target(self, spec: u8) -> TargetSpec {
        TargetSpec {
            controlled_by_target: Some(spec),
            distinct: true,
            ..self
        }
    }

    /// The same spec for "from a single graveyard": every target after the first is a card with
    /// the owner of the first, since a graveyard holds its owner's cards ([CR 601.2c]): "The
    /// player announces their choice of an appropriate object or player for each target the
    /// spell requires." Qutrub Forayer's "exile up to two target cards from a single
    /// graveyard".
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    #[must_use]
    pub const fn same_owner(self) -> TargetSpec {
        TargetSpec {
            same_owner: true,
            ..self
        }
    }

    /// "For each opponent, up to one target [permanent] that opponent controls": zero or one
    /// target for each opponent, chosen as the ability goes on the stack ([CR 601.2c]): "If the
    /// spell has a variable number of targets, the player announces how many targets they will
    /// choose before they announce those targets." With one opponent it is one target. Only
    /// permanents an opponent controls may be chosen, so the filter says the rest. Omega,
    /// Heartless Evolution.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    #[must_use]
    pub const fn for_each_opponent(self) -> TargetSpec {
        self.for_each(PerPlayer::Opponent)
    }

    /// The same spec for "for each player, ... up to one target ... that player controls",
    /// as Demonic Junker's: one target at most for each player, the chooser among them.
    #[must_use]
    pub const fn for_each_player(self) -> TargetSpec {
        self.for_each(PerPlayer::All)
    }

    const fn for_each(self, per: PerPlayer) -> TargetSpec {
        TargetSpec {
            count: u8::MAX,
            optional: true,
            minimum: 0,
            per,
            ..self
        }
    }

    /// The same spec for a target named only in the part of a spell that does something if a
    /// cost was paid, as Probe's "If this spell was kicked, target player discards two cards"
    /// names one ([CR 702.33g]): "If part of a spell's ability has its effect only if that
    /// spell was kicked, and that part of the ability includes any targets, the spell's
    /// controller chooses those targets only if that spell was kicked. Otherwise, the spell is
    /// cast as if it did not have those targets." The effect still asks
    /// [`crate::Condition::Paid`] around the instruction. A triggered ability says the same of
    /// itself as a whole with [`crate::Ability::only_if`].
    ///
    /// [CR 702.33g]: https://yawgatog.com/resources/magic-rules/#R70233g
    #[must_use]
    pub const fn if_paid(self, kind: CastingKind) -> TargetSpec {
        TargetSpec {
            if_paid: Some(kind),
            ..self
        }
    }

    /// The same spec for the target a spell has only while a cost is not paid, beside an
    /// alternative spec with [`TargetSpec::if_paid`] of the same kind ([CR 601.2c]):
    /// "Similarly, a spell may require alternative targets only if an alternative or
    /// additional cost was chosen for it."
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    #[must_use]
    pub const fn unless_paid(self, kind: CastingKind) -> TargetSpec {
        TargetSpec {
            unless_paid: Some(kind),
            ..self
        }
    }

    /// Whether a spell cast with costs of the kinds in `paid` has this target at all.
    #[inline]
    #[must_use]
    pub fn asked(&self, paid: CastingKinds) -> bool {
        self.if_paid.is_none_or(|kind| paid.contains(kind))
            && self.unless_paid.is_none_or(|kind| !paid.contains(kind))
    }

    /// "Up to one target".
    pub const fn up_to_one(kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            optional: true,
            ..TargetSpec::one(kind, filter)
        }
    }

    /// "Up to [count] target": zero to `count` targets may be chosen.
    pub const fn up_to(count: u8, kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            count,
            ..TargetSpec::up_to_one(kind, filter)
        }
    }

    /// "[Count] target", exactly that many: "two target creatures".
    pub const fn exactly(count: u8, kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            count,
            ..TargetSpec::one(kind, filter)
        }
    }

    /// "Up to X target": from none to the X announced for the spell or ability, as Kozilek's
    /// Command's "exile up to X target cards from graveyards" and Comet Storm say. X is
    /// announced before the targets ([CR 601.2c]): "In some cases, the number of targets will
    /// be defined by the spell's text. Once the number of targets the spell has is
    /// determined, that number doesn't change, even if the information used to determine the
    /// number of targets does." `count` is 1 and stands for no number: [`TargetSpec::most`]
    /// reads X in its place.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn up_to_x(kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            up_to_x: true,
            ..TargetSpec::up_to_one(kind, filter)
        }
    }

    /// "X target": exactly the X announced for the spell, as Hide on the Ceiling's "exile X
    /// target artifacts and/or creatures" says. X is announced before the targets
    /// ([CR 601.2c]): "Once the number of targets the spell has is determined, that number
    /// doesn't change, even if the information used to determine the number of targets does."
    /// An X above the number of legal targets is not offered, because the spell could not be
    /// given all of them. `count` is 1 and stands for no number: [`TargetSpec::most`] and
    /// [`TargetSpec::required_at`] read X in its place.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn exactly_x(kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            exactly_x: true,
            ..TargetSpec::one(kind, filter)
        }
    }

    /// The same spec for "with different names", or another quality with one value for each
    /// object: no two of its targets may have the same value, as they are chosen
    /// ([CR 601.2c]) and again as the spell or ability resolves ([CR 608.2b]). Behold the
    /// Sinister Six!'s "up to six target creature cards with different names".
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn different(self, quality: Quality) -> TargetSpec {
        TargetSpec {
            different: Some(quality),
            ..self
        }
    }

    /// "Up to that many target": from none to the number its triggered ability carries, as
    /// Seasoned Cryomancer's "when you discard one or more nonland cards this way, tap up to
    /// that many target creatures" says of a reflexive ability's `carrying`
    /// ([`crate::Effect::Reflexive`]) and Cephalid Constable's "return up to that many target
    /// permanents" of the damage its trigger carries. The number is settled as the ability
    /// triggers, before its targets are chosen (see [CR 601.2c]): "Once the number of targets
    /// the spell has is determined, that number doesn't change, even if the information used
    /// to determine the number of targets does." `count` is 1 and stands for no number:
    /// [`TargetSpec::most`] reads the carried number in its place.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn up_to_carried(kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec {
            up_to_carried: true,
            ..TargetSpec::up_to_one(kind, filter)
        }
    }

    /// The most targets it may choose, with `x` the X announced for its spell or ability and
    /// `carried` the number its triggered ability carries.
    pub const fn most(self, x: u8, carried: u8) -> u8 {
        if self.up_to_x {
            x.saturating_mul(self.x_times)
        } else if self.exactly_x {
            x
        } else if self.up_to_carried {
            carried
        } else {
            self.count
        }
    }

    /// Whether it may choose more than one, which Oracle text says in the plural ("target
    /// creatures", "them").
    pub const fn several(self) -> bool {
        self.count > 1 || self.up_to_x || self.exactly_x || self.up_to_carried || self.one_each()
    }

    /// A variable number of targets, from `minimum` to `maximum`, inclusive.
    #[must_use]
    pub const fn range(self, minimum: u8, maximum: u8) -> TargetSpec {
        assert!(minimum <= maximum, "a nonempty target range");
        TargetSpec {
            count: maximum,
            optional: true,
            minimum,
            ..self
        }
    }

    /// [`TargetSpec::required`] with `x` announced: exactly X for [`TargetSpec::exactly_x`].
    pub const fn required_at(self, x: u64) -> u64 {
        if self.exactly_x {
            x
        } else {
            self.required() as u64
        }
    }

    /// Whether a printed total of `n` can be divided among these targets: at most `n` targets
    /// (each must get at least one), or X of them, where X is then no more than `n`
    /// (see CR 601.2d).
    pub(crate) const fn shares_fixed(self, n: u8) -> bool {
        !self.up_to_x
            && (self.exactly_x
                || self.count == n
                || (matches!(self.kind, TargetKind::PermanentOrPlayer)
                    && self.required() == 1
                    && matches!(self.count, 2 | 3)
                    && self.count < n))
    }

    /// Whether the X announced decides if every required target can be chosen: "X target
    /// creatures", or "target creature with mana value X".
    pub fn filled_by_x(&self) -> bool {
        self.exactly_x || self.required_x_stat().is_some()
    }

    /// The number of targets that must be available to cast the spell or activate the ability,
    /// whatever X is. [`TargetSpec::required_at`] also counts the targets that X asks for.
    pub const fn required(self) -> u8 {
        if self.optional {
            self.minimum
        } else {
            self.count
        }
    }

    /// The characteristic compared with X if this target must be chosen, and how much more than
    /// X it is compared with ([`crate::StatValue::XPlus`]), 0 for X itself.
    /// A target filter can compare at most one characteristic with X.
    pub fn required_x_stat(&self) -> Option<(crate::Stat, u8)> {
        if self.required() == 0 {
            return None;
        }
        let mut found = None;
        self.filter.walk(&mut |node| {
            if let crate::Node::Filter(Filter::Stat { stat, value, .. }) = node {
                match value {
                    crate::StatValue::X => found = Some((*stat, 0)),
                    crate::StatValue::XPlus(n) => found = Some((*stat, *n)),
                    crate::StatValue::Number(_)
                    | crate::StatValue::SourcePower
                    | crate::StatValue::OwnPower
                    | crate::StatValue::BasePower
                    | crate::StatValue::ControllerGraveyardCount
                    | crate::StatValue::Odd
                    | crate::StatValue::Even
                    | crate::StatValue::Amount(_) => {}
                }
            }
        });
        found
    }

    /// "Target spell".
    pub const fn spell() -> TargetSpec {
        TargetSpec::one(TargetKind::Spell, Filter::Any)
    }

    /// "Target activated or triggered ability".
    pub const fn ability() -> TargetSpec {
        TargetSpec::one(TargetKind::Ability, Filter::Any)
    }

    /// "Target player".
    pub const fn player() -> TargetSpec {
        TargetSpec::one(TargetKind::Player, Filter::Any)
    }

    /// "Target player dealt combat damage by this source this turn".
    pub const fn player_damaged_by_this() -> TargetSpec {
        TargetSpec::one(
            TargetKind::Player,
            Filter::Whose(&Players::DealtCombatDamageByThisThisTurn),
        )
    }

    /// "Target opponent".
    pub const fn opponent() -> TargetSpec {
        TargetSpec::one(TargetKind::Player, Filter::Whose(&Players::EachOpponent))
    }

    /// "Any target" ([CR 115.4](https://yawgatog.com/resources/magic-rules/#R1154)): "These
    /// targets may be creatures, players, planeswalkers, or battles."
    pub const fn any_target() -> TargetSpec {
        TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(
                Types::CREATURE
                    .union(Types::PLANESWALKER)
                    .union(Types::BATTLE),
            ),
        )
    }

    /// "Target exiled card [that passes `filter`]", whoever owns it.
    pub const fn exiled_card(filter: Filter) -> TargetSpec {
        TargetSpec::one(TargetKind::ExiledCard, filter)
    }

    /// "Target [card that passes `filter`] exiled with this", linked to it by the ability that
    /// exiled it ([`crate::effect::Objects::ExiledWithThis`]).
    pub const fn exiled_with_this(filter: Filter) -> TargetSpec {
        TargetSpec {
            with_this: true,
            ..TargetSpec::exiled_card(filter)
        }
    }

    /// "Target creature".
    pub const fn creature() -> TargetSpec {
        TargetSpec::permanent(Filter::Types(Types::CREATURE))
    }

    /// "Target [permanent that passes `filter`]".
    pub const fn permanent(filter: Filter) -> TargetSpec {
        TargetSpec::one(TargetKind::Permanent, filter)
    }

    /// "Target [card that passes `filter`] from a graveyard".
    pub const fn graveyard_card(filter: Filter) -> TargetSpec {
        TargetSpec::one(TargetKind::GraveyardCard, filter)
    }

    /// The same spec for "up to one target": zero targets may be chosen.
    #[must_use]
    pub const fn optional(self) -> TargetSpec {
        TargetSpec {
            optional: true,
            minimum: 0,
            ..self
        }
    }

    /// The same spec for "[permanent] put onto the battlefield with this": only one an
    /// ability of the object with the spec put there
    /// ([`crate::effect::PutOnto::linked`]).
    #[must_use]
    pub const fn put_with_this(self) -> TargetSpec {
        TargetSpec {
            with_this: true,
            ..self
        }
    }

    /// The same spec for "[target permanent] that player controls" or "defending player
    /// controls", or for "[target card] from that player's graveyard": only a permanent the
    /// player its triggered ability carries controls, or a card in their graveyard, as that
    /// player is when the targets are chosen and as the ability resolves. That is the
    /// defending player of an attack trigger (see CR 508.5) and the player of a trigger on an
    /// event about a player. Frenzied Trapbreaker's "destroy target artifact or enchantment
    /// defending player controls" and Throat Slitter's "destroy target nonblack creature
    /// defending player controls". Only a triggered ability carries a player, so no permanent
    /// is a legal target of another ability with it.
    #[must_use]
    pub const fn that_player_controls(self) -> TargetSpec {
        TargetSpec {
            whose_carried: true,
            ..self
        }
    }

    /// The same spec for "that share a creature type": every target chosen for it has one
    /// value of `quality` in common, as Secret Tunnel's "two target creatures you control that
    /// share a creature type". Each target after the first is chosen among those that share
    /// one with the targets before it (see [CR 601.2c]): "The player announces their choice of
    /// an appropriate object or player for each target the spell requires." It is asked again
    /// as the ability resolves (see [CR 608.2b]): "Other changes to the game state may cause a
    /// target to no longer be legal; for example, its characteristics may have changed". A
    /// target that has left the battlefield is compared as it last existed there. The load
    /// check takes [`Quality::CreatureType`] of a fixed number of permanents.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn sharing(self, quality: Quality) -> TargetSpec {
        TargetSpec {
            sharing: Some(quality),
            ..self
        }
    }

    /// The same spec for "with total [stat] [amount] or less": the targets chosen for it have
    /// numbers that add up to no more than `amount`, as Fire Lord Sozin's "any number of target
    /// creature cards with total mana value X or less". A target is offered only while it fits
    /// beside those already chosen (see [CR 601.2c]). The load check takes a variable number of
    /// targets and an amount known before they are chosen: a fixed number, the X announced, or
    /// the number a triggered ability carries ([`Amount::Carried`]).
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    #[must_use]
    pub const fn total_at_most(self, stat: Stat, amount: &'static Amount) -> TargetSpec {
        TargetSpec {
            total: Some((stat, amount)),
            ..self
        }
    }

    /// The same spec for "another target": its ability's source can't be chosen.
    #[must_use]
    pub const fn other(self) -> TargetSpec {
        TargetSpec {
            other: true,
            ..self
        }
    }

    /// The same spec for "target [kind] other than that creature": the object the triggered
    /// ability triggered on ([`crate::Objects::TriggeredOn`]) can't be chosen while it is where
    /// it was ([CR 400.7]): "An object that moves from one zone to another becomes a new object".
    /// Pawpatch Recruit's "put a +1/+1 counter on target creature you control other than that
    /// creature". Of a creature that died it is the card it became in the graveyard, as Jackdaw
    /// Savior's "Whenever this creature or another creature you control with flying dies, return
    /// another target creature card" says.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    #[must_use]
    pub const fn other_than_that(self) -> TargetSpec {
        TargetSpec {
            other_than_that: true,
            ..self
        }
    }

    /// The same spec for "another target" among a spell's targets ([`TargetSpec::distinct`]):
    /// nothing chosen for an earlier spec of its ability or mode can be chosen for it. Bond
    /// of Passion's "any other target" after "target creature", and Consume Strength's
    /// "another target creature".
    #[must_use]
    pub const fn distinct(self) -> TargetSpec {
        TargetSpec {
            distinct: true,
            ..self
        }
    }

    /// The same spec for "[spell or ability] with a single target" ([`TargetSpec::single_target`]).
    #[must_use]
    pub const fn with_a_single_target(self) -> TargetSpec {
        TargetSpec {
            single_target: true,
            ..self
        }
    }

    /// "Target spell or ability" ([`TargetKind::SpellOrAbility`]).
    pub const fn spell_or_ability() -> TargetSpec {
        TargetSpec::one(TargetKind::SpellOrAbility, Filter::Any)
    }
}
