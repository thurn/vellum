//! Facts about what an effect does, read from its data for code that judges play rather than
//! runs it: the AI's card knowledge, which generic agents derive from definitions, and later the exporters and the renderer. Each fact is defined by the
//! instructions an effect holds, never by a card's name, so a new card that says the same
//! thing has the same fact with no list to update.
//!
//! Each fact looks through [`Effect::any`]: every instruction a resolution could come to,
//! inside sequences, conditions and choices.

use crate::{CounterEffect, DamageInstruction, TurnEffect};
mod linked;

use std::cell::Cell;

use crate::continuous::Modification;
use crate::counter::CounterKind;
use crate::effect::{Amount, Condition, Effect, Objects, Players, Recipients};
use crate::ids::Zone;
use crate::index::SpecIx;
use crate::walk::Node;

impl Effect {
    /// Whether it puts cards from the top of its controller's library into their hand or
    /// onto the battlefield: it has them draw
    /// ([CR 121.1](https://yawgatog.com/resources/magic-rules/#R1211): "A player draws a
    /// card by putting the top card of their library into their hand"), take cards from the
    /// top few ([`Effect::Dig`]) or manifest dread ([`Effect::ManifestDread`]). Each of these
    /// shrinks the library, and a draw from an empty one loses the game
    /// ([CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b)): "If a player
    /// attempted to draw a card from a library with no cards in it since the last time
    /// state-based actions were checked, that player loses the game."
    ///
    /// Only an instruction for the controller alone counts. One for every player, such as a
    /// wheel's draw of seven, is not, because the wheel puts cards back into the library
    /// first ([`Effect::wheels`]).
    pub fn takes_from_own_library(&self) -> bool {
        self.any(&|instruction| {
            matches!(
                instruction,
                Effect::Draw {
                    player: Players::You,
                    ..
                } | Effect::Dig {
                    player: Players::You,
                    library: None,
                    ..
                } | Effect::ManifestDread(Players::You)
                    | Effect::Manifest(crate::Manifest {
                        player: Players::You,
                        cards: crate::Objects::LibraryTop { .. },
                        ..
                    })
            )
        })
    }

    /// Whether all it does is return the object chosen for the `target`th instance of the
    /// word "target" to its owner's hand ([`Effect::ReturnToHand`]), as Unsubstantiate does.
    /// Aimed at a spell, this removes the spell from the stack without countering it, so its
    /// owner may cast it again. A spell that also does something else, such as Reprieve's
    /// "Draw a card.", is not one.
    pub fn only_returns_target_to_hand(&self, target: SpecIx) -> bool {
        matches!(self, Effect::ReturnToHand(objects) if *objects == Objects::Target(target))
    }

    /// Whether the effect only adds mana to a mana pool (see [CR 106.4]): a mana ability's
    /// product or an effect such as Dark Ritual's "Add {B}{B}{B}." A spell or ability that
    /// also draws a card or removes a permanent is not one.
    ///
    /// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
    pub fn only_adds_mana(&self) -> bool {
        matches!(
            self,
            Effect::Mana(_) | Effect::Choice(crate::ChoiceEffect::AddManaCostOf(_))
        )
    }

    /// Whether it can end the turn ([`TurnEffect::EndTurn`]), as Day's Undoing does on its
    /// controller's turn. The game then "skips straight to the cleanup step"
    /// ([CR 725.1c](https://yawgatog.com/resources/magic-rules/#R7251c)), so a player who
    /// casts it in their first main phase gives up that turn's combat.
    pub fn ends_turn(&self) -> bool {
        self.any(&|instruction| matches!(instruction, Effect::Turn(TurnEffect::EndTurn)))
    }

