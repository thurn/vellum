//! The ways to cast a spell that a keyword of `vellum_card`'s `CostKeyword` table names: when
//! each may be offered, read from the table's condition, zone and window.
//!
//! Implements: CR 702.117a, CR 702.133a, CR 702.137a, CR 702.188a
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
//! the option's cost, paid as every other chosen part is.
//!
//! [CR 702.133a](https://yawgatog.com/resources/magic-rules/#R702133a): "“Jump-start” means
//! “You may cast this card from your graveyard if the resulting spell is an instant or
//! sorcery spell by discarding a card as an additional cost to cast it” and “If this spell
//! was cast using its jump-start ability, exile this card instead of putting it anywhere else
//! any time it would leave the stack.”" The exile is started as the spell is put on the stack
//! (`stack::begin_graveyard_cast`).
//!
//! Sneak's declare blockers window is not offered yet, so no sneak cast is.

use crate::card::{CostKeyword, Face};
use crate::state::Zone;

/// Whether a face may be cast with `keyword`'s way: `GRAVEYARD` says the card is cast from
/// its owner's graveyard, `alternative` that another alternative cost is already applied (a
/// permission to cast it without paying its mana cost), and `meets_condition` reads a
/// condition for the caster. The one-alternative rule (see CR 118.9a) is counted by the
/// caller, from `CastingOption::is_alternative`.
pub(super) fn offered<const GRAVEYARD: bool>(
    keyword: CostKeyword,
    face: &Face,
    alternative: bool,
    meets_condition: impl Fn(&crate::card::Condition) -> bool,
) -> bool {
    if keyword.window().is_some() {
        return false;
    }
    let zone_holds = match keyword.zone() {
        // "if the resulting spell is an instant or sorcery spell"
        Zone::Graveyard => GRAVEYARD && face.is_instant_or_sorcery(),
        Zone::Library
        | Zone::Hand
        | Zone::Battlefield
        | Zone::Exile
        | Zone::Stack
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Command => !GRAVEYARD,
    };
    zone_holds
        && !(alternative && keyword.alternative())
        && keyword
            .condition()
            .is_none_or(|condition| meets_condition(condition))
}
