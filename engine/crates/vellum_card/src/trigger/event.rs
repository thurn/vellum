//! What a trigger event says about the spell or player it happens to, and which event caused another.

use super::{DamageTaker, DealtTo, Exact, ManaEvent, TriggerEvent};
use crate::Objects;
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};

/// What a player must play to match a [play trigger](TriggerEvent::PlaysFrom).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayKind {
    /// A card played as a land or cast as a spell. A cast copy is no card.
    Card,
    /// A land played or a spell cast, including a cast copy.
    LandOrSpell,
    /// A spell cast, including a cast copy.
    Spell,
}

/// Which event caused a second ability to trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cause {
    /// A creature attacking caused its own ability to trigger.
    Attacking,
    /// A permanent entering caused an ability of any object to trigger.
    Entering,
    /// A permanent entering caused its own ability to trigger.
    OwnEntry,
    /// The final chapter ability of a Saga triggering.
    FinalChapter,
}

impl TriggerEvent {
    /// Whether the event is a player sacrificing a permanent, at any time or while casting a
    /// spell: matched as the permanent leaves, and wherever a replacement effect sends it.
    pub const fn is_sacrifice(self) -> bool {
        matches!(self, Self::Sacrifices | Self::SacrificedWhileCasting(_))
    }

    /// Whether the event is what was done to a permanent, a sacrifice or a destruction, rather than
    /// the departure that follows. An effect about creatures dying says nothing of it.
    pub const fn is_done_to_a_permanent(self) -> bool {
        self.is_sacrifice() || matches!(self, Self::Destroyed)
    }

    /// Whether the event is a player discarding cards, whatever caused it. [`super::Trigger::batched`],
    /// it is once for all the cards discarded together, which the effect may name.
    pub const fn is_discard(self) -> bool {
        matches!(self, Self::Discards | Self::DiscardedByOpponent)
    }

    /// "Put into a graveyard from the battlefield" names the destination graveyard and
    /// looks back at the departing permanent, unlike "from anywhere" (see CR 603.6c).
    pub const fn to_graveyard_from_battlefield(self) -> bool {
        matches!(
            self,
            Self::PutIntoGraveyard {
                from: Some(Zone::Battlefield)
            } | Self::PutIntoGraveyardFrom(ZoneSet::BATTLEFIELD)
                | Self::PutIntoGraveyardByOpponent
        )
    }

    /// Whether this trigger listens for a player finishing the cast of a spell.
    pub const fn is_cast(self) -> bool {
        matches!(
            self,
            Self::Casts
                | Self::CastsFrom(_)
                | Self::CastUsingTeamwork
                | Self::PlaysFrom {
                    kind: PlayKind::Spell,
                    ..
                }
        )
    }

    /// Whether the event is becoming the target of "a spell or ability", whichever it is.
    pub const fn targets_with_either(self) -> bool {
        matches!(
            self,
            Self::BecomesTarget | Self::BecomesTargetOfSpellOrAbility
        )
    }

    /// Whether the object it records is the spell or ability that targeted, or that was put onto the
    /// stack, and its player that spell's or ability's controller.
    pub const fn records_what_targeted(self) -> bool {
        matches!(
            self,
            Self::BecomesTargetOfSpell
                | Self::BecomesTargetOfSpellOf(_)
                | Self::BecomesTargetOfSpellOrAbility
                | Self::YouBecomeTargetOfSpellOrAbility
                | Self::YouBecomeTargetOfSpell
                | Self::PutOntoStack
                | Self::ChoosesTargets
        )
    }

    /// Whether the effect may refer to the player named by this event as "that player".
    /// Whether it is damage dealt to the ability's own permanent ("deals damage to this
    /// creature"), whose trigger's player is the controller of the damage's source, "that
    /// spell's controller": the creature's controller is "you" already.
    pub const fn records_dealers_controller(self) -> bool {
        matches!(
            self,
            Self::DealsDamage {
                to: DealtTo::Permanent(Filter::OneOf(Objects::This)),
                ..
            }
        )
    }