    /// Whether it replaces every player's hand, as a wheel does: each player shuffles their
    /// hand into their library ([`Effect::ShuffleInto`] of cards in each player's hand, with
    /// their graveyard or without it) and each player draws. Worth casting from a nearly
    /// empty hand, and a way to refill a library that is running low.
    pub fn wheels(&self) -> bool {
        let shuffles_hands = self.any(&|instruction| {
            matches!(
                instruction,
                Effect::ShuffleInto {
                    player: Players::EachPlayer,
                    cards: Objects::CardsIn {
                        players: Players::EachPlayer,
                        zones,
                    },
                } if zones.contains(&Zone::Hand)
            )
        });
        shuffles_hands
            && self.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::Draw {
                        player: Players::EachPlayer,
                        ..
                    }
                )
            })
    }

    /// Whether it helps the object chosen for the `target`th instance of the word "target":
    /// it puts a +1/+1 counter on it, gives it a keyword, or gives it +N/+N with neither
    /// number negative. Such a target belongs on its controller's side even when the target's
    /// filter would allow either side.
    pub fn helps_target(&self, target: SpecIx) -> bool {
        let is_target = |objects: &Objects| *objects == Objects::Target(target);
        self.any(&|instruction| match instruction {
            Effect::Counters(
                CounterEffect::AddCounterOfChoice { objects, .. }
                | CounterEffect::AddRandomMissingCounter { objects, .. },
            )
            | Effect::AddCounters {
                objects,
                kind: CounterKind::PlusOne,
                ..
            } => is_target(objects),
            Effect::Counters(CounterEffect::AddCounterKinds { objects, kinds })
            | Effect::Choice(crate::ChoiceEffect::Counters(
                crate::CounterChoice::AddCountersOfChoice {
                    objects,
                    options: kinds,
                },
            )) => is_target(objects) && kinds.iter().any(|&(kind, _)| kind == CounterKind::PlusOne),
            Effect::Modify {
                objects,
                modifications,
                ..
            } => is_target(objects) && modifications.iter().all(Modification::helps_target),
            Effect::ModifyByChoice(by)
            | Effect::Keyword(crate::KeywordEffect::ModifyAtRandom(by)) => {
                is_target(&by.objects) && by.choices.iter().all(Modification::helps_target)
            }
            Effect::Earthbend { target, .. } => is_target(target),
            Effect::Sequence(_)
            | Effect::RollDie(crate::Roll { .. })
            | Effect::RollAgain
            | Effect::Turn(
                TurnEffect::ReverseTurnOrder
                | TurnEffect::WinGame(_)
                | TurnEffect::DrawGame
                | TurnEffect::LoseGame(_)
                | TurnEffect::ControlPlayer(..)
                | TurnEffect::ControlPlayerBy { .. }
                | TurnEffect::RestartGame { .. }
                | TurnEffect::EndTurn
                | TurnEffect::AdditionalStep(_)
                | TurnEffect::AdditionalStepPhases(..)
                | TurnEffect::AdditionalPhases { .. }
                | TurnEffect::PhasesAfterSecondMain(_)
                | TurnEffect::ExtraTurn(..),
            )
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::ForLinkedPlayer(_)
            | Effect::OwnersPut(_)
            | Effect::FirstWilling(..)
            | Effect::FirstToPay { .. }
            | Effect::ForEachObject { .. }
            | Effect::ForEachTarget { .. }
            | Effect::ForEachColor(_)
            | Effect::WithSavedCount(..)
            | Effect::OneOf(_)
            | Effect::Repeat { .. }
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::Keep(_)
            | Effect::SacrificeChosen { .. }
            | Effect::ChooseAtRandom(_)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::ChooseFor(_)
            | Effect::LookAt { .. }
            | Effect::ChooseValue { .. }
            | Effect::Choice(_)
            | Effect::Counter(_)
            | Effect::CounterInto { .. }
            | Effect::CopySpell { .. }
            | Effect::Destroy { .. }
            | Effect::Regenerate(_)
            | Effect::RegenerateThen(_)
            | Effect::RemoveAllDamage(_)
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SwapTapped(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ReattachAura { .. }
            | Effect::ReattachEachToChosenOpponent(_)
            | Effect::AttachToPlayer { .. }
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves { .. }
            | Effect::Goad(_)
            | Effect::SetPrepared { .. }
            | Effect::Exile(_)
            | Effect::Airbend(_)
            | Effect::Assimilate(_)
            | Effect::ExileUntilThisLeaves(_)
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::PutOntoBattlefield(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::ReturnFlipped(_)
            | Effect::ReturnWithLandsTapped(_)
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
            | Effect::BecomeBlocked(_)
            | Effect::TurnFaceUp(_)
            | Effect::TurnFaceDown(_)
            | Effect::Doors { .. }
            | Effect::Reveal(_)
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::ExchangeZones(_)
            | Effect::Shuffle { .. }
            | Effect::ChangeSpeed { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::Dig { .. }
            | Effect::ExileUntil { .. }
            | Effect::Fateseal { .. }
            | Effect::Wish { .. }
            | Effect::Bring(_)
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::Draw { .. }
            | Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::DiscardUpTo { .. }
            | Effect::DrawUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::Mill { .. }
            | Effect::Manifest(_)
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(_)
            | Effect::Discover { .. }
            | Effect::Keyword(_)
            | Effect::ManifestDread(_)
            | Effect::Amass { .. }
            | Effect::Subgame
            | Effect::FlipCoin(_)
            | Effect::Throw(_)
            | Effect::DealDamage { .. }
            | Effect::Damage(
                DamageInstruction::DealDamageToEach { .. }
                | DamageInstruction::DealDamageExcess { .. }
                | DamageInstruction::DealDamageUnpreventable { .. }
                | DamageInstruction::DealDamageUnstoppable { .. }
                | DamageInstruction::PreventDamage { .. }
                | DamageInstruction::DealDamageSplit { .. }
                | DamageInstruction::DamageTargetAndCreatures { .. }
                | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
                | DamageInstruction::DealDamageFromExcess { .. }
                | DamageInstruction::DealDamageFrom { .. }
                | DamageInstruction::DealDamageToThemselves(_)
                | DamageInstruction::DealDamageByEach { .. },
            )
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::LoseLifeUnlessEach { .. }
            | Effect::SetLife { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateTokensOfEach { .. }
            | Effect::CreateSizedTokens(_)
            | Effect::CreateTokensWithCounters(_)
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateTokensAttachedToPlayer { .. }
            | Effect::CreateCopies { .. }
            | Effect::BecomeCopy { .. }
            | Effect::Mutate(_)
            | Effect::AddCounters { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::Counters(
                CounterEffect::DistributeCounters { .. }
                | CounterEffect::DistributeCountersBy { .. }
                | CounterEffect::RemoveCounters { .. }
                | CounterEffect::RemovePlayerCounters { .. }
                | CounterEffect::RemoveAllCounters(_)
                | CounterEffect::RemoveAllCountersFrom(_)
                | CounterEffect::DoubleCounters { .. }
                | CounterEffect::DoublePlayerCounters { .. }
                | CounterEffect::MoveCounter { .. }
                | CounterEffect::MoveOneOfEachMissingCounter { .. }
                | CounterEffect::MoveSomeCounters { .. }
                | CounterEffect::PutCountersOf { .. }
                | CounterEffect::AddCountersToBoth { .. }
                | CounterEffect::PutOneOfEachTriggeredCounterKind(_)
                | CounterEffect::PutTriggeredCounters(_)
                | CounterEffect::AddCountersBy { .. }
                | CounterEffect::AddCountersUpTo { .. }
                | CounterEffect::EntersWithAdditional { .. },
            )
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::Mana(_)
            | Effect::ChangeText { .. }
            | Effect::NoteLifeTotal(_)
            | Effect::LinkPlayer(_)
            | Effect::LinkChosen
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(_)
            | Effect::ExchangeControl(..)
            | Effect::SacrificeAndReturn { .. }
            | Effect::ExchangeRulesText(..)
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::Attach { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::ChangeRule { .. }
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::ReplaceNextDraw { .. }
            | Effect::ChangeMana { .. }
            | Effect::GainGraveyardCast { .. }
            | Effect::GrantCardAbility(_)
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::UntapUpTo { .. }
            | Effect::Delay { .. }
            | Effect::GrantTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::GetEmblem { .. }
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_) => false,
        })
    }

    /// Whether it has its controller draw cards and wins them the game: an ability that wins
    /// by drawing its controller's library empty, as "Draw seven cards. Then if your library
    /// has no cards in it, you win the game" does. Worth using only when the library is that
    /// small.
    pub fn wins_by_drawing_out(&self) -> bool {
        self.any(&|instruction| {
            matches!(
                instruction,
                Effect::Draw {
                    player: Players::You,
                    ..
                }
            )
        }) && self.any(&|instruction| {
            matches!(instruction, Effect::Turn(TurnEffect::WinGame(Players::You)))
        })
    }

    /// Whether it exiles, or puts into a graveyard, every card in its controller's library, or
    /// every card there except cards the effect chose: Doomsday's "exile the rest" of its
    /// controller's library and graveyard. Such a spell leaves its controller a pile of a few
    /// chosen cards to draw from, and a draw past it loses the game
    /// ([CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b)). Drawing, digging or
    /// milling part of a library, or searching it, is not one.
    pub fn empties_own_library(&self) -> bool {
        self.any(&|instruction| {
            if let Effect::Exile(objects) | Effect::PutIntoGraveyard(objects) = instruction {
                return is_whole_own_library(objects);
            }
            false
        })
    }
}

/// Whether `objects` is every card in the controller's library, alone or with other zones,
/// or all of them except cards chosen earlier.
fn is_whole_own_library(objects: &Objects) -> bool {
    if let Objects::CardsIn { players, zones } = objects {
        return matches!(players, Players::You) && zones.contains(&Zone::Library);
    }
    if let Objects::InZoneOf {
        zone: Zone::Library,
        players: Players::You,
        filter: crate::Filter::Any,
    } = objects
    {
        return true;
    }
    if let Objects::ExceptThose(objects) | Objects::ExceptThoseOf(objects, _) = objects {
        return is_whole_own_library(objects);
    }
    false
}

/// A set of quantities of the game, each seen from one player: what a condition guarding a win
/// reads, or what an instruction changes. A search for a win looks first at the moves that
/// change what its player's win condition reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Quantities(u16);

impl Quantities {
    /// No quantity.
    pub const NONE: Self = Self(0);
    /// The number of cards in the player's own library.
    pub const OWN_LIBRARY: Self = Self(1);
    /// The number of cards in the player's own hand.
    pub const OWN_HAND: Self = Self(1 << 1);
    /// The permanents the player controls: what devotion ([`Amount::Devotion`]) and a count
    /// of permanents read.
    pub const OWN_PERMANENTS: Self = Self(1 << 2);
    /// The mana the player can spend this turn.
    pub const MANA: Self = Self(1 << 3);
    /// An opponent's life total.
    pub const OPPONENT_LIFE: Self = Self(1 << 4);
    /// The number of cards in an opponent's library.
    pub const OPPONENT_LIBRARY: Self = Self(1 << 5);
    /// The number of poison counters an opponent has.
    pub const OPPONENT_POISON: Self = Self(1 << 6);

    /// The quantities in either set.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// The quantities in both sets.
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Whether every quantity of `other` is in this set.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether the set holds no quantity.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// How many quantities the set holds.
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }
}

impl std::ops::BitOr for Quantities {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        self.union(other)
    }
}

impl std::ops::BitOrAssign for Quantities {
    fn bitor_assign(&mut self, other: Self) {
        *self = self.union(other);
    }
}

impl Effect {
    /// Whether it can end the game in its controller's favor: it has them win the game
    /// ([`TurnEffect::WinGame`] of [`Players::You`]) or has an opponent lose it
    /// ([`TurnEffect::LoseGame`] of each opponent or of a target player)
    /// ([CR 104.2a](https://yawgatog.com/resources/magic-rules/#R1042a)): "A player still in
    /// the game wins the game if that player's opponents have all left the game." This covers
    /// a win by drawing the library empty ([`Effect::wins_by_drawing_out`]), whose win is a
    /// [`TurnEffect::WinGame`] too. A branch counts even when its condition does not hold yet.
    pub fn wins_game(&self) -> bool {
        self.any(&|instruction| {
            matches!(
                instruction,
                Effect::Turn(
                    TurnEffect::WinGame(Players::You)
                        | TurnEffect::LoseGame(Players::EachOpponent | Players::Target(_))
                )
            )
        })
    }

    /// The quantities that the conditions guarding its win read: the condition of each
    /// [`Effect::If`] with a branch that [wins the game](Effect::wins_game), outer ones
    /// included. "If your devotion to blue is greater than or equal to the number of cards in
    /// your library, you win the game" reads [`Quantities::OWN_PERMANENTS`] (devotion counts
    /// the mana symbols of permanents you control) and [`Quantities::OWN_LIBRARY`]. A win with
    /// no condition reads nothing, and so does an effect with no win.
    pub fn win_reads(&self) -> Quantities {
        let reads = Cell::new(Quantities::NONE);
        self.any(&|instruction| {
            if let Effect::If {
                condition,
                then,
                otherwise,
            } = instruction
                && (then.wins_game() || otherwise.is_some_and(Effect::wins_game))
            {
                reads.set(reads.get() | condition.reads());
            }
            false
        });
        reads.get()
    }

    /// The quantities it can change, whichever branch a resolution comes to:
    ///
    /// - Drawing or taking cards from the top of its controller's library, as
    ///   [`Effect::takes_from_own_library`] counts, changes [`Quantities::OWN_LIBRARY`] and
    ///   [`Quantities::OWN_HAND`]. A mill of its controller, or an exile of cards from their
    ///   library, changes their library alone.
    /// - Adding mana changes [`Quantities::MANA`].
    /// - Damage to an opponent or an opponent's loss of life changes
    ///   [`Quantities::OPPONENT_LIFE`].
    /// - A mill of an opponent, or an opponent's draw, changes
    ///   [`Quantities::OPPONENT_LIBRARY`].
    /// - Putting a permanent onto the battlefield ([`Effect::enters_itself`]), creating a
    ///   token or a search that puts what it finds onto the battlefield changes
    ///   [`Quantities::OWN_PERMANENTS`]. A permanent spell's own resolution is not an
    ///   instruction of its effect and is not counted here.
    /// - Giving an opponent poison counters changes [`Quantities::OPPONENT_POISON`].
    pub fn changes(&self) -> Quantities {
        let changed = Cell::new(Quantities::NONE);
        self.any(&|instruction| {
            changed.set(changed.get() | instruction.changes_itself());
            false
        });
        changed.get()
    }

    /// What drawing from a library, or looking at the top of one, changes.
    fn changes_libraries(&self) -> Quantities {
        let mut changed = Quantities::NONE;
        if let Effect::Dig { library, .. } = self
            && let Some(library) = library
        {
            // Another player's library loses the cards, and no hand gains any.
            if includes_you(library) {
                changed |= Quantities::OWN_LIBRARY;
            }
            if includes_opponent(library) {
                changed |= Quantities::OPPONENT_LIBRARY;
            }
        } else if let Effect::Draw { player, .. } | Effect::Dig { player, .. } = self {
            if includes_you(player) {
                changed |= Quantities::OWN_LIBRARY | Quantities::OWN_HAND;
            }
            if includes_opponent(player) {
                changed |= Quantities::OPPONENT_LIBRARY;
            }
        }
        changed
    }

    /// What this instruction, not one inside it, changes ([`Effect::changes`]).
    fn changes_itself(&self) -> Quantities {
        let mut changed = Quantities::NONE;
        if self.enters_itself()
            || self.created_tokens().is_some()
            || matches!(self, Effect::Bring(bring) if bring.creates_tokens())
            || matches!(
                self,
                Effect::CreateTokensTogether(..)
                    | Effect::CreateTokensOfEach { .. }
                    | Effect::CreateSizedTokens(_)
                    | Effect::CreateTokensWithCounters(_)
                    | Effect::Amass { .. }
                    | Effect::Choice(
                        crate::ChoiceEffect::CreateOneOf { .. }
                            | crate::ChoiceEffect::TemptWithTokens { .. }
                            | crate::ChoiceEffect::OfferTokensTogether { .. }
                    )
                    | Effect::Keyword(crate::KeywordEffect::FightPairedTokens { .. })
            )
            || matches!(
                self,
                Effect::Search { found, .. } | Effect::SearchZones { found, .. }
                    if found.may_enter_battlefield()
            )
        {
            changed |= Quantities::OWN_PERMANENTS;
        }
        changed |= self.changes_libraries();
        if matches!(
            self,
            Effect::ManifestDread(Players::You)
                | Effect::Manifest(crate::Manifest {
                    player: Players::You,
                    cards: Objects::LibraryTop { .. },
                    ..
                })
        ) {
            changed |= Quantities::OWN_LIBRARY;
        }
        if let Effect::Exile(objects) = self {
            // Exiling cards from a library, as Doomsday exiles the rest of its controller's,
            // shrinks it.
            changed |= objects_read(objects)
                .intersection(Quantities::OWN_LIBRARY.union(Quantities::OPPONENT_LIBRARY));
        }
        if let Effect::Mill { player, .. } = self {
            if includes_you(player) {
                changed |= Quantities::OWN_LIBRARY;
            }
            if includes_opponent(player) {
                changed |= Quantities::OPPONENT_LIBRARY;
            }
        }
        if self.only_adds_mana() {
            changed |= Quantities::MANA;
        }
        if let Effect::DealDamage { to, .. }
        | Effect::Damage(
            DamageInstruction::DealDamageUnpreventable { to, .. }
            | DamageInstruction::DealDamageUnstoppable { to, .. },
        ) = self
            && may_be_opponent(to)
        {
            changed |= Quantities::OPPONENT_LIFE;
        }
        // The excess is dealt to whoever controls the permanent.
        if matches!(
            self,
            Effect::Damage(
                DamageInstruction::DealDamageExcess { .. }
                    | DamageInstruction::DealDamageFromExcess { .. }
            ) | Effect::Keyword(crate::KeywordEffect::ExcessToController { .. })
        ) {
            changed |= Quantities::OPPONENT_LIFE;
        }
        if let Effect::LoseLife { player, .. }
        | Effect::SetLife { player, .. }
        | Effect::LoseLifeUnlessEach {
            players: player, ..
        }
        | Effect::Keyword(crate::KeywordEffect::DestroyThenDamageByPower { player, .. }) = self
            && includes_opponent(player)
        {
            changed |= Quantities::OPPONENT_LIFE;
        }
        if let Effect::AddPlayerCounters {
            player,
            kind: CounterKind::Poison,
            ..
        } = self
            && includes_opponent(player)
        {
            changed |= Quantities::OPPONENT_POISON;
        }
        changed
    }
}

impl Condition {
    /// The quantities its amounts read, those inside it included.
    fn reads(&self) -> Quantities {
        let mut reads = Quantities::NONE;
        self.walk(&mut |node| {
            if let Node::Amount(amount) = node {
                reads |= amount_reads(amount);
            }
        });
        reads
    }
}

/// The quantities an amount reads itself; [`Condition::reads`] walks to the amounts inside it.
fn amount_reads(amount: &Amount) -> Quantities {
    if let Amount::Count(objects)
    | Amount::Greatest(_, objects)
    | Amount::Distinct(_, objects)
    | Amount::GreatestSharingCreatureType(objects)
    | Amount::AbilitiesAmong(_, objects)
    | Amount::UnlockedDoors(objects) = amount
    {
        return objects_read(objects);
    }
    if let Amount::Power(objects)
    | Amount::Toughness(objects)
    | Amount::ManaValue(objects)
    | Amount::ManaSymbols { objects, .. } = amount
    {
        return objects_read(objects);
    }
    if let Amount::Devotion { players, .. } | Amount::Party(players) = amount
        && includes_you(players)
    {
        return Quantities::OWN_PERMANENTS;
    }
    if let Amount::Life(players) = amount
        && includes_opponent(players)
    {
        return Quantities::OPPONENT_LIFE;
    }
    if let Amount::PlayerCounters(players, CounterKind::Poison) = amount
        && includes_opponent(players)
    {
        return Quantities::OPPONENT_POISON;
    }
    Quantities::NONE
}

/// The quantities a count of these objects reads: the size of a library or a hand, or the
/// permanents on the battlefield.
fn objects_read(objects: &Objects) -> Quantities {
    if let Objects::CardsIn { players, zones } = objects {
        return zones.iter().fold(Quantities::NONE, |reads, zone| {
            reads | zone_read(*zone, players)
        });
    }
    if let Objects::InZoneOf { zone, players, .. } = objects {
        return zone_read(*zone, players);
    }
    if let Objects::All {
        zone: Zone::Battlefield,
        ..
    } = objects
    {
        return Quantities::OWN_PERMANENTS;
    }
    if let Objects::Matching(objects, _)
    | Objects::Other(objects)
    | Objects::ExceptThose(objects)
    | Objects::BandedWith(objects)
    | Objects::BlockedEarlierBy(objects)
    | Objects::BlockedOrWasBlockedByThisTurn(objects)
    | Objects::BlockedThisTurnBy(objects)
    | Objects::ExceptThoseOf(objects, _) = objects
    {
        return objects_read(objects);
    }
    if let Objects::And(one, other) = objects {
        return objects_read(one) | objects_read(other);
    }
    Quantities::NONE
}

/// The quantity the cards in `zone` of `players` make up.
fn zone_read(zone: Zone, players: &Players) -> Quantities {
    let mut reads = Quantities::NONE;
    if includes_you(players) {
        if zone == Zone::Library {
            reads |= Quantities::OWN_LIBRARY;
        } else if zone == Zone::Hand {
            reads |= Quantities::OWN_HAND;
        } else if zone == Zone::Battlefield {
            reads |= Quantities::OWN_PERMANENTS;
        }
    }
    if includes_opponent(players) && zone == Zone::Library {
        reads |= Quantities::OPPONENT_LIBRARY;
    }
    reads
}

/// Whether the players include the effect's controller.
const fn includes_you(players: &Players) -> bool {
    matches!(players, Players::You | Players::EachPlayer)
}

/// Whether some of `to` may be an opponent.
const fn may_be_opponent(to: &Recipients) -> bool {
    match to {
        Recipients::Players(players)
        | Recipients::Both(players, _)
        | Recipients::PlayersWho(players, _) => includes_opponent(players),
        Recipients::AttackedBy(_)
        | Recipients::TargetAndCreatures(_)
        | Recipients::RandomOpponent => true,
        Recipients::Permanents(_) => false,
    }
}

/// Whether the players include, or may be, an opponent of the effect's controller: a target
/// player is taken to be one, as a controller aiming at a win aims it there.
const fn includes_opponent(players: &Players) -> bool {
    matches!(
        players,
        Players::EachOpponent | Players::EachPlayer | Players::Target(_)
    )
}

#[cfg(test)]
mod tests;
