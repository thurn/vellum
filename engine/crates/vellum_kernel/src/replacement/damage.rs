//! Which damage and which recipients a replacement effect of damage may name.
//!
//! Implements: none. Checks whether the engine supports a replacement effect definition.

use vellum_card::{DamageMatch, Filter, Objects, Players, Recipients, Zone};

use super::{Unreplaced, reads_players};

/// Whether the rules can read which damage `matching` is about. A source said to be one object is
/// the permanent with the ability or the one it is attached to: a filter read without a
/// resolution knows no other, and would accept no source.
pub(super) fn damage_match(matching: &DamageMatch) -> Result<(), Unreplaced> {
    if let Filter::OneOf(objects) = matching.source
        && !matches!(objects, Objects::This | Objects::AttachedTo)
    {
        return Err(Unreplaced::Rewrite);
    }
    damage_recipients(matching.to)
}

/// Whether the rules can read who a damage replacement's damage would be dealt to
/// ([`vellum_card::DamageMatch::to`]): players read for the permanent's controller, the player it
/// is attached to ("dealt to enchanted player"), and permanents on the battlefield a filter accepts,
/// the permanent with the ability, or the one it is attached to ("dealt to enchanted creature"). A
/// division is made by a spell as it is cast,
/// which a static ability never is.
fn damage_recipients(to: Option<Recipients>) -> Result<(), Unreplaced> {
    let permanents = |objects: Objects| {
        // "Other permanents you control" leaves out the permanent with the ability.
        if let Objects::This
        | Objects::AttachedTo
        | Objects::All {
            zone: Zone::Battlefield,
            ..
        }
        | Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            ..
        }) = objects
        {
            Ok(())
        } else {
            Err(Unreplaced::Rewrite)
        }
    };
    let players = |players: Players| {
        if matches!(players, Players::Enchanted) {
            Ok(())
        } else {
            reads_players(players)
        }
    };
    match to {
        None => Ok(()),
        Some(Recipients::Players(who)) => players(who),
        Some(
            Recipients::PlayersWho(..)
            | Recipients::AttackedBy(_)
            | Recipients::TargetAndCreatures(_),
        ) => Err(Unreplaced::Players),
        Some(Recipients::Permanents(objects)) => permanents(objects),
        Some(Recipients::Both(who, objects)) => {
            players(who)?;
            permanents(objects)
        }
    }
}
