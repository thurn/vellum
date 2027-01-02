//! What a condition or a tally of the turn needs a game to keep.
//!
//! Implements: none. Names the capabilities that readers of the turn's history need.

use vellum_card::trigger::CastNumber;
use vellum_card::{
    Ability, Amount, CardDef, ChoiceEffect, Condition, Effect, Filter, Node, Objects, PastFact,
    PlayerDamage, Span, Subject, Tally, Trigger,
};

use super::super::TableError;
use super::{Capabilities, Capability};
use crate::rule_changes::Unchecked;
use crate::trackers::{Count, TurnFlag};

/// The facts a condition about what happened earlier in the turn needs a game to keep: the spells
/// a player cast, or the combat damage one was dealt or that one dealt. None for any other condition.
pub(super) fn facts_of_the_turn(condition: &Condition) -> Capabilities {
    if matches!(condition, Condition::PutCounterThisTurn(..)) {
        return Capability::LorePutBy.bit();
    }
    if matches!(condition, Condition::AttackedWithThis(_)) {
        return Capability::RemembersAttacks.bit() | Capability::ExiledRemembersAttacks.bit();
    }
    if matches!(condition, Condition::CrewedThisTurnBy(_)) {
        return Capability::ReadsCrewerKinds.bit();
    }
    if matches!(condition, Condition::HadNoCardsInHandAtTurnStart(_)) {
        return Capability::BeganEmptyHanded.bit();
    }
    if matches!(condition, Condition::BeganAsMonarch(_)) {
        return Capability::BeganAsMonarch.bit();
    }
    // Noted where a game notes any damage dealt to a player.
    if let Condition::DamageHistory(damage) = condition {
        let kept = match damage {
            PlayerDamage::ByThis => Capability::ReadsDamagedThisGame,
            PlayerDamage::BySpellThisTurn(_) | PlayerDamage::ControlledLastSpell(_) => {
                Capability::ReadsSpellDamage
            }
        };
        return kept.bit() | Capability::DealtDamageThisTurn.bit();
    }
    if matches!(condition, Condition::PlayerCastSameNameThisTurn(..)) {
        return Capability::TracksSpellNamesCastThisTurn.bit();
    }
    // Whether the object that asks was itself cast tells which of the casts is another one.
    if matches!(condition, Condition::CastAnother(_)) {
        return Capability::TracksSpellCasts.bit() | Capability::RemembersCast.bit();
    }
    if matches!(condition, Condition::CastSpellOfColor(..)) {
        Capability::SpellColorsCast.bit()
    } else if matches!(
        condition,
        Condition::CastSpellThisTurn(..) | Condition::FirstCastThisTurn { .. }
    ) {
        Capability::TracksSpellCasts.bit()
    } else if matches!(
        condition,
        Condition::DealtCombatDamageBy { .. }
            | Condition::DealtCombatDamageWith { .. }
            | Condition::DealtCombatDamageWithTypeOfThis
    ) {
        Capability::CombatDamageDealt.bit()
    } else {
        Capabilities::NONE
    }
}

/// What an instruction that asks whom its source attacked in an earlier combat needs a game to keep
/// ([`ChoiceEffect::OpponentAtRandom`]).
pub(super) fn of_combats(effect: &Effect) -> Capabilities {
    Capabilities::when(
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: true
                })
            )
        }),
        Capability::RemembersCombats,
    )
}

