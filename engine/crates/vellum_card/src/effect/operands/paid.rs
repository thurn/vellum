//! Whether an instruction, one it holds, or the objects it names read what a cost took.

use super::Operands;
use crate::effect::{Amount, Branches, Effect, Objects};
use crate::filter::Filter;

impl Operands<'_> {
    /// Whether any of them reads what a cost took ([`Objects::Paid`]).
    pub const fn names_paid(&self) -> bool {
        // Every field by name, so that a new one is read here too.
        let Operands {
            players,
            others,
            objects,
            to,
            amount,
            size,
            filter,
            also,
            condition,
            parts,
        } = *self;
        let players = match players {
            Some(players) => players.names_paid(),
            None => false,
        };
        let others = match others {
            Some(players) => players.names_paid(),
            None => false,
        };
        let objects = match objects {
            Some(objects) => objects.names_paid(),
            None => false,
        } || match to {
            Some(objects) => objects.names_paid(),
            None => false,
        };
        let amount = match amount {
            Some(amount) => amount.names_paid(),
            None => false,
        } || match size {
            // "An X/X token, where X is the sacrificed creature's toughness".
            Some(size) => size.names_paid(),
            None => false,
        };
        // "Mana value equal to 1 plus the sacrificed artifact's", "shares a card type with" it.
        let filter = filter_names_paid(filter) || filter_names_paid(also);
        let condition = match condition {
            Some(condition) => condition.names_paid(),
            None => false,
        };
        let mut dealt = false;
        let mut i = 0;
        while i < parts.len() {
            let (to, amount) = &parts[i];
            let recipients = to.operands();
            dealt = dealt || amount.names_paid() || recipients.names_paid();
            i += 1;
        }
        players || others || objects || amount || filter || condition || dealt
    }
}

impl Effect {
    /// Whether it reads what a cost of its spell or ability took ([`Objects::Paid`]), which
    /// the engine does not keep: a card table refuses the definition.
    pub const fn names_paid(&self) -> bool {
        if self.operands().names_paid() || modifications_name_paid(self) || arrival_names_paid(self)
        {
            return true;
        }
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                let mut i = 0;
                while i < effects.len() {
                    if effects[i].names_paid() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Branches::If {
                condition,
                then,
                otherwise,
            } => {
                condition.names_paid()
                    || then.names_paid()
                    || match otherwise {
                        Some(otherwise) => otherwise.names_paid(),
                        None => false,
                    }
            }
            Branches::Repeat {
                body,
                condition,
                action,
                times,
            } => {
                body.names_paid()
                    || match times {
                        Some(times) => times.names_paid(),
                        None => false,
                    }
                    || match condition {
                        Some(condition) => condition.names_paid(),
                        None => false,
                    }
                    || match action {
                        Some(action) => action.names_paid(),
                        None => false,
                    }
            }
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.names_paid(),
            Branches::FirstWilling(accept, decline) => accept.names_paid() || decline.names_paid(),
            Branches::Table(zero_or_less, rows) => {
                if Effect::Sequence(zero_or_less).names_paid() {
                    return true;
                }
                let mut row = 0;
                while row < rows.len() {
                    if Effect::Sequence(rows[row].effect).names_paid() {
                        return true;
                    }
                    row += 1;
                }
                false
            }
            Branches::Flips([won, lost, all]) => {
                won.names_paid() || lost.names_paid() || all.names_paid()
            }
            Branches::Single => {
                if let Effect::Reflexive {
                    condition: Some(condition),
                    ..
                } = self
                {
                    condition.names_paid()
                } else {
                    false
                }
            }
        }
    }
}

/// Whether an amount of power or toughness that a layer modification of `effect` sets or adds reads
/// what a cost took: "gets +X/+0 until end of turn, where X is the sacrificed creature's power".
const fn modifications_name_paid(effect: &Effect) -> bool {
    let modifications = effect.modifications();
    let mut i = 0;
    while i < modifications.len() {
        if let Some((power, toughness)) = modifications[i].pt_amounts()
            && (amount_names_paid(power) || amount_names_paid(toughness))
        {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether the number of a counter that `effect` has a permanent or a token arrive with reads what
/// a cost took.
const fn arrival_names_paid(effect: &Effect) -> bool {
    let counters = effect.arrival_counters();
    let mut i = 0;
    while i < counters.len() {
        if counters[i].1.names_paid() {
            return true;
        }
        i += 1;
    }
    false
}

const fn amount_names_paid(amount: Option<&Amount>) -> bool {
    match amount {
        Some(amount) => amount.names_paid(),
        None => false,
    }
}

/// Whether `filter`, if there is one, reads what a cost took.
pub(in crate::effect) const fn filter_names_paid(filter: Option<&Filter>) -> bool {
    match filter {
        Some(filter) => filter.names_paid(),
        None => false,
    }
}

impl Objects {
    /// Whether it is what a cost took ([`Objects::Paid`]), or is chosen by comparing with that.
    pub const fn names_paid(&self) -> bool {
        match self {
            Objects::Paid(_) | Objects::ExiledForThisCost => true,
            Objects::Other(objects)
            | Objects::AttachedToOf(objects)
            | Objects::ExceptThose(objects)
            | Objects::BandedWith(objects)
            | Objects::BlockedEarlierBy(objects)
            | Objects::BlockedOrWasBlockedByThisTurn(objects)
            | Objects::BlockedThisTurnBy(objects)
            | Objects::ExceptThoseOf(objects, _) => objects.names_paid(),
            Objects::Matching(objects, filter) => objects.names_paid() || filter.names_paid(),
            Objects::All { filter, .. } => filter.names_paid(),
            Objects::InZoneOf {
                players, filter, ..
            }
            | Objects::GraveyardTop { players, filter } => {
                players.names_paid() || filter.names_paid()
            }
            Objects::And(one, other) => one.names_paid() || other.names_paid(),
            Objects::LibraryTop { players, count } | Objects::LibraryBottom { players, count } => {
                players.names_paid() || count.names_paid()
            }
            Objects::DrawnThisTurn(players)
            | Objects::GraveyardBottom(players)
            | Objects::AllButLibraryBottom { players, .. }
            | Objects::RevealedBy(players)
            | Objects::CardsIn { players, .. }
            | Objects::DiscardedBy(players)
            | Objects::MovedForPlayer(players) => players.names_paid(),
            Objects::This
            | Objects::Target(_)
            | Objects::TopOfYourGraveyard(_)
            | Objects::AttachedTo
            | Objects::Creator
            | Objects::RevealedAsNamed
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::Everywhere(_) => false,
        }
    }
}
