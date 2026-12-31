//! [`ResultsRead`]: what an instruction reads of those before it, and of hidden cards.

use crate::effect::{Condition, Effect, Objects, PaidAmount, Players};
use crate::filter::Filter;
use crate::walk::Node;
use crate::{Amount, Modification, Protection, StatValue, Zone};

/// What an instruction or an expression reads that following a spell's instructions may not know.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each says independently what is read"
)]
pub struct ResultsRead {
    /// What the instruction before did: [`Objects::Those`], "that many", "if you do".
    pub before: bool,
    /// What any earlier instruction of the resolution left: a value chosen, the cards revealed or
    /// the permanents sacrificed this way.
    pub earlier: bool,
    /// X, which a payment made during the resolution can set anew.
    pub x: bool,
    /// What a hidden card is: the top card of a library, or the cards of a kind in a hand.
    pub hidden: bool,
    /// Cards in a hidden zone whatever they are, so that their number, which is public, can be
    /// counted. An instruction that acts on them shows them.
    pub unseen: bool,
    /// Whether a spell would destroy something, which is not asked while another is being followed.
    pub foresees: bool,
}

impl ResultsRead {
    /// What `walk` meets, as a walk of an [`Objects`] or a [`Condition`] calls its visitor.
    pub fn of(walk: impl FnOnce(&mut dyn FnMut(Node<'_>))) -> ResultsRead {
        let mut reads = ResultsRead::default();
        walk(&mut |node| reads.note(node));
        reads
    }

    /// What `effect` reads, with every instruction it holds.
    pub fn of_effect(effect: &Effect) -> ResultsRead {
        let mut reads = ResultsRead::of(|visit| effect.walk(visit));
        // A chosen value that a modification or a rule reads is no expression the walk meets.
        reads.earlier |= effect.any(&|effect| {
            matches!(
                effect,
                Effect::ChangeRule { .. }
                    | Effect::ChangeMana { .. }
                    | Effect::ReplaceDamage { .. }
                    | Effect::LinkChosen
            ) || effect.modifications().iter().any(reads_choice)
        });
        reads
    }

    /// Notes one part of an expression. The parts inside it are met by themselves.
    fn note(&mut self, node: Node<'_>) {
        match node {
            Node::Objects(objects) => self.note_objects(objects),
            Node::Players(players) => {
                self.before |=
                    matches!(players, Players::SubgameNonwinners | Players::ClashOpponent);
                self.earlier |= matches!(
                    players,
                    Players::OneOfChosen
                        | Players::OtherChosen
                        | Players::YouAndChosen
                        | Players::Chosen
                        | Players::WhoChose(_)
                        | Players::Unable
                        | Players::OpponentsUnable
                        | Players::SacrificedThisWay
                        | Players::DamagedOpponents
                        | Players::VotingWithYou(_)
                        | Players::DamagedThisWay
                        | Players::Unpaid
                        | Players::HighestRollers
                        | Players::WithNumber(_)
                        | Players::DidntDiscard(_)
                        | Players::DidntDiscardCount { .. }
                );
            }
            Node::Amount(amount) => {
                self.x |= matches!(amount, Amount::X | Amount::TwoToTheX);
                self.before |= matches!(amount, Amount::ThatMany | Amount::NontokensExiledThisWay);
                self.earlier |= matches!(
                    amount,
                    Amount::KeptOnTop
                        | Amount::DistinctDieResults
                        | Amount::ChosenBefore
                        | Amount::CountersPutThisWay
                        | Amount::GreatestMovedManaValue
                        | Amount::DestroyedMatching(_)
                        | Amount::SacrificedMatching(_)
                        | Amount::PowerExiledMatching(_)
                        | Amount::Votes(_)
                        | Amount::VotesReceived
                        | Amount::DestroyedThisWay
                        | Amount::ManaValueDestroyed
                        | Amount::ThoseOf(_)
                        | Amount::ShuffledFor(_)
                        | Amount::DiscardedThisWayBy(_)
                        | Amount::LifePaidThisWayBy(_)
                        | Amount::ManaPaidThisWayBy(_)
                        | Amount::ChosenNumber
                        | Amount::DieResult
                        | Amount::WereAttached(_)
                        | Amount::WerePermanents(_)
                        | Amount::ExcessDamage(_)
                        | Amount::Paid(PaidAmount::CountersPaid)
                );
            }
            Node::Condition(condition) => {
                self.before |= matches!(
                    condition,
                    Condition::Did | Condition::DidEach | Condition::WonFlip | Condition::WonClash
                );
                self.earlier |= matches!(
                    condition,
                    Condition::SharesProducedColor(_)
                        | Condition::PowerBecameThisWay(_)
                        | Condition::SearchedLibraryThisWay
                        | Condition::DealtDamageToPlayer
                        | Condition::HasChosenName(_)
                        | Condition::RolledAtLeast(_)
                        | Condition::RolledDoubles
                        | Condition::ReturnedLandHadNonbasicType
                        | Condition::ExiledMatching(_)
                );
                self.foresees |= matches!(condition, Condition::WouldDestroy { .. });
            }
            Node::Filter(filter) => {
                self.earlier |= matches!(filter, Filter::Chosen(_) | Filter::ChosenNumberIs(_));
                self.x |= matches!(
                    filter,
                    Filter::Stat {
                        value: StatValue::X | StatValue::XPlus(_),
                        ..
                    }
                );
                self.hidden |= matches!(filter, Filter::SharesColorWithLibraryTop);
            }
            Node::PlacedCounter(_) => {}
        }
    }

    fn note_objects(&mut self, objects: &Objects) {
        const fn is_hidden(zone: Zone) -> bool {
            matches!(zone, Zone::Hand | Zone::Library)
        }
        match objects {
            Objects::Those
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::ExceptThose(_)
            | Objects::ExceptThoseOf(..) => self.before = true,
            Objects::VoteLeaders
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::ChosenPermanent => self.earlier = true,
            Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::AllButLibraryBottom { .. }
            | Objects::LookedAt
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::Everywhere(_) => self.hidden = true,
            Objects::All { zone, filter } | Objects::InZoneOf { zone, filter, .. }
                if is_hidden(*zone) =>
            {
                if matches!(filter, Filter::Any) {
                    self.unseen = true;
                } else {
                    self.hidden = true;
                }
            }
            Objects::CardsIn { zones, .. } => {
                self.unseen |= zones.iter().any(|&zone| is_hidden(zone));
            }
            Objects::This
            | Objects::DiedThisTurnDamagedByThis
            | Objects::Target(_)
            | Objects::AttachedTo
            | Objects::AttachedToOf(_)
            | Objects::Creator
            | Objects::Each
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::TopOfYourGraveyard(_)
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::BlockedEarlierBy(_)
            | Objects::BandedWith(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::Matching(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::CarriedPart(_)
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::Paid(_)
            | Objects::ExiledForThisCost
            | Objects::Other(_)
            | Objects::Pair
            | Objects::And(..) => {}
        }
    }
}

/// Whether `modification` gives a value that an instruction before chose.
fn reads_choice(modification: &Modification) -> bool {
    const fn chosen(protection: &Protection) -> bool {
        if let Protection::Sparing(protection, _) = protection {
            return chosen(protection);
        }
        matches!(
            protection,
            Protection::ChosenColor
                | Protection::ChosenName
                | Protection::ColorlessOrChosenColor
                | Protection::ArtifactOrChosenColor
        )
    }
    if let Modification::AddProtection(protection) = modification {
        return chosen(protection);
    }
    matches!(
        modification,
        Modification::Chosen { .. } | Modification::HexproofFromChosenColor
    )
}