    pub const fn names_a_player(self) -> bool {
        self.is_cast()
            || matches!(
                self,
                Self::Discards
                    | Self::PlaysLand
                    // The player who put the permanent there.
                    | Self::PutOntoBattlefieldBy
                    // The player who cast or copied the spell.
                    | Self::CastsOrCopies
                    | Self::Copies
                    | Self::PlaysFrom { .. }
                    | Self::PlaysExiledWithThis
                    | Self::PlaysThisWay
                    | Self::DealsDamage {
                        to: DealtTo::Player | DealtTo::PlayerOrPlaneswalker,
                        ..
                    }
                    // The player dealt the damage: Grievous Wound's "Whenever enchanted player is
                    // dealt damage, they lose half their life".
                    | Self::IsDealtDamage {
                        to: DamageTaker::Player
                            | DamageTaker::PlayerOrPlaneswalker
                            | DamageTaker::PlayerBySource
                            // The source's controller.
                            | DamageTaker::PermanentBySource
                            | DamageTaker::PermanentByMatching(_)
                            | DamageTaker::PlayerOrPermanentBySource
                            | DamageTaker::PlayersByController,
                        ..
                    }
                    | Self::Takes(_)
                    | Self::CombatDamageBatch
                    | Self::CombatDamageBatchOrBattle
                    | Self::BecomesTargetOfSpellOrAbility
                    | Self::YouBecomeTargetOfSpellOrAbility
                    | Self::YouBecomeTargetOfSpell
                    | Self::PutOntoStack
                | Self::ChoosesTargets
                    | Self::BecomesTargetOfBackupAbility
                    | Self::PlayerOrPermanentBecomesTargetOfAbility
                    | Self::BecomesTargetOfAbilityOf(_)
                    | Self::BecomeTargetOfActivatedAbility
                    | Self::AbilityTargetingOnly
                    | Self::GainsLife
                    | Self::GainsLifeFromSpell(_)
                    | Self::GetsCounters(_)
                    | Self::LosesLife
                    // The player who would have been dealt the damage.
                    | Self::DamagePreventedTo(_)
                    // The player dealt the damage, or who lost the life.
                    | Self::Exactly(
                        Exact::DamageToPlayer(_)
                            | Exact::DamageToEach(_)
                            | Exact::LifeLostToEffect { .. }
                    )
                    // The player whose library the cards left.
                    | Self::ExiledFromLibrary { .. }
                    | Self::PlayerLoses
                    // The active player of the step: Copper Tablet's "At the beginning of each
                    // player's upkeep, this artifact deals 1 damage to that player."
                    | Self::Step(_)
                    | Self::FirstStep(_)
                    | Self::MainPhase
                    // The player who drew, once for each card: Underworld Dreams's "Whenever
                    // an opponent draws a card, this enchantment deals 1 damage to that
                    // player."
                    | Self::Draws(_)
                    | Self::RolledDice
                    | Self::DiceKept
                    | Self::VisitRoll
                    | Self::NaturalMaximum
                    | Self::WinsCoinFlip
                    | Self::LosesCoinFlip
                    | Self::RolledNatural(_)
                    | Self::RolledValue(_)
                    | Self::RolledDieInRange { .. }
                    | Self::RolledNthDie(_)
                    | Self::RollsDie
                    | Self::RolledAtLeast(_)
                    // The attacking player, as in "Whenever a player attacks you, that player
                    // loses 1 life". A creature's `Attacks` is left out: the player it records
                    // is the one it attacks, and Oracle text never calls that player "that
                    // player".
                    | Self::PlayerAttacks(_)
                    // The player who scried, surveilled or searched: "Whenever an opponent
                    // searches their library, that player ..."
                    | Self::Acts(_)
                    // The player who expended N mana casting spells this turn, who cast the spell
                    // or activated the ability, or who activated the {T} mana ability:
                    // Manabarbs's "Whenever a player taps a land for mana, this enchantment deals
                    // 1 damage to that player."
                    | Self::Mana(
                        ManaEvent::Expends(_)
                            | ManaEvent::PaidFromSubtype(_)
                            | ManaEvent::ActivatesSpending(_)
                            | ManaEvent::TappedForMana
                    )
                    // The player who tapped the permanent.
                    | Self::Taps
                    // The player who gained control of the permanent.
                    | Self::ControlChanges { .. }
                    // The opponent whose spell or ability destroyed the permanent.
                    | Self::DestroyedByOpponentSpellOrAbility
                    // The chosen player, who drew the card.
                    | Self::DrawsChosenName
            )
    }

    /// Whether this cast trigger accepts a spell cast from `origin`.
    pub fn matches_cast_from(self, origin: Zone) -> bool {
        matches!(self, Self::Casts)
            || matches!(self, Self::CastsFrom(zone) if zone == origin)
            || matches!(self, Self::PlaysFrom { from, .. } if from.contains(origin))
    }
}

impl super::Trigger {
    /// Whether it is "whenever one or more [creatures] fight" or "become blocked": matched once for
    /// all the creatures that one fight, one declaration of blockers or one effect is about, and not
    /// for each of them.
    pub const fn is_of_creatures_together(&self) -> bool {
        self.batched
            && matches!(
                self.event,
                TriggerEvent::Fights | TriggerEvent::BecomesBlocked { by: None }
            )
    }

    /// Whether the effect may refer to a player as "that player": the one its event names, or the one
    /// whose graveyard a card was put into, "Whenever a card is put into an opponent's graveyard from
    /// anywhere this turn, that player loses 1 life." An ability about "one or more" such cards
    /// records no player. Duskmantle Guildmage. "Attacks an opponent" and "attacks a player and isn't
    /// blocked" record that opponent as the player attacked (see CR 508.3a), and "one or more
    /// creatures attack you and aren't blocked" the player who controls them. A player who puts
    /// counters on a permanent they control is named, too, and so is the opponent whose spell or
    /// ability caused one card's discard.
    pub const fn names_a_player(&self) -> bool {
        self.event.names_a_player()
            && (!self.is_batched_player_damage() || self.is_batched_by_source())
            || self.event.records_dealers_controller()
            || matches!(
                self.event,
                TriggerEvent::Attacks | TriggerEvent::AttacksAndIsntBlocked
            ) && matches!(self.whose, Players::EachOpponent)
            || self.batched && matches!(self.event, TriggerEvent::AttacksAndIsntBlocked)
            || self.is_on_putters_own()
            || !self.batched
                && matches!(
                    self.event,
                    TriggerEvent::PutIntoGraveyard { .. }
                        | TriggerEvent::PutIntoGraveyardFrom(_)
                        | TriggerEvent::DiscardedByOpponent
                )
    }
}

impl TriggerEvent {
    /// Whether the ability triggers on one die and binds its result with its sign
    /// ([`crate::Amount::DieResult`]): "the final number is the result of the die roll" (CR 706.2),
    /// which a modifier can make negative.
    pub const fn binds_die_result(self) -> bool {
        matches!(
            self,
            Self::RolledValue(_)
                | Self::RolledDieInRange { .. }
                | Self::RolledNthDie(_)
                | Self::RollsDie
        )
    }
}
