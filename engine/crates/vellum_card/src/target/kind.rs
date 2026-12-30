//! What kind of thing a target is, and what a spec or an effect says about targets of a kind.

#[cfg(doc)]
use crate::filter::Filter;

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
    /// A permanent or a face-up card in exile, as Venser's Diffusion's "nonland permanent or
    /// suspended card". The one filter is read in both zones, so it says which its parts are for
    /// ([`Filter::InZone`]).
    PermanentOrExiledCard,
    /// A card in the ante zone, whoever owns it: "target card in the ante". Darkpact.
    AnteCard,
    /// A player. The filter is [`Filter::Any`] for "target player" or [`Filter::Whose`], read
    /// for players, for "target opponent".
    Player,
    /// A permanent or a player, such as "any target". The filter applies to the permanents
    /// only: every player may be chosen.
    PermanentOrPlayer,
    /// A permanent the filter accepts or an opponent, as Etched Slith's "another target permanent
    /// or opponent" (see CR 115.1).
    PermanentOrOpponent,
    /// A permanent the filter accepts, or a player who was dealt damage this turn
    /// ([`TargetSpec::any_target_dealt_damage`]).
    DamagedPermanentOrPlayer,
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
            | TargetKind::PermanentOrExiledCard
            | TargetKind::AnteCard
            | TargetKind::Player
            | TargetKind::PermanentOrPlayer
            | TargetKind::PermanentOrOpponent
            | TargetKind::DamagedPermanentOrPlayer => None,
        }
    }

    /// Whether it may be a permanent, among whatever else it may be.
    pub const fn allows_permanent(self) -> bool {
        self.permanent_or_player()
            || matches!(
                self,
                TargetKind::Permanent
                    | TargetKind::SpellOrPermanent
                    | TargetKind::PermanentOrGraveyardCard
                    | TargetKind::PermanentOrExiledCard
                    | TargetKind::SpellPermanentOrGraveyardCard
            )
    }

    /// Whether it may be a permanent or a player.
    pub const fn permanent_or_player(self) -> bool {
        matches!(
            self,
            TargetKind::PermanentOrPlayer
                | TargetKind::PermanentOrOpponent
                | TargetKind::DamagedPermanentOrPlayer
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
    /// "For each opponent who has three or more poison counters as you cast this spell": one
    /// target group per opponent with at least this many poison counters as targets are chosen.
    /// The count is not read again: each target remembers its player, and stays legal while it
    /// is that player's, however many counters they have as the spell resolves
    /// ([`crate::TargetSpec::for_each_poisoned_opponent`]).
    PoisonedOpponents(u8),
    /// "For each graveyard with [a card the filter accepts] in it": one from each graveyard, which
    /// is one for each player unless the players share a graveyard.
    Graveyard,
}

impl PerPlayer {
    /// Whether it names opponents alone, all of them or some.
    pub const fn is_of_opponents(self) -> bool {
        matches!(self, PerPlayer::Opponent | PerPlayer::PoisonedOpponents(_))
    }
}
