//! The check of the replacement effect an ability makes: whether its rewrite is one the engine
//! carries out.

use super::{Amount, Checked, CostAction, Malformed, Objects, Rewrite, Scope, Zone};

impl Scope<'_> {
    /// Whether the ability's replacement, if it has one, rewrites its event as the engine can.
    pub(super) const fn rewrite(self) -> Checked {
        match self.ability.replacement() {
            Some(replacement) => match replacement.rewrite {
                Rewrite::EnterAsCopy {
                    except: Some(ix), ..
                } if ix.index() >= self.face.excepts.len() => Err(Malformed::Copy),
                Rewrite::EnterAsCopy { zone, .. }
                    if !matches!(zone, Zone::Battlefield | Zone::Graveyard) =>
                {
                    Err(Malformed::Copy)
                }
                Rewrite::None
                | Rewrite::ToZone(_)
                | Rewrite::ToZoneWithCounter(..)
                | Rewrite::ExileLinked
                | Rewrite::EntersTapped
                | Rewrite::EntersUntapped
                | Rewrite::EntersPrepared
                | Rewrite::BecomesDay
                | Rewrite::Sunburst
                | Rewrite::EntersTappedUnlessFewLands(_)
                | Rewrite::EntersTappedUnlessYouControl(..)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::EntersWithCounters(
                    _,
                    Amount::Fixed(_)
                    | Amount::X
                    | Amount::Count(
                        Objects::ExiledWithThis
                        | Objects::Matching(Objects::ExiledWithThis, _)
                        | Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }
                        | Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }),
                    )
                    // "X +1/+1 counters, where X is the greatest power among other creatures you
                    // control": counted before the permanent enters.
                    | Amount::Greatest(
                        _,
                        Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }
                        | Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }),
                    )
                    | Amount::ManaValue(Objects::Paid(CostAction::ReturnToHand))
                    | Amount::Tally(
                        crate::Players::You,
                        crate::Tally::LandsEntered | crate::Tally::InstantsAndSorceriesCast,
                        crate::Span::ThisTurn,
                    )
                    | Amount::ManaSpent(Objects::This)
                    // "The greatest mana value among cards in exile".
                    | Amount::Greatest(
                        crate::Stat::ManaValue,
                        Objects::All {
                            zone: Zone::Exile, ..
                        },
                    ),
                )
                | Rewrite::Instead
                | Rewrite::Also
                | Rewrite::Dredge(_)
                | Rewrite::Choose(..)
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::Multiply(_)
                | Rewrite::Plus(_)
                | Rewrite::PlusToken(_)
                | Rewrite::WinFlips
                | Rewrite::DealtTo(_)
                | Rewrite::PreventAll
                | Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndMill(_)
                | Rewrite::EntersUnless { .. }
                | Rewrite::ForEach { .. }
                | Rewrite::Tribute(_)
                | Rewrite::LookAtHand(_)
                | Rewrite::MayAddCounter { .. }
                | Rewrite::EnterAsCopy { .. }
                | Rewrite::RevealAndShuffleIntoLibrary
                | Rewrite::MayCreateCopiesOf(Objects::AttachedTo) => Ok(()),
                Rewrite::MayCreateCopiesOf(_) => Err(Malformed::Copy),
                Rewrite::PlusAmount(amount) | Rewrite::AtLeast(amount) => self.amount(amount),
                Rewrite::EntersWithCounters(_, Amount::TimesKicked) => self.kicked_counters(),
                // "For each opponent who lost life this turn": its players and condition.
                Rewrite::EntersWithCounters(_, amount @ Amount::PlayersWho(..)) => {
                    self.amount(amount)
                }
                Rewrite::EntersWithCounters(..) => Err(Malformed::EntersWith),
                // Madness's discard works in the hand, and only with a madness cost to cast for.
                Rewrite::Madness => self.madness(),
            },
            None => Ok(()),
        }
    }
}
