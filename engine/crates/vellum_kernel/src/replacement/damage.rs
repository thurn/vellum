//! Which damage and which recipients a replacement effect of damage may name.
//!
//! Implements: none. Checks whether the engine supports a replacement effect definition.

use vellum_card::{DamageMatch, Filter, Objects, Players, Recipients, Rewrite, Zone};

use super::{Unreplaced, reads_players};

/// Whether the rules can read which damage `matching` is about. A source said to be one object is
/// the permanent with the ability or the one it is attached to: a filter read without a
/// resolution knows no other, and would accept no source.
pub(super) fn damage_match(matching: &DamageMatch) -> Result<(), Unreplaced> {
    // "The other chosen player" is read beside the source's controller, and in no other match.
    if *matching == DamageMatch::BETWEEN_CHOSEN_PLAYERS {
        return Ok(());
    }
    if let Filter::OneOf(objects) = matching.source
        && !matches!(objects, Objects::This | Objects::AttachedTo)
    {
        return Err(Unreplaced::Rewrite);
    }
    damage_recipients(matching.to)
}

/// Whether the rules have code for `rewrite` of the damage `matching` is about, but for a rewrite
/// that names players of its own.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "the caller refuses every rewrite that is none of these"
)]
pub(super) fn is_replaced(matching: &DamageMatch, rewrite: Rewrite) -> bool {
    match rewrite {
        Rewrite::Multiply(2..)
        | Rewrite::Plus(1..)
        | Rewrite::Minus(1..)
        | Rewrite::Prevent(1..)
        | Rewrite::PreventAllBut(1..)
        | Rewrite::PreventAllIfAtMost(1..)
        | Rewrite::AtMost(1..)
        | Rewrite::DealtToSourceController
        | Rewrite::PlusAmount(_)
        | Rewrite::PreventCounted(_)
        | Rewrite::PreventCountedPerSource(_)
        | Rewrite::MayPreventCounted(_)
        | Rewrite::AtLeast(_)
        | Rewrite::PreventAll
        | Rewrite::PreventHalfRoundedUp
        | Rewrite::HalveRoundedDown
        | Rewrite::PreventAndExileTop
        | Rewrite::ExileGraveyardOrLose
        | Rewrite::PreventAndExileFromGraveyard
        | Rewrite::PreventAndGainLife
        | Rewrite::PreventAndCreateTokens(_)
        | Rewrite::PreventAndPutCounter(_)
        | Rewrite::AsCountersOnThis(_)
        | Rewrite::DealtTo(Objects::AttachedTo | Objects::This) => true,
        // Only a permanent has a controller for the damage to go to, or colors.
        Rewrite::DealtToItsController | Rewrite::PreventAllIfSharesColor => {
            matches!(matching.to, Some(Recipients::Permanents(_)))
        }
        // Counters go on a permanent the damage would be dealt to, and only a player mills.
        Rewrite::AsCounters(_)
        | Rewrite::PreventAndAddCountersToDamaged(_)
        | Rewrite::PreventAndShuffleIntoLibrary
        | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
        | Rewrite::InsteadDamagedPlayerMills
        | Rewrite::InsteadDamagedPlayerExiles => given_to_recipient(matching, rewrite),
        // "This creature's controller and that player": the damage is the permanent's own, to a
        // player.
        Rewrite::PreventAndBothDrawHalf => {
            matching.source == Filter::OneOf(&Objects::This)
                && matches!(matching.to, Some(Recipients::Players(_)))
        }
        _ => false,
    }
}

/// Whether each recipient of the damage `matching` is about can be given what `rewrite` puts in
/// place of it: counters are put on a permanent, which may be shuffled into a library, and a player
/// mills or exiles cards.
fn given_to_recipient(matching: &DamageMatch, rewrite: Rewrite) -> bool {
    if matches!(
        rewrite,
        Rewrite::InsteadDamagedPlayerMills | Rewrite::InsteadDamagedPlayerExiles
    ) {
        matches!(matching.to, Some(Recipients::Players(_)))
    } else if let Rewrite::CountersOnThisAndDamagedPlayerMills(_) = rewrite {
        // The counters go on the permanent with the ability, which would deal the damage.
        matching.source == Filter::OneOf(&Objects::This)
            && matches!(matching.to, Some(Recipients::Players(_)))
    } else {
        matches!(matching.to, Some(Recipients::Permanents(_)))
    }
}

/// Whether the rules can read who a damage replacement's damage would be dealt to
/// ([`vellum_card::DamageMatch::to`]): players read for the permanent's controller, the player it
/// is attached to ("dealt to enchanted player") or the one it chose as it entered ("deal damage to
/// the chosen player"), and permanents on the battlefield a filter accepts, the permanent with the
/// ability, or the one it is attached to ("dealt to enchanted creature"). A division is made by a
/// spell as it is cast, which a static ability never is.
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
        if matches!(players, Players::Enchanted | Players::Chosen) {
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
            | Recipients::RandomOpponent
            | Recipients::TargetAndCreatures(_),
        ) => Err(Unreplaced::Players),
        Some(Recipients::Permanents(objects)) => permanents(objects),
        Some(Recipients::Both(who, objects)) => {
            players(who)?;
            permanents(objects)
        }
    }
}