/// The filter whose spells `node` counts as they become cast: a tally of them
/// ([`Tally::SpellsCastMatching`]) or [`Condition::CastAnother`].
pub(super) fn casts_counted_by(node: Node<'_>) -> Option<&'static Filter> {
    if let Node::Amount(&Amount::Tally(_, Tally::SpellsCastMatching(filter), _))
    | Node::Condition(&Condition::CastAnother(filter)) = node
    {
        Some(filter)
    } else {
        None
    }
}

/// What a filter about what an object did in an earlier combat, in the combat in progress or since
/// a turn ended needs a game to keep: which creatures blocked, which cards were put into a
/// graveyard, which permanents entered, or which creatures could have attacked. None for any other
/// filter.
pub(super) fn object_history(filter: &Filter) -> Capabilities {
    if *filter == Filter::BlockedThisTurn {
        Capability::ReadsBlockedThisTurn.bit() | Capability::BlockDeclarationRules.bit()
    } else if let Filter::Past(fact) = filter {
        match fact {
            PastFact::DealtDamageByThis => {
                Capability::ReadsDamagedThisGame.bit() | Capability::ReadsDamagedPlayers.bit()
            }
            PastFact::DealtDamageToThisThisTurn => {
                Capability::ReadsDamagersOfThis.bit() | Capability::ReadsDamagedPlayers.bit()
            }
            PastFact::WasBlockedThisTurn => {
                Capability::ReadsBecameBlocked.bit() | Capability::BlockDeclarationRules.bit()
            }
            PastFact::AttackedDuringYourLastTurn | PastFact::AttackedDuringControllersLastTurn => {
                Capability::RemembersLastTurnsAttackers.bit()
            }
            // The readers that pass the source look for the capability of any such fact.
            PastFact::TappedToPayForThis => {
                Capability::ReadsTappedToPay.bit() | Capability::ReadsDamagedPlayers.bit()
            }
            PastFact::BlockedOrBecameBlockedSinceYourLastUpkeep => {
                Capability::InBlockSinceUpkeep.bit() | Capability::BlockDeclarationRules.bit()
            }
            // A target's reader looks for both before it passes the source.
            PastFact::PhasedOutWithThis => {
                Capability::ReadsPhasedOutWith.bit() | Capability::ManaValueAmount.bit()
            }
        }
    } else if *filter == Filter::CouldHaveAttackedThisTurn {
        Capability::ReadsPossibleAttackers.bit()
    } else if *filter == Filter::PutIntoGraveyardThisCombat {
        Capability::ReadsCombatArrivals.bit()
    } else if *filter == Filter::EnteredSinceYourLastTurnEnded {
        Capability::ReadsEntriesSinceTurn.bit()
    } else {
        Capabilities::NONE
    }
}

/// What naming `objects`, creatures by the blocks they were in, needs a game to keep: the blocks of
/// the combat in progress, or those of the turn.
pub(super) fn blocks_read(objects: &Objects) -> Capabilities {
    let kept = if let Objects::BlockedOrWasBlockedByThisTurn(_) = objects {
        Capability::ReadsBlocksThisTurn
    } else if let Objects::BlockedThisTurnBy(_) = objects {
        Capability::ReadsWhatBlocked
    } else {
        Capability::ReadsEarlierBlocks
    };
    kept.bit() | Capability::BlockDeclarationRules.bit()
}

/// What reading `tally` of `span` needs a game to keep, besides its place
/// ([`super::facts::tallies_read`]): the flag of a kind kept as yes or no, the game's spells for
/// [`Span::ThisGame`], and for the five counts kept before places were the capability that
/// keeps each at its own place, so a game that reads only those keeps the layout it had.
pub(super) fn tally_capabilities(tally: Tally, span: Span) -> Capabilities {
    if tally.is_flag() {
        return TurnFlag::of_tally(tally)
            .map_or(Capabilities::NONE, |flag| flag.capability().bit());
    }
    if matches!(
        tally,
        Tally::CombatVictimsByName(_) | Tally::CombatSourcesToPlayers
    ) {
        return Capability::CombatDamageDealt.bit();
    }
    if span == Span::ThisGame {
        return Capability::SpellsCastThisGame.bit();
    }
    if matches!(tally, Tally::SpellsPaidFrom(_)) {
        return Capability::TracksSpellCasts.bit() | Capability::MarksMana.bit();
    }
    if matches!(
        tally,
        Tally::SpellsCastFromHand
            | Tally::SpellsCastMatching(_)
            | Tally::InstantsAndSorceriesCast
            | Tally::SpellsCastManaValue
            | Tally::GreatestCastManaValue(_)
            | Tally::SpellCardTypes
    ) {
        return Capability::TracksSpellCasts.bit();
    }
    if tally == Tally::CombatDamageTaken {
        return Capability::CombatDamageDealt.bit();
    }
    // The rules note damage to a player only in a game that asks whether one was dealt any.
    if matches!(tally, Tally::DamageTaken | Tally::NoncombatDamageTaken) {
        return Capability::DealtDamageThisTurn.bit();
    }
    // A source that has left is asked about as it last existed (see CR 608.2h).
    if matches!(tally, Tally::DamageTakenFrom(_)) {
        return Capability::DealtDamageThisTurn.bit()
            | Capability::AddsUpDamageFrom.bit()
            | Capability::DamageTriggersReadSource.bit();
    }
    // Which creatures did is noted with the damage each source dealt a player.
    if tally == Tally::DistinctCreaturesDealtDamageTo {
        return Capability::DealtDamageThisTurn.bit()
            | Capability::DamageToPlayersBySource.bit()
            | Capability::CountsCreatureDealers.bit();
    }
    // A copy of a card is a token, so one that was cast remembers it (see CR 707.12).
    if tally == Tally::CreatureSpellCounteredByOpponent {
        return Capability::RemembersCast.bit();
    }
    if matches!(tally, Tally::NoncombatDamage(_)) {
        return Capability::NoncombatDamageByColor.bit();
    }
    if tally == Tally::DamageSources {
        return Capability::RecordsDamageSources.bit();
    }
    // A land tapped for mana is noted as its mana ability is activated.
    if tally == Tally::LandsTappedForMana {
        return Capability::WatchesManaActivations.bit();
    }
    // A creature that attacked earlier in the turn is told by its tracker.
    if tally == Tally::CreaturesAttacked {
        return Capability::AttackedThisTurn.bit();
    }
    Count::of_tally(tally)
        .and_then(Count::capability)
        .map_or(Capabilities::NONE, Capability::bit)
}

/// The places in `defs` of the cards that ask how often a player cycled a card with their name
/// ([`Condition::CycledThisNameAtLeast`]).
pub(super) fn asking_cycles(defs: &[&CardDef]) -> Vec<usize> {
    asking(defs, |condition| {
        matches!(condition, Condition::CycledThisNameAtLeast(_))
    })
}

/// The places in `defs` of the cards that ask whether a player cast another spell with their name
/// ([`Condition::CastAnotherOfThisName`]).
pub(super) fn asking_named_casts(defs: &[&CardDef]) -> Vec<usize> {
    asking(defs, |condition| {
        matches!(condition, Condition::CastAnotherOfThisName)
    })
}

/// The places in `defs` of the cards that ask a condition `asked` accepts.
fn asking(defs: &[&CardDef], asked: fn(&Condition) -> bool) -> Vec<usize> {
    let asks = |def: &CardDef| {
        let mut asks = false;
        def.walk(&mut |node| {
            asks |= matches!(node, Node::Condition(condition) if asked(condition));
        });
        asks
    };
    (defs.iter().enumerate())
        .filter(|(_, def)| asks(def))
        .map(|(place, _)| place)
        .collect()
}

/// What a game needs for an effect that lasts for "that combat" ([`Duration::ThatCombat`]): it waits
/// for the combat phase that its ability added, and then ends as an effect until end of combat does.
///
/// [`Duration::ThatCombat`]: vellum_card::Duration::ThatCombat
pub(super) fn that_combat(duration: vellum_card::Duration) -> Capabilities {
    let waits = duration == vellum_card::Duration::ThatCombat;
    Capabilities::when(waits, Capability::WaitsForAddedCombat)
        | Capabilities::when(waits, Capability::BoundDurations)
}

/// What a triggered ability needs that asks, as it resolves, which costs were paid for its source's
/// spell. One that asks only as an intervening "if" triggers only where the cost was paid, so its
/// answer needs no source.
pub(super) fn departed_costs(ability: &vellum_card::Ability) -> Capabilities {
    let asks = |effect: &vellum_card::Effect| {
        let found = std::cell::Cell::new(false);
        effect.walk(&mut |node| {
            if let Node::Condition(Condition::Paid(_)) = node {
                found.set(true);
            }
        });
        found.get()
    };
    // "This creature's controller loses 2 life", once this creature has left (see CR 608.2h).
    let names_controller = |effect: &vellum_card::Effect| {
        let found = std::cell::Cell::new(false);
        effect.walk(&mut |node| {
            if let Node::Players(vellum_card::Players::ControllerOf(vellum_card::Objects::This)) =
                node
            {
                found.set(true);
            }
        });
        found.get()
    };
    let controller = matches!(ability.body(), vellum_card::Behavior::Data(effect) if names_controller(effect))
        && matches!(
            ability.kind(),
            vellum_card::AbilityKind::Triggered | vellum_card::AbilityKind::Activated
        );
    let instructions =
        matches!(ability.body(), vellum_card::Behavior::Data(effect) if asks(effect));
    let modes = || (ability.modes()).is_some_and(|m| m.modes.iter().any(|mode| asks(mode.effect)));
    Capabilities::when(
        controller
            || ability.kind() == vellum_card::AbilityKind::Triggered && (instructions || modes()),
        Capability::ReadsDepartedCosts,
    )
}

/// The filter of each trigger on the nth matching spell ([`CastNumber::counts_matching`]),
/// each count of matching spells ([`casts_counted_by`]), and each filtered
/// [`vellum_card::Governed::SpellCap`] counted by filter, each once (at most
/// [`crate::trackers::CAST_FILTER_PLACES`]).
pub(in crate::table) fn counted_casts(defs: &[&CardDef]) -> Result<Vec<Filter>, TableError> {
    let mut filters = Vec::new();
    for def in defs {
        for face in def.faces {
            let triggers = (face.abilities.iter().chain(face.grants)).filter_map(Ability::trigger);
            for trigger in triggers.flat_map(Trigger::events) {
                if (trigger.cast_number).is_some_and(CastNumber::counts_matching)
                    && let Subject::A(filter) = trigger.subject
                    && !filters.contains(&filter)
                {
                    filters.push(filter);
                }
            }
            super::rule_facts::push_spell_cap_filters(face, &mut filters);
        }
        def.walk(&mut |node| {
            if let Some(filter) = casts_counted_by(node)
                && !filters.contains(filter)
            {
                filters.push(*filter);
            }
        });
        if filters.len() > crate::trackers::CAST_FILTER_PLACES {
            return Err(TableError::Rule {
                card: def.name,
                unchecked: Unchecked::Rules,
            });
        }
    }
    Ok(filters)
}

/// Renown's own "if it isn't renowned" does nothing once its source has left either way, so a
/// game whose only question is that one keeps no row for it.
pub(super) fn reads_renowned(ability: &Ability) -> Capabilities {
    let mut found = Capabilities::NONE;
    let renown = matches!(
        ability.condition(),
        Some(Condition::Not(Condition::Renowned(Objects::This)))
    );
    if !renown {
        ability.walk(&mut |node| {
            if matches!(node, Node::Condition(Condition::Renowned(_))) {
                found = Capability::ReadsRenowned.bit();
            }
        });
    }
    found
}
