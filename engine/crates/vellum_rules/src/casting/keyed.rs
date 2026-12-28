//! The ways to cast a spell that a keyword of `vellum_card`'s `CostKeyword` table names: when
//! each may be offered, read from the table's condition, zone and window.
//!
//! Implements: CR 702.76a, CR 702.117a, CR 702.133a, CR 702.137a, CR 702.173a, CR 702.187b, CR 702.188a, CR 702.190a, CR 702.196a
//!
//! [CR 702.137a](https://yawgatog.com/resources/magic-rules/#R702137a): "“Spectacle [cost]”
//! means “You may pay [cost] rather than pay this spell’s mana cost if an opponent lost life
//! this turn.”" [CR 702.117a](https://yawgatog.com/resources/magic-rules/#R702117a):
//! "“Surge [cost]” means “You may pay [cost] rather than pay this spell’s mana cost as you
//! cast this spell if you or one of your teammates has cast another spell this turn.”" Both
//! conditions are read for the caster as the costs are proposed, before the spell becomes
//! cast, so surge never counts its own spell.
//!
//! [CR 702.188a](https://yawgatog.com/resources/magic-rules/#R702188a): "“Web-slinging
//! [cost]” means “You may cast this spell by paying [cost] and returning a tapped creature you
//! control to its owner’s hand rather than paying its mana cost.”" The return is a part of
//! the option's cost, paid as every other chosen part is. A spell may also be given it by
//! another card's rule change, whose casts `casting::legal::granted` offers.
//!
//! [CR 702.133a](https://yawgatog.com/resources/magic-rules/#R702133a): "“Jump-start” means
//! “You may cast this card from your graveyard if the resulting spell is an instant or
//! sorcery spell by discarding a card as an additional cost to cast it” and “If this spell
//! was cast using its jump-start ability, exile this card instead of putting it anywhere else
//! any time it would leave the stack.”" The exile is started as the spell is put on the stack
//! (`stack::begin_graveyard_cast`).
//!
//! [CR 702.173a](https://yawgatog.com/resources/magic-rules/#R702173a): "“Freerunning [cost]”
//! means “You may pay [cost] rather than pay this spell’s mana cost if a player was dealt
//! combat damage this turn by a creature that, at the time it dealt that damage, was an
//! Assassin creature or a commander under your control.”" The damage is noted as it is dealt
//! (`combat::damage::records`), so what became of the creature since changes nothing. It
//! changes no timing: a sorcery is cast only when a sorcery could be.
//!
//! [CR 702.76a](https://yawgatog.com/resources/magic-rules/#R70276a): "“Prowl [cost]” means “You
//! may pay [cost] rather than pay this spell’s mana cost if a player was dealt combat damage this
//! turn by a source that, at the time it dealt that damage, was under your control and had any of
//! this spell’s creature types.”" The damage is noted as freerunning's is, for each creature type
//! that a card with prowl in the game prints. It changes no timing.
//!
//! [CR 702.187b](https://yawgatog.com/resources/magic-rules/#R702187b): "“Mayhem [cost]”
//! means “As long as you discarded this card this turn, you may cast it from your graveyard by
//! paying [cost] rather than paying its mana cost.”" Its condition is read for the caster, so
//! in a game whose players share a graveyard only the player who discarded the card may cast
//! it. It changes no timing: a creature card is cast only when a creature could be.
//!
//! [CR 702.190a](https://yawgatog.com/resources/magic-rules/#R702190a): "“Sneak [cost]” means
//! “Any time you could cast an instant during your declare blockers step, you may cast this
//! spell by paying [cost] and returning an unblocked creature you control to its owner’s hand
//! rather than paying this spell’s mana cost.”" Its window is [`window_open`]; its casts are
//! offered apart from the ordinary ones (`costs::window_sets`), and the return is a part of
//! its cost.
//!
//! [CR 702.196a](https://yawgatog.com/resources/magic-rules/#R702196a): "“Beam me up [cost]”
//! means “You may cast this card from your graveyard if the resulting spell is an instant or
//! sorcery spell by paying [cost] and returning a creature you control to its owner’s hand
//! rather than paying its mana cost” and “If the beam me up cost was paid, exile this card
//! instead of putting it anywhere else any time it would leave the stack.”" The return is a part
//! of the option's cost, as web-slinging's is, and the exile is started as jump-start's is.

use crate::card::{CostKeyword, Face};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, TurnStep, Zone};
use crate::table::GameTable;

/// Whether a face may be cast with `keyword`'s way: `GRAVEYARD` says the card is cast from
/// its owner's graveyard, `alternative` that another alternative cost is already applied (a
/// permission to cast it without paying its mana cost), and `meets_condition` reads a
/// condition for the caster. The one-alternative rule (see CR 118.9a) is counted by the
/// caller, from `CastingOption::is_alternative`.
pub(super) fn offered<const GRAVEYARD: bool>(
    keyword: CostKeyword,
    face: &Face,
    alternative: bool,
    meets_condition: &dyn Fn(&crate::card::Condition) -> bool,
) -> bool {
    let zone_holds = match keyword.zone() {
        // Jump-start and beam me up: "if the resulting spell is an instant or sorcery spell".
        // Mayhem casts a card of any type.
        Zone::Graveyard => {
            GRAVEYARD
                && (!keyword.casts_only_instants_and_sorceries() || face.is_instant_or_sorcery())
        }
        Zone::Library
        | Zone::Hand
        | Zone::Battlefield
        | Zone::Exile
        | Zone::Stack
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Outside
        | Zone::Ante
        | Zone::Command => !GRAVEYARD,
    };
    zone_holds
        && !(alternative && keyword.alternative())
        && keyword.condition().is_none_or(meets_condition)
}

/// Whether `player` may cast a spell for a cost that only sneak's window allows now: during
/// their own declare blockers step, "any time you could cast an instant" (CR 702.190a above),
/// so not while an effect lets them cast spells only as a sorcery. That an unblocked attacker
/// they control is there to return is checked with the rest of the cost.
#[cold]
#[inline(never)]
pub(super) fn window_open<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> bool {
    player == s.turn().active()
        && s.turn().step() == TurnStep::DeclareBlockers
        && !rule_change::cast_only_as_sorcery(s, t, player, face)
}
