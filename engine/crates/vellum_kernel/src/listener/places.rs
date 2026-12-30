//! Whether an ability works only in zones where the engine looks for it.
//!
//! Implements: none. Checks card definitions.

use vellum_card::{Ability, AbilityKind, Governed, Zone, ZoneSet};

#[cfg(doc)]
use super::{AWAY, listens_to};

/// Whether the engine finds `ability` wherever it says it works (see [CR 113.6b]): "An ability
/// that states which zones it functions in functions only from those zones." A triggered
/// ability is matched on the battlefield and in the zones of [`AWAY`] ([`listens_to`]).
/// Priority decisions find activated abilities on the battlefield and in hands, graveyards,
/// exile and the command zone and on the stack, and a card's own permissions in its graveyard. Casting reads a spell's own
/// cost changes, limits on its X and its targets and mana spending prohibition on the stack, and priority its split second. A search finds the casting permissions
/// of cards in the library. The mana solver finds a mana ability that exiles its card from its
/// owner's hand ([`crate::table::is_hand_mana`]) in the payer's hand, and one that exiles it from
/// its owner's graveyard ([`crate::table::is_graveyard_mana`]) in the payer's graveyard. Other abilities are found
/// in the usual zone for their kind.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
pub fn found_where_it_works(ability: &Ability) -> bool {
    const ACTIVATION_ZONES: ZoneSet = ZoneSet::BATTLEFIELD
        .union(ZoneSet::of(Zone::Hand))
        .union(ZoneSet::GRAVEYARD)
        .union(ZoneSet::EXILE)
        .union(ZoneSet::of(Zone::Command))
        .union(ZoneSet::STACK);
    match ability.kind() {
        AbilityKind::Triggered => true,
        AbilityKind::Activated => {
            let zones = ability.zones();
            !zones.is_empty() && ACTIVATION_ZONES.includes(zones)
        }
        AbilityKind::Static => {
            ability.works_where_its_kind_does()
                || crate::elsewhere::works(ability)
                // Casting reads eminence of the cards in the command zone as well.
                || crate::elsewhere::cheapens_from_command_zone(ability)
                // A characteristic-defining ability of subtypes is read of the card wherever
                // it is (see CR 604.3).
                || ability.defines_own_subtypes()
                // A move reads whether the object keeps its counters in the zone it leaves.
                || ability.loses_counters_in().is_some()
                || (ability.permits_cast_while_searching()
                    && ability.zones() == ZoneSet::of(Zone::Library))
                || ((ability.is_escape()
                    || ability.self_cast_zone() == Some(Zone::Graveyard)
                    || ability.self_play_zone() == Some(Zone::Graveyard)
                    || ability.self_cast_using().is_some())
                    && ability.zones() == ZoneSet::GRAVEYARD)
                // A spell's own change to what it costs is read of its face as its cost is
                // determined, when it is on the stack (see CR 601.2a).
                // Priority reads a spell's split second while it is on the stack (see
                // CR 702.61a).
                || (ability.zones() == ZoneSet::STACK
                    && (ability.forbids_spending_mana()
                        || ability.spends_only_mana_from().is_some()
                        || ability.spends_only_mana_from_basic_lands()
                        || ability.is_split_second()
                        || ability.rule().is_some_and(|rule| {
                            matches!(
                                rule.what,
                                Governed::SpellCosts { .. }
                                    | Governed::SpellXAtMost(_)
            | Governed::SpellXIs(_)
                                    | Governed::CantTargetWhenCasting(_)
                            )
                        })))
                // The effect of a spell that counts cards by name reads it of each card in a
                // graveyard.
                || (ability.zones() == ZoneSet::GRAVEYARD
                    && ability.rule().is_some_and(|rule| {
                        matches!(rule.what, Governed::CountedAsNamedBySpell { .. })
                    }))
                // A companion ability works outside the game, which is no zone: the rules read
                // it of the sideboard's cards before the game begins.
                || (ability.is_companion() && ability.zones().is_empty())
                // A line that works only during a draft works in no zone of a game.
                || (ability.drafting_line().is_some() && ability.zones().is_empty())
                // An action from an opening hand works in no zone either: the rules read it of
                // the cards in the opening hands, once, before the first turn (see CR 103.6).
                || (ability.acts_from_opening_hand() && ability.zones().is_empty())
                // A keyword that lets a card be one of two commanders works before a Commander
                // game begins (see CR 702.124a), so in no zone of a game of two.
                || (ability.commander_keyword_of().is_some() && ability.zones().is_empty())
                // What a deck may hold matters only before a game (see CR 100.2a and see CR 407.3).
                || (ability.is_about_decks() && ability.zones().is_empty())
                // Casting reads a splice ability of the cards in the caster's hand (see
                // CR 702.47a).
                || (ability.splice().is_some() && ability.zones() == ZoneSet::of(Zone::Hand))
        }
        AbilityKind::Mana => {
            ability.works_where_its_kind_does()
                || crate::table::is_hand_mana(ability)
                || crate::table::is_graveyard_mana(ability)
        }
        // A discard reads madness of the card it moves from a hand (see CR 702.35a), and "if an
        // opponent causes you to discard this card" as well, and a
        // move reads the moving card's own replacement of its move, "from anywhere", in every
        // zone it says it works in (see CR 113.6b).
        AbilityKind::Replacement => {
            ability.works_where_its_kind_does()
                || ((ability.is_madness() || ability.replaces_opposing_discard())
                    && ability.zones() == ZoneSet::of(Zone::Hand))
                || (ability.replaces_own_move() && !ability.zones().is_empty())
                // As a permanent enters, the rules look in each graveyard for a card that gives it
                // counters.
                || crate::elsewhere::enters_with_counters(ability).is_some()
                // Learn looks in its player's graveyard for a card that returns instead (see
                // CR 614.1a).
                || (ability.zones() == ZoneSet::GRAVEYARD
                    && ability
                        .replacement()
                        .is_some_and(|r| matches!(r.replaces, vellum_card::Replaced::Learn)))
        }
        AbilityKind::Spell | AbilityKind::ManaChange => ability.works_where_its_kind_does(),
    }
}
