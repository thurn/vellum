//! Classification of land-play, library-top, graveyard-casting, mana-spending, and player-scoped
//! rule changes for [`super::RuleKind::of`].
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{EquipRule, Governed, Objects, Players, RuleChange, When, Zone};

use super::super::{
    RuleKind, Unchecked, of_a_spells_characteristics, of_library_casts,
    of_library_casts_or_the_chosen_type, of_owner_and_characteristics, paid_beside,
};

/// Classifies the play-from-zone, land-play, mana-spending, and player-stat rule changes.
#[allow(
    clippy::too_many_lines,
    reason = "every play-from-zone rule change is classified explicitly"
)]
pub(super) fn of_play(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    let for_controller = |kind| {
        matches!(rule.players, Players::You)
            .then_some(kind)
            .ok_or(Unchecked::Players)
    };
    let supported_players = matches!(
        rule.players,
        Players::You | Players::EachOpponent | Players::EachPlayer
    );
    let for_players = |kind| supported_players.then_some(kind).ok_or(Unchecked::Players);
    let of_spells = |spells, kind| {
        of_a_spells_characteristics(spells)
            .then_some(kind)
            .ok_or(Unchecked::Filter)?
    };
    match (rule.what, rule.when) {
        (
            Governed::SpendAsAnyColor(_)
            | Governed::SpendAnyTypeToActivate(Objects::This)
            | Governed::SpendColorAsAnyColor(_, Objects::This),
            When::AsUsual,
        ) => for_controller(RuleKind::SpendAsAnyColor),
        (Governed::Equip(EquipRule::Timing), When::AsInstant) => {
            for_controller(RuleKind::EquipAsInstant)
        }
        (
            Governed::Equip(EquipRule::FirstIsFree | EquipRule::FirstEachTurnIsFree),
            When::AsUsual,
        ) => for_controller(RuleKind::FirstEquipIsFree),
        // A resolved effect alone says it, whose entry one spell uses up.
        (Governed::SpendAnyTypeForOneSpell, When::AsUsual) => {
            for_controller(RuleKind::SpendAnyTypeForOneSpell)
        }
        (Governed::SpendAnyTypeToCast(spells), When::AsUsual) => {
            of_spells(spells, for_controller(RuleKind::SpendAnyTypeToCast))
        }
        (
            Governed::SpendAsAnyColorForAnything
            | Governed::SpendOnlyAs { .. }
            | Governed::SpendColorAsColor { .. },
            When::AsUsual,
        ) => for_players(RuleKind::SpendAsAnyColorForAnything),
        (Governed::SpendAsAnyColorToCast(spells), When::AsUsual) => {
            // "To cast spells you don't own": who owns the spell is read of the card that is cast.
            if of_owner_and_characteristics(spells) {
                for_controller(RuleKind::SpendAsAnyColorToCast)
            } else {
                of_spells(spells, for_controller(RuleKind::SpendAsAnyColorToCast))
            }
        }
        // "The chosen player's maximum hand size is four.": of the player the permanent chose.
        (Governed::MaximumHandSize(_), When::AsUsual) => (supported_players
            || matches!(rule.players, Players::Chosen))
        .then_some(RuleKind::MaximumHandSize)
        .ok_or(Unchecked::Players),
        (Governed::ExtraLandPlays(n), When::AsUsual) if n > 0 => {
            for_players(RuleKind::ExtraLandPlays)
        }
        (Governed::PlayLands, When::Never) => {
            super::super::land_plays::play_lands_players_allowed(rule.players, supported_players)
                .then_some(RuleKind::CantPlayLands)
                .ok_or(Unchecked::Players)
        }
        (
            Governed::PlayLandsNamed(vellum_card::Named::SpellChosen | vellum_card::Named::Chosen),
            When::Never,
        ) => for_players(RuleKind::CantPlayLandsNamed),
        // The filter is read of the land card's own characteristics, as a spell's is.
        (Governed::PlayMatchingLands(lands), When::Never) => {
            if super::super::graveyard::reads_card(*lands) {
                for_players(RuleKind::CantPlayLandsNamed)
            } else {
                Err(Unchecked::Filter)
            }
        }
        // The filter is read of permanents, for the controller of the one that says it.
        (
            Governed::PlayLandsNamed(
                vellum_card::Named::OfPermanent(permanents)
                | vellum_card::Named::NonbasicOfPermanent(permanents),
            ),
            When::Never,
        ) => {
            if super::super::of_a_permanent(*permanents) {
                for_players(RuleKind::CantPlayLandsNamed)
            } else {
                Err(Unchecked::Filter)
            }
        }
        (Governed::PayLifeFromLibrary, When::AsUsual) => for_players(RuleKind::PayLife),
        (Governed::PlayLandsFrom(Zone::Graveyard), When::Never) => {
            for_players(RuleKind::CantCastFromZone)
        }
        (Governed::PlayLandsFrom(Zone::Graveyard | Zone::Library), When::AsUsual) => {
            for_players(RuleKind::PlayLandsFrom)
        }
        // The filter is read of the land card's own characteristics, as a spell's is.
        (
            Governed::PlayMatchingLandsFrom {
                zone: Zone::Graveyard,
                lands,
            },
            When::AsUsual,
        ) => {
            if super::super::graveyard::reads_card(lands) {
                for_players(RuleKind::PlayLandsFrom)
            } else {
                Err(Unchecked::Filter)
            }
        }
        (
            Governed::PlayMatchingLandsFrom {
                zone: Zone::Library,
                lands,
            },
            When::AsUsual,
        ) => of_spells(lands, for_players(RuleKind::PlayLandsFrom)),
        // "As though it had flash" is of a spell cast for its own costs under this permission.
        (Governed::CastFromLibraryTop { spells, .. }, When::AsUsual)
        | (
            Governed::CastFromLibraryTop {
                spells,
                pay_life: false,
            },
            When::AsInstant,
        ) => {
            if !of_library_casts_or_the_chosen_type(spells) {
                return Err(Unchecked::Filter);
            }
            for_players(RuleKind::CastFromLibraryTop)
        }
        (
            Governed::CastFromLibraryTopOnceEachTurn { spells }
            | Governed::PlayFromLibraryTopOnceEachTurn { cards: spells }
            | Governed::CastFromLibraryTopWithHaste(spells)
            | Governed::CastTopWithCounter { spells, .. },
            When::AsUsual,
        ) => {
            // The counter goes with any permanent that says it, so it asks nothing of one.
            let of_one = matches!(rule.what, Governed::CastTopWithCounter { .. })
                && spells.shares_card_type_with().is_some();
            if of_one || !of_library_casts(spells) {
                return Err(Unchecked::Filter);
            }
            for_players(RuleKind::CastFromLibraryTop)
        }
        (Governed::CastFromLibraryTopWithParts { spells, parts }, When::AsUsual) => {
            if !paid_beside(spells, parts) {
                return Err(Unchecked::Filter);
            }
            for_players(RuleKind::CastFromLibraryTop)
        }
        (Governed::PlotFromLibraryTop, When::AsUsual) => for_players(RuleKind::PlotFromLibraryTop),
        (Governed::PlayOpponentLibraryTop { .. }, When::AsUsual) => {
            for_players(RuleKind::PlayOpponentLibraryTop)
        }
        (Governed::PlayFromHandOf { .. }, When::AsUsual) => {
            for_controller(RuleKind::PlayFromHandOf)
        }
        (Governed::PlayOtherGraveyardsAsYours, When::AsUsual) => {
            for_players(RuleKind::PlaysOtherGraveyards)
        }
        (
            Governed::CastFromGraveyard { .. }
            | Governed::CastFromGraveyardForLife(_)
            | Governed::GraveyardKeyed { .. },
            When::AsUsual,
        ) => super::super::graveyard::of_casts(rule.what).and_then(for_players),
        // For the card's own costs, and one cast, which a resolved effect's entry counts.
        (
            Governed::CastOnceFromGraveyard { spells, .. }
            | Governed::CastOnceFromGraveyardOf { filter: spells, .. }
            | Governed::CastFromOwnGraveyardExiling(spells)
            | Governed::CastTopOfOwnGraveyardExiling(spells)
            | Governed::CastFromAnyGraveyard { spells, .. },
            When::AsUsual,
        ) => of_spells(spells, for_players(RuleKind::CastFromGraveyard)),
        _ => Err(Unchecked::Rule),
    }
}
