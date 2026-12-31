//! The check of a replacement effect that a resolving spell or ability starts for a while.

use super::modifications::{about_a_permanent, about_the_object};
use super::{Checked, Malformed, Scope};
use crate::continuous::Duration;
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

impl Scope<'_> {
    /// An [`Effect::ReplaceUntil`]: "if a card would be put into your graveyard from anywhere
    /// this turn, exile it instead", a replacement effect (see CR 614.1a) of the controller of
    /// the resolving spell or ability, until an end that no object bounds. More tokens may be
    /// created under your control, as "twice that many of those tokens are created instead" says.
    /// Tokens an opponent would create may be created by you instead, and objects that would enter
    /// under an opponent's control may enter under yours.
    /// Other kinds act on objects the filter tells apart by what they are: an
    /// exile instead of a graveyard, more counters on permanents, as "if you would put one or more
    /// +1/+1 counters on a creature you control, put that many plus one" says, an exile instead of
    /// entering ("if a nontoken creature would enter and it wasn't cast"), a shuffle into a library
    /// instead of entering from exile, and a fixed number of
    /// counters that permanents enter with ("each creature you control enters with an additional
    /// +1/+1 counter on it"), or a permanent entering tapped. The exile replacement may also
    /// apply to permanents that an opponent controls ([`about_a_permanent`]), and one of dying
    /// permanents may have each return at the next end step. A floor on the life
    /// that damage leaves you with is accepted too, and so is a die you ignore in a player's next
    /// roll of the turn. A multiplier of
    /// counters is refused: a game asks the order of
    /// replacements (see CR 616.1) only when a static ability among its cards can need it, which one
    /// of these would not say.
    #[allow(clippy::too_many_lines, reason = "one arm per kind of replacement")]
    pub(super) const fn lasting_replacement(
        self,
        replacement: &crate::Replacement,
        duration: Duration,
    ) -> Checked {
        if !matches!(
            duration,
            Duration::EndOfTurn
                | Duration::UntilYourNextTurn
                | Duration::UntilYourNextEndStep
                | Duration::EndOfYourNextTurn
                | Duration::Indefinite
        ) {
            return Err(Malformed::WhileSource);
        }
        if let crate::Replaced::NextEnter(filter) = replacement.replaces {
            return self.next_enter(filter, replacement.rewrite, duration);
        }
        if let crate::Replacement {
            replaces:
                crate::Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: crate::Rewrite::EntersUnder(Players::You),
        } = replacement
        {
            if !about_an_opponents(objects) {
                return Err(Malformed::NotYet(
                    "objects entering under your control other than those that would enter under an opponent's, told apart by what they are",
                ));
            }
            return self.filter(objects);
        }
        // "The next time target player would roll one or more dice this turn": it ends with that roll.
        if let crate::Replacement {
            replaces: crate::Replaced::RollDie(players),
            rewrite: crate::Rewrite::ExtraDieChooseIgnored,
        } = replacement
        {
            if !matches!(duration, Duration::EndOfTurn) {
                return Err(Malformed::NotYet(
                    "a die to ignore in the next roll after this turn",
                ));
            }
            return self.players(players);
        }
        let (filter, counters) = match *replacement {
            _ if super::durations::more_tokens(replacement) => return Ok(()),
            // "Each token that would be created under an opponent's control this turn is created
            // under your control instead."
            crate::Replacement {
                replaces:
                    crate::Replaced::Tokens {
                        players: Players::EachOpponent,
                        first_each_turn: false,
                        of: None,
                    },
                rewrite: crate::Rewrite::CreateUnder(Players::You),
            }
            // "Damage that would reduce your life total to less than 1 reduces it to 1 instead"
            // (see CR 120.3a) is about a player, so there is no filter of objects to check.
            | crate::Replacement {
                replaces: crate::Replaced::DamageTo(Players::You),
                rewrite: crate::Rewrite::DamageLifeFloor(1..),
            } => return Ok(()),
            crate::Replacement {
                replaces: crate::Replaced::PutInto(filter, Zone::Graveyard),
                rewrite: crate::Rewrite::ToZone(Zone::Exile),
            } => (filter, false),
            // "Return it to the battlefield ... at the beginning of the next end step": the delayed
            // ability is one of the face's own.
            crate::Replacement {
                replaces: crate::Replaced::Dies(objects),
                rewrite: crate::Rewrite::ExileUntilNextEndStep(then),
            } => {
                if !self.delays_to_a_step(then) {
                    return Err(Malformed::Delayed);
                }
                (objects, true)
            }
            crate::Replacement {
                replaces: crate::Replaced::Enters { objects, .. },
                rewrite: crate::Rewrite::ToZone(Zone::Exile),
            }
            | crate::Replacement {
                replaces: crate::Replaced::EntersFromExile(objects),
                rewrite: crate::Rewrite::ShuffleIntoLibrary,
            }
            | crate::Replacement {
                replaces:
                    crate::Replaced::Counters {
                        objects,
                        by: None | Some(Players::You),
                        players: None,
                        ..
                    },
                rewrite: crate::Rewrite::Plus(1..),
            }
            | crate::Replacement {
                replaces:
                    crate::Replaced::Enters {
                        objects,
                        not_cast: false,
                    },
                rewrite:
                    crate::Rewrite::EntersWithCounters(_, crate::Amount::Fixed(1..))
                    | crate::Rewrite::EntersTapped,
            } => (objects, true),
            _ => {
                return Err(Malformed::NotYet(
                    "a lasting replacement other than exile, a shuffle instead of entering from exile, more counters, counters to enter with, entering tapped, more tokens, tokens or permanents under your control, a die to ignore or a floor on life lost to damage",
                ));
            }
        };
        // "Creatures your opponents control enter tapped" is read for who would control each.
        if let crate::Rewrite::EntersTapped = replacement.rewrite
            && about_an_opponents(filter)
        {
            return self.filter(filter);
        }
        if !about_the_object(filter, counters) && (counters || !about_a_permanent(filter)) {
            return Err(Malformed::NotYet(
                "a lasting replacement of objects told apart by more than what they are",
            ));
        }
        // The rules read the damage of the ability's target themselves.
        if filter.reads_damaged_by_carried() {
            return self.objects(&crate::Objects::Target(crate::SpecIx::new(0)));
        }
        self.filter(filter)
    }

    /// Whether the face's ability at `then` waits for the beginning of a step.
    const fn delays_to_a_step(self, then: crate::AbilityIx) -> bool {
        let abilities = self.face.abilities;
        then.index() < abilities.len()
            && matches!(abilities[then.index()].trigger(), Some(trigger)
                if trigger.delayed && matches!(trigger.event, crate::TriggerEvent::Step(_)))
    }
}

/// Whether `filter` is of what would enter under an opponent's control, "a creature would enter
/// under an opponent's control": every part of it must hold, one says so, and the others ask only
/// what the object is.
const fn about_an_opponents(filter: &Filter) -> bool {
    let Filter::All(each) = filter else {
        return false;
    };
    let mut an_opponents = false;
    let mut i = 0;
    while i < each.len() {
        if matches!(each[i], Filter::Whose(Players::EachOpponent)) {
            an_opponents = true;
        } else if !about_the_object(&each[i], false) {
            return false;
        }
        i += 1;
    }
    an_opponents
}
