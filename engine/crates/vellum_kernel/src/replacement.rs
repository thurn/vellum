//! Replacement effects of static abilities: which of them the engine applies.
//!
//! A replacement says what it replaces ([`Replaced`]) and what happens instead
//! ([`Rewrite`]). [`check`] accepts the pairs the rules have code for and refuses the rest, and
//! a game's card table is built only from cards it accepts
//! ([`crate::table::TableError::Replacement`]). The rules then read what was accepted, with no
//! case for what was refused.
//!
//! A replacement of a draw says what happens instead as an [`Effect`]: a player winning or
//! losing the game, which the rules do directly, or instructions the rules carry out as a
//! resolution would ([`instead_of_drawing`]).
//!
//! Implements: none. Checks whether the engine supports a replacement effect definition.

use vellum_card::{
    Ability, Behavior, CardDef, ChosenKind, Draws, Effect, Filter, Objects, Players, Recipients,
    Replaced, Replacement, Rewrite, Types, Zone, ZoneSet,
};

use crate::event::{ReplacementKind, Replaces};
use crate::filter::reads;

mod chosen;
mod damage;
mod draw;

use chosen::{chooses_among, permanents_chosen};
use damage::damage_match;
use draw::starts_next_draw;
pub use draw::{Instead, instead_of_drawing, replaces_draws};

/// Why the engine cannot apply a replacement effect: the part of it no code reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreplaced {
    /// The rules have no code for this rewrite of this event.
    Rewrite,
    /// A draw is replaced by a Rust body, which the rules cannot run in place of a draw.
    Instead,
    /// Players are read for other than "you", "each opponent" and "each player": a static
    /// ability has no targets, and nothing before it to name one.
    Players,
}

/// [`reads`] as a result.
fn reads_players(players: Players) -> Result<(), Unreplaced> {
    if reads(&players) {
        Ok(())
    } else {
        Err(Unreplaced::Players)
    }
}

/// The kinds of event the static abilities of a card's faces replace ([`Replaces`]), or the
/// first replacement of its faces the engine cannot apply. A replacement of how its own
/// permanent enters is found from the entering object's face, so it adds no kind.
pub(crate) fn check(def: &CardDef) -> Result<Replaces, Unreplaced> {
    // The kinds the granted ones replace are no kinds of the card's own faces: the layers find
    // which permanents have them ([`crate::table::Capability::GrantsDamageReplacement`]).
    let mut granted = (def.faces.iter().flat_map(|face| face.grants))
        .filter(|ability| crate::listener::replaces_own_damage(ability));
    kinds(def, &mut granted)?;
    let mask = kinds(def, &mut def.faces.iter().flat_map(|face| face.abilities))?;
    if starts_next_draw(def) {
        return Ok(mask | ReplacementKind::Draw | ReplacementKind::DrawInstructions);
    }
    Ok(mask)
}

/// The kinds of event that `abilities`, each of a face of `def` or granted by one, replace, or
/// the first the engine cannot apply ([`check`]).
#[allow(
    clippy::too_many_lines,
    reason = "every pair of event and rewrite is classified explicitly"
)]
fn kinds(
    def: &CardDef,
    abilities: &mut dyn Iterator<Item = &'static Ability>,
) -> Result<Replaces, Unreplaced> {
    let mut mask = Replaces::NONE;
    for ability in abilities {
        let Some(&Replacement { replaces, rewrite }) = ability.replacement() else {
            continue;
        };
        // Read from its card's graveyard as each permanent enters, so it adds no kind either
        // ([`crate::table::Capability::GraveyardEntersCounters`]).
        if matches!(replaces, Replaced::Enters { .. }) && ability.zones() == ZoneSet::GRAVEYARD {
            crate::elsewhere::enters_with_counters(ability).ok_or(Unreplaced::Rewrite)?;
            continue;
        }
        match (replaces, rewrite.explicit_counter_count()) {
            // Its controller looks at one opponent's hand as it enters, or names a card of the hands
            // each reveals. A land being played asks what it chooses before it moves
            // (`Pending::EnterChoosing`), so a look or a reveal made by the move would come after
            // the choice: no land has one.
            (
                Replaced::ThisEnters,
                Rewrite::LookAtHand(players) | Rewrite::NameFromHands(players, _),
            ) => {
                if players != Players::EachOpponent {
                    return Err(Unreplaced::Players);
                }
                if def.faces.iter().any(|face| face.types.contains(Types::LAND)) {
                    return Err(Unreplaced::Rewrite);
                }
            }
            // A land being played asks before it moves, as a catalog (`Pending::EnterChoosing`),
            // which a permanent is not. The move keeps one chosen permanent for each that enters.
            (
                Replaced::ThisEnters,
                Rewrite::ChoosePermanent { .. }
                | Rewrite::PutCounterOnControlled { .. }
                | Rewrite::EntersAttachedToChosen(_),
            ) if (def.faces.iter())
                .any(|face| face.types.contains(Types::LAND) || permanents_chosen(face) > 1) =>
            {
                return Err(Unreplaced::Rewrite);
            }
            // "As this creature enters, mill four cards": carried out as it enters.
            (Replaced::ThisEnters, Rewrite::Also)
                if matches!(
                    ability.body(),
                    Behavior::Data(Effect::Mill {
                        player: Players::You,
                        ..
                    })
                ) => {}
            // "As Tibalt enters, you get an emblem", given once the permanent is there.
            (Replaced::ThisEnters, Rewrite::Also)
                if matches!(
                    ability.body(),
                    Behavior::Data(Effect::GetEmblem {
                        player: Players::You,
                        ..
                    })
                ) => {}
            // "As this creature enters, turn all other nontoken creatures face down", on
            // permanents already there.
            (Replaced::ThisEnters, Rewrite::Also)
                if matches!(
                    ability.body(),
                    Behavior::Data(Effect::TurnFaceDown(Objects::Other(Objects::All {
                        zone: Zone::Battlefield,
                        ..
                    })))
                ) => {}
            // A land being played asks what it chooses as a catalog, before it moves
            // (`Pending::EnterChoosing`), which an anchor word is not.
            (Replaced::ThisEnters, Rewrite::Choose(ChosenKind::Anchor, _))
                if def.faces.iter().any(|face| face.types.contains(Types::LAND)) =>
            {
                return Err(Unreplaced::Rewrite);
            }
            // A number range must be non-empty.
            (Replaced::ThisEnters, Rewrite::Choose(ChosenKind::Number { min, max }, _))
                if min > max =>
            {
                return Err(Unreplaced::Rewrite);
            }
            (Replaced::ThisEnters, Rewrite::ChooseRandomNumber { min, max })
                if min > max || max > u32::from(u8::MAX) =>
            {
                return Err(Unreplaced::Rewrite);
            }
            // A value chosen among some offers names by the kind of their cards, or card types.
            (Replaced::ThisEnters, Rewrite::Choose(kind, Some(among)))
                if !chooses_among(kind, among) =>
            {
                return Err(Unreplaced::Rewrite);
            }
            // What this permanent does as it transforms into the face with the ability is read
            // from that face as it is turned up, so it adds no kind. The transform asks what is
            // chosen, and carries out an instruction that asks nothing. Day and night turn a
            // permanent over outside any resolution, where only the attaching of an Aura to a
            // player is done.
            (
                Replaced::ThisTransforms,
                Rewrite::Choose(..) | Rewrite::Also | Rewrite::BecomeCopyOf { .. },
            )
                if def.faces.iter().flat_map(|face| face.abilities)
                    .any(|a| a.is_daybound() || a.is_nightbound()) =>
            {
                return Err(Unreplaced::Rewrite);
            }
            // What is done in place of a destruction, which may be a state-based action, asks nothing
            // either. The game's table says whether any card has one
            // ([`crate::table::Capability::ReplacesDestruction`]), so it adds no kind.
            (Replaced::ThisTransforms, Rewrite::Also | Rewrite::BecomeCopyOf { .. })
            | (Replaced::Destroyed(Objects::AttachedTo), Rewrite::Instead)
                if matches!(ability.body(), Behavior::Data(effect) if !effect.asks()) => {}
            // `(None, Also)` is what a shield of the same face does once it has prevented damage: it
            // replaces no event by itself, and the card's check holds its body.
            // Dredge and the return instead of a learn work from a graveyard, not the battlefield,
            // so they add no kind to the mask the layers fold over permanents: the game's table says
            // whether any card has dredge ([`crate::table::Capability::Dredge`]), and learn looks in
            // the graveyard itself.
            (Replaced::None, Rewrite::Also)
                if matches!(ability.body(), Behavior::Data(effect) if effect.asks()) => {
                    // A shield can ask its controller after it prevents damage, including
                    // combat damage. The step or resolution must be able to pause there.
                    mask = mask | ReplacementKind::Damage;
                }
            // The regeneration of its own permanent is found as another effect of a destruction is.
            (Replaced::None, Rewrite::Also)
            | (Replaced::Destroyed(Objects::This), Rewrite::Regenerate)
            | (Replaced::Draw(Players::You, Draws::Each), Rewrite::Dredge(1..))
            | (Replaced::Learn, Rewrite::ReturnToBattlefield)
            | (
                Replaced::ThisTransforms,
                Rewrite::AttachToChosenPlayer
                | Rewrite::Choose(ChosenKind::Player | ChosenKind::Opponent, None),
            )
            | (
                Replaced::ThisEnters,
                Rewrite::EntersTapped
                | Rewrite::NoteLifeTotal
                | Rewrite::EntersPrepared
                | Rewrite::BecomesDay
                | Rewrite::Sunburst
                | Rewrite::Compleated
                | Rewrite::EntersTappedUnlessFewLands(_)
                | Rewrite::EntersTappedUnlessYouControl(..)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::RevealOrControlCounter { .. }
                | Rewrite::EntersTappedUnlessRevealOrControl(_)
                | Rewrite::EntersTappedUnlessReveal(_)
                | Rewrite::ReturnToBattlefield
                | Rewrite::EntersWithCounters(..)
                | Rewrite::EntersWithCountersAs(..)
                | Rewrite::EntersWithCountersAnd(..)
                | Rewrite::Choose(..)
                | Rewrite::ChooseRandomNumber { .. }
                | Rewrite::EntersAttachedToChosen(_)
                | Rewrite::ChoosePermanent { .. }
                | Rewrite::PutCounterOnControlled { .. }
                | Rewrite::ForEach { .. }
                | Rewrite::Tribute(_)
                | Rewrite::EntersUnderChosenOpponent
                | Rewrite::MayAddCounter { .. }
                | Rewrite::EntersWithChoiceOfCounters([_, _, ..])
                | Rewrite::EntersWithCounterChoice { .. }
                | Rewrite::EnterAsCopy { .. }
                | Rewrite::EnterAsCopyWithCounter { .. }
                | Rewrite::EnterAsCopyWithCounters { .. }
                | Rewrite::EntersAsFlippedForm(_)
                | Rewrite::EntersAsForm(_),
            )
            // Madness works from a hand, as its card is discarded: the discard reads the face of
            // each card it moves, in a game with an option that supplies a triggered ability
            // ([`crate::table::Capability::CastResolutionTriggers`]).
            | (Replaced::Discarded, Rewrite::Madness)
            // What this permanent does as it is turned face up is read from its face as it turns, in
            // a game with [`crate::table::Capability::ActsAsTurnedUp`], so it adds no kind.
            | (
                Replaced::ThisTurnedFaceUp,
                Rewrite::EntersAsForm(_)
                | Rewrite::EnterAsCopy { .. }
                | Rewrite::EntersWithCounters(
                    _,
                    vellum_card::Amount::Fixed(1..)
                    | vellum_card::Amount::Count(
                        Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }
                        | Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }),
                    ),
                ),
            ) => {}
            // The discard moves the card itself, inside whatever instruction or payment makes it,
            // which does not say that a permanent may enter: a card that asks something as it
            // enters could ask in a run that cannot wait for the answer.
            (Replaced::DiscardedByOpponent, Rewrite::ToZone(Zone::Battlefield))
                if !def.faces.iter().any(vellum_card::Face::asks_as_enters) =>
            {
                mask = mask | ReplacementKind::Discard;
            }
            // The player who discards is asked before the card moves, so the runs of a game with
            // one must be able to wait for the answer.
            (Replaced::ControllerDiscardsByOpponent, Rewrite::MayRevealToLibraryTop) => {
                mask = mask | ReplacementKind::Discard | ReplacementKind::MoveChoice;
            }
            // The engine pays a discard from the hand or a sacrifice, of a number of objects.
            (Replaced::ThisEnters, Rewrite::EntersUnless { cost, .. })
                if cost.paid_to_enter().is_some() => {}
            (Replaced::Draw(players, _), Rewrite::Instead) => {
                if !reads(&players) {
                    return Err(Unreplaced::Players);
                }
                mask = mask | ReplacementKind::Draw;
                if let Instead::Instructions = instead_of_drawing(ability)? {
                    mask = mask | ReplacementKind::DrawInstructions;
                }
            }
            // Its player is asked as they draw, so a run of a game with one must be able to wait
            // for the answer, whatever the instructions are.
            (Replaced::Draw(players, _), Rewrite::MayInstead) => {
                if !reads(&players) {
                    return Err(Unreplaced::Players);
                }
                if !matches!(instead_of_drawing(ability)?, Instead::Instructions) {
                    return Err(Unreplaced::Instead);
                }
                mask = mask | ReplacementKind::Draw | ReplacementKind::DrawInstructions;
            }
            (Replaced::DrawOfAny(players), Rewrite::Plus(n)) if n > 0 => {
                if !reads(&players) {
                    return Err(Unreplaced::Players);
                }
                mask = mask | ReplacementKind::DrawCount;
            }
            // "If this creature would die, exile it instead", or "if a creature dealt damage by this
            // creature this turn would die": replaces moving a permanent from the battlefield to
            // a graveyard.
            (Replaced::ThisDies | Replaced::Dies(_), Rewrite::ToZone(instead))
                if instead != Zone::Graveyard =>
            {
                mask = mask | ReplacementKind::Move;
            }
            // "If this card would be put into a graveyard from anywhere, reveal it and shuffle it
            // into its owner's library instead": a move of the card's own, read from its face
            // wherever it is, which the card's face says may replace a move.
            (Replaced::ThisPutInto(zone), Rewrite::RevealAndShuffleIntoLibrary)
                if zone != Zone::Library =>
            {
                mask = mask | ReplacementKind::Move | ReplacementKind::MoveChoice;
            }
            (
                Replaced::PutInto(_, zone) | Replaced::PutIntoNotCycled(_, zone),
                Rewrite::ToZone(instead),
            ) if zone != instead => {
                mask = mask | ReplacementKind::Move;
                if zone == Zone::Battlefield {
                    mask = mask | ReplacementKind::Entry;
                }
                // The card exiled is linked to this permanent (see CR 607.2b), so this exile
                // differs from another permanent's.
                if instead == Zone::Exile && def.faces.iter().any(vellum_card::Face::reads_exiled_with) {
                    mask = mask | ReplacementKind::ExileLink | ReplacementKind::MoveChoice;
                }
            }
            // See CR 616.1e: "Any of the applicable replacement and/or prevention effects
            // may be chosen." Exile with counters, or with an extra turn, is a distinct choice
            // from ordinary exile, and
            // so is the bottom of a library, where an owner also orders cards (see CR 401.4).
            (
                Replaced::ThisDies,
                Rewrite::ToZoneWithCounters(Zone::Exile, _, 1..)
                | Rewrite::ExileAndTakeTurn
                | Rewrite::ToLibraryBottom,
            )
            | (Replaced::PutInto(_, Zone::Graveyard), Rewrite::RevealAndPutOnBottom) => {
                mask = mask | ReplacementKind::Move | ReplacementKind::MoveChoice;
            }
            (
                Replaced::PutInto(_, zone),
                Rewrite::ToZoneWithCounters(Zone::Exile, _, 1..),
            ) if zone != Zone::Exile =>
            {
                mask = mask | ReplacementKind::Move | ReplacementKind::MoveChoice;
            }
            // The body is done once the batch has moved, where nothing can be asked.
            (Replaced::Dies(_), Rewrite::ExileLinked)
                if matches!(ability.body(), Behavior::Data(effect) if !effect.asks()) =>
            {
                mask = mask | ReplacementKind::Move | ReplacementKind::MoveChoice;
            }
            // Entering is a move to the battlefield, replaced as the move's destination is.
            (Replaced::Enters { .. }, Rewrite::ToZone(instead)) if instead != Zone::Battlefield => {
                mask = mask | ReplacementKind::Move | ReplacementKind::Entry;
            }
            (Replaced::Enters { not_cast: false, .. }, Rewrite::EntersWithCountersAs(..)) => {
                mask = mask | ReplacementKind::Counters | ReplacementKind::EntersWithType;
            }
            // "Each other creature you control enters with an additional +1/+1 counter on it":
            // counters placed on the entering object, applied with the other replacements of
            // counters as it enters.
            (
                Replaced::Enters {
                    not_cast: false, ..
                },
                Rewrite::EntersWithCounters(
                    _,
                    &vellum_card::Amount::Fixed(1..)
                    | &vellum_card::Amount::Tally(..)
                    | &vellum_card::Amount::PlayersWho(..)
                    | &vellum_card::Amount::ManaSpentFrom {
                        objects: Objects::Those,
                        ..
                    }
                    | &vellum_card::Amount::Count(&Objects::All {
                        zone: Zone::Battlefield,
                        ..
                    }),
                )
                | Rewrite::EntersTapped,
            ) => {
                mask = mask | ReplacementKind::Counters;
                // What one permanent enters with depends on those that entered before it.
                if let Rewrite::EntersWithCounters(_, vellum_card::Amount::Count(_)) = rewrite
                {
                    mask = mask | ReplacementKind::Entry;
                }
            }
            // What one permanent copies is read as it enters, so like abilities that put permanents
            // onto the battlefield resolve one after another.
            (
                Replaced::Enters {
                    not_cast: false, ..
                },
                Rewrite::EnterAsCopyOf(Objects::AttachedTo | Objects::This),
            ) => mask = mask | ReplacementKind::Entry,
            // "Lands you control enter untapped": applied after the other effects of how a
            // permanent enters.
            (
                Replaced::Enters {
                    not_cast: false, ..
                },
                Rewrite::EntersUntapped,
            ) => {
                mask = mask | ReplacementKind::Counters | ReplacementKind::EntersUntapped;
            }
            (Replaced::Mill(players), Rewrite::Plus(n)) if n > 0 => {
                reads_players(players)?;
                mask = mask | ReplacementKind::Mill;
            }
            (
                Replaced::GainLife(players),
                rewrite @ (Rewrite::Multiply(2..)
                | Rewrite::Plus(1..)
                | Rewrite::LoseThatMuchLife
                | Rewrite::GainNoLife
                | Rewrite::DrawInstead),
            ) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::LifeGain;
                // A draw may ask as the gain is replaced, as a gain with an order to choose does.
                if !matches!(rewrite, Rewrite::Multiply(_)) {
                    mask = mask | ReplacementKind::LifeGainPlus;
                }
            }
            (Replaced::GainLifeByOwnSpellOrAbility, Rewrite::LoseThatMuchLife) => {
                mask = mask | ReplacementKind::LifeGain | ReplacementKind::LifeGainPlus;
            }
            (Replaced::LosingGame(Players::You), Rewrite::ExileSourceAndSetLife(
                vellum_card::Amount::StartingLife(Players::You),
            )) => {
                mask = mask | ReplacementKind::LosingGame;
            }
            // The body is carried out as a resolution carries out instructions.
            (Replaced::LosingGame(Players::You), Rewrite::Instead)
                if matches!(ability.body(), Behavior::Data(_)) =>
            {
                mask = mask | ReplacementKind::LosingGame;
            }
            (Replaced::LifeReducedToZeroOrLess, Rewrite::TransformAndSetLifeOrLose(1..)) => {
                mask = mask | ReplacementKind::LifeLoss | ReplacementKind::LethalLifeLoss;
            }
            (Replaced::LoseLife(players), Rewrite::Multiply(n)) if n > 1 => {
                reads_players(players)?;
                mask = mask | ReplacementKind::LifeLoss;
            }
            (Replaced::CoinFlips { players, .. }, Rewrite::WinFlips) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::CoinFlips;
            }
            (Replaced::RollDie(players), Rewrite::ExtraDieIgnoreLowest) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::RollDie;
            }
            // The player who controls what would counter the spell is offered the card at once, so
            // the runs of a game with one must be able to wait for the answer.
            (Replaced::CounteredByYou, Rewrite::ExileAndMayPlayFree) => {
                mask = mask | ReplacementKind::Countering;
            }
            (Replaced::SearchLibrary(players), Rewrite::SearchTop(1..)) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::SearchLibrary;
            }
            (Replaced::Proliferate(players), Rewrite::Multiply(n)) if n > 1 => {
                reads_players(players)?;
                mask = mask | ReplacementKind::Proliferate;
            }
            (Replaced::Explore(_), Rewrite::ScryFirst(n)) if n > 0 => {
                mask = mask | ReplacementKind::Explore;
            }
            (Replaced::ThisUntapsInUntapStep, Rewrite::RemoveCounterToUntap(_)) => {
                mask = mask | ReplacementKind::Untap;
            }
            (Replaced::BeginTurn, Rewrite::MaySkipTurnToUntap) => {
                mask = mask | ReplacementKind::BeginTurn;
            }
            (Replaced::BeginExtraTurn(players), Rewrite::SkipExtraTurn) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::BeginTurn;
            }
            (Replaced::Damage(matching), Rewrite::Multiply(n)) if n > 1 => {
                damage_match(matching)?;
                mask = mask | ReplacementKind::Damage;
            }
            (
                Replaced::Damage(matching),
                Rewrite::Plus(1..)
                | Rewrite::Prevent(1..)
                | Rewrite::PreventAllBut(1..)
                | Rewrite::PlusAmount(_)
                | Rewrite::PreventCounted(_)
                | Rewrite::MayPreventCounted(_)
                | Rewrite::AtLeast(_)
                | Rewrite::PreventAll
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileTop
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::PreventAndExileFromGraveyard
                | Rewrite::PreventAndGainLife
                | Rewrite::PreventAndCreateTokens(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::AsCountersOnThis(_)
                | Rewrite::DealtTo(Objects::AttachedTo | Objects::This),
            ) => {
                damage_match(matching)?;
                mask = mask | ReplacementKind::Damage;
            }
            (
                Replaced::Damage(matching),
                Rewrite::PreventAndMill(players)
                | Rewrite::PreventAndMillTimes {
                    players,
                    times: 2..,
                },
            ) => {
                damage_match(matching)?;
                reads_players(players)?;
                mask = mask | ReplacementKind::Damage;
            }
            // Counters go on a permanent the damage would be dealt to, and only a player mills.
            (
                Replaced::Damage(matching),
                Rewrite::AsCounters(_)
                | Rewrite::PreventAndAddCountersToDamaged(_)
                | Rewrite::InsteadDamagedPlayerMills,
            ) if damage::given_to_recipient(matching, rewrite) =>
            {
                damage_match(matching)?;
                mask = mask | ReplacementKind::Damage;
            }
            // "This creature's controller and that player": the damage is the permanent's own,
            // to a player.
            (Replaced::Damage(matching), Rewrite::PreventAndBothDrawHalf)
                if matching.source == Filter::OneOf(&Objects::This)
                    && matches!(matching.to, Some(Recipients::Players(_))) =>
            {
                damage_match(matching)?;
                mask = mask | ReplacementKind::Damage;
            }
            // It changes the life lost to damage, so nothing that rewrites the damage itself reads it.
            (Replaced::DamageTo(players), Rewrite::DamageLifeFloor(1..)) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::DamageLifeFloor;
            }
            // A redirection (see CR 614.9) is to the permanent with the ability or its host.
            (
                Replaced::DamageTo(players),
                Rewrite::PreventAll
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::DealtTo(vellum_card::Objects::AttachedTo | vellum_card::Objects::This),
            ) => {
                if !reads(&players) {
                    return Err(Unreplaced::Players);
                }
                mask = mask | ReplacementKind::Damage;
            }
            (
                Replaced::DamageToThis,
                Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndRemoveUpTo(_)
                | Rewrite::PreventAndTrigger(_)
                | Rewrite::PreventAndSourceControllerDraws
                | Rewrite::InsteadSacrificePermanents,
            )
            | (Replaced::NoncombatDamageToThis, Rewrite::PreventAndAddCounters(_))
            | (Replaced::AllLoyaltyFromDamage(_), Rewrite::LeaveOneLoyalty) => {
                mask = mask | ReplacementKind::Damage;
            }
            // Only a multiplier reads the types of the tokens (the rules' `replacement::tokens`).
            (Replaced::Tokens { players, .. }, Rewrite::Multiply(n)) if n > 1 => {
                if !reads(&players) {
                    return Err(Unreplaced::Players);
                }
                mask = mask | ReplacementKind::Tokens;
            }
            (Replaced::Tokens { players, of: None, .. }, Rewrite::PlusTokenTo(types, _))
                if !types.is_empty() =>
            {
                reads_players(players)?;
                mask = mask | ReplacementKind::Tokens;
            }
            // "You may instead": the player who would create the tokens is the one who chooses.
            (
                Replaced::Tokens {
                    players: Players::You,
                    of: None,
                    first_each_turn: false,
                },
                Rewrite::MayCreateInstead([_, ..]),
            )
            | (Replaced::TokensOfSubtypes(_), Rewrite::ReplaceWithTokens([_, ..])) => {
                mask = mask | ReplacementKind::Tokens;
            }
            (
                Replaced::Tokens { players, of: None, .. }
                | Replaced::TokensOfSubtype { players, .. },
                Rewrite::PlusToken(_),
            )
            | (Replaced::Tokens { players, of: None, .. }, Rewrite::PlusTokenEach(_)) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::Tokens;
            }
            // "Are created instead": which tokens have one of the types is asked of each.
            (
                Replaced::Tokens {
                    players,
                    of: Some(types),
                    first_each_turn: false,
                },
                Rewrite::CreateInstead(_),
            ) if !types.is_empty() => {
                reads_players(players)?;
                mask = mask | ReplacementKind::Tokens;
            }
            (Replaced::Surveil(players), Rewrite::Plus(n)) if n > 0 => {
                reads_players(players)?;
                mask = mask | ReplacementKind::Surveil;
            }
            (Replaced::ModularCounters(_), Rewrite::Plus(n)) if n > 0 => {
                mask = mask | ReplacementKind::Counters;
            }
            (Replaced::Tokens { players, of: None, .. }, Rewrite::Plus(n)) if n > 0 => {
                if !reads(&players) {
                    return Err(Unreplaced::Players);
                }
                mask = mask | ReplacementKind::Tokens;
            }
            (
                Replaced::Tokens { players, of: None, .. },
                Rewrite::MayCreateCopiesOf(vellum_card::Objects::AttachedTo),
            ) => {
                if !reads(&players) {
                    return Err(Unreplaced::Players);
                }
                mask = mask | ReplacementKind::Tokens;
            }
            (Replaced::Counters { by, players, .. }, Rewrite::Multiply(n)) if n > 1 => {
                for named in [by, players].into_iter().flatten() {
                    reads_players(named)?;
                }
                mask = mask | ReplacementKind::Counters;
            }
            (
                Replaced::Counters { by, players, .. },
                Rewrite::Plus(1..) | Rewrite::Minus(1..) | Rewrite::HalveRoundedDown,
            ) => {
                for named in [by, players].into_iter().flatten() {
                    reads_players(named)?;
                }
                mask = mask | ReplacementKind::Counters;
            }
            // "If you would get one or more poison counters": the rule its body starts is for the
            // player who would get them, "you".
            (
                Replaced::Counters {
                    by: None,
                    only_effects: false,
                    players: Some(players),
                    ..
                },
                Rewrite::OneThenChangeRule,
            ) => {
                if players != Players::You {
                    return Err(Unreplaced::Players);
                }
                mask = mask | ReplacementKind::Counters;
            }
            (
                Replaced::None
                | Replaced::ThisEnters
                | Replaced::ThisTransforms
                | Replaced::ThisTurnedFaceUp
                | Replaced::Draw(..)
                | Replaced::DrawOfAny(_)
                | Replaced::PutInto(..)
                | Replaced::PutIntoNotCycled(..)
                | Replaced::Dies(_)
                | Replaced::Enters { .. }
                | Replaced::Discarded
                | Replaced::DiscardedByOpponent
                | Replaced::ControllerDiscardsByOpponent
                | Replaced::ThisPutInto(_)
                | Replaced::ThisDies
                | Replaced::Learn
                | Replaced::Destroyed(_)
                | Replaced::NextEnter(_)
                | Replaced::BeginTurn
                | Replaced::BeginExtraTurn(_)
                | Replaced::ThisUntapsInUntapStep
                | Replaced::Damage(_)
                | Replaced::DamageTo(_)
                | Replaced::DamageToThis
                | Replaced::NoncombatDamageToThis
                | Replaced::AllLoyaltyFromDamage(_)
                | Replaced::Tokens { .. }
                | Replaced::TokensOfSubtype { .. }
                | Replaced::TokensOfSubtypes(_)
                | Replaced::ModularCounters(_)
                | Replaced::Mill(_)
                | Replaced::GainLifeByOwnSpellOrAbility
                | Replaced::GainLife(_)
                | Replaced::LosingGame(_)
                | Replaced::LifeReducedToZeroOrLess
                | Replaced::LoseLife(_)
                | Replaced::CoinFlips { .. }
                | Replaced::RollDie(_)
                | Replaced::Explore(_)
                | Replaced::Proliferate(_)
                | Replaced::Surveil(_)
                | Replaced::SearchLibrary(_)
                | Replaced::CounteredByYou
                | Replaced::Counters { .. },
                Rewrite::None
                | Rewrite::ToZone(_)
                | Rewrite::ToZoneWithCounter(..)
                | Rewrite::ToZoneWithCounters(..)
                | Rewrite::ExileLinked
                | Rewrite::EntersTapped
                | Rewrite::EntersUntapped
                | Rewrite::NoteLifeTotal
                | Rewrite::ExileSourceAndSetLife(_)
                | Rewrite::TransformAndSetLifeOrLose(_)
                | Rewrite::DrawInstead
                | Rewrite::LoseThatMuchLife
                | Rewrite::GainNoLife
                | Rewrite::EntersPrepared
                | Rewrite::BecomesDay
                | Rewrite::Sunburst
                | Rewrite::Compleated
                | Rewrite::ForEach { .. }
                | Rewrite::Tribute(_)
                | Rewrite::EntersUnderChosenOpponent
                | Rewrite::EntersUnder(_)
                | Rewrite::EntersAttachedToChosen(_)
                | Rewrite::ChoosePermanent { .. }
                | Rewrite::PutCounterOnControlled { .. }
                | Rewrite::LookAtHand(_)
                | Rewrite::NameFromHands(..)
                | Rewrite::MayAddCounter { .. }
                | Rewrite::EntersTappedUnlessFewLands(_)
                | Rewrite::EntersTappedUnlessYouControl(..)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::RevealOrControlCounter { .. }
                | Rewrite::EntersTappedUnlessRevealOrControl(_)
                | Rewrite::EntersTappedUnlessReveal(_)
                | Rewrite::ReturnToBattlefield
                | Rewrite::EntersWithCounters(..)
                | Rewrite::EntersWithCountersAs(..)
                | Rewrite::EntersWithCountersAnd(..)
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::SkipExtraTurn
                | Rewrite::ExileAndTakeTurn
                | Rewrite::RemoveCounterToUntap(_)
                | Rewrite::Instead
                | Rewrite::MayInstead
                | Rewrite::ToLibraryBottom
                | Rewrite::Also
                | Rewrite::Dredge(_)
                | Rewrite::Choose(..)
                | Rewrite::ChooseRandomNumber { .. }
                | Rewrite::Multiply(_)
                | Rewrite::Plus(_)
                | Rewrite::OneThenChangeRule
                | Rewrite::PlusAmount(_)
                | Rewrite::PreventCounted(_)
                | Rewrite::MayPreventCounted(_)
                | Rewrite::AtLeast(_)
                | Rewrite::PlusToken(_)
                | Rewrite::PlusTokenTo(..)
                | Rewrite::PlusTokenEach(_)
                | Rewrite::ReplaceWithTokens(_)
                | Rewrite::EntersWithChoiceOfCounters(_)
                | Rewrite::EntersWithCounterChoice { .. }
                | Rewrite::WinFlips
                | Rewrite::ExtraDieIgnoreLowest
                | Rewrite::ScryFirst(_)
                | Rewrite::Madness
                | Rewrite::DealtTo(_)
                | Rewrite::RedirectNext { .. }
                | Rewrite::RedirectNextEvent { .. }
                | Rewrite::RedirectAllFrom { .. }
                | Rewrite::PreventAll
                | Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::InsteadDamagedPlayerMills
                | Rewrite::InsteadSacrificePermanents
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndRemoveUpTo(_)
                | Rewrite::PreventAndTrigger(_)
                | Rewrite::PreventAndMill(_)
                | Rewrite::MayCreateInstead(_)
                | Rewrite::CreateInstead(_)
                | Rewrite::PreventAndMillTimes { .. }
                | Rewrite::PreventAndBothDrawHalf
                | Rewrite::PreventAndSourceControllerDraws
                | Rewrite::Regenerate
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileTop
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::PreventAndExileFromGraveyard
                | Rewrite::PreventAndGainLife
                | Rewrite::PreventAndAddCountersToDamaged(_)
                | Rewrite::PreventAndCreateTokens(_)
                | Rewrite::ExileAndMayPlayFree
                | Rewrite::LeaveOneLoyalty
                | Rewrite::Prevent(_)
                | Rewrite::PreventAllBut(_)
                | Rewrite::CreateUnder(_)
                | Rewrite::HalveRoundedDown
                | Rewrite::EnterAsCopyOf(_)
                | Rewrite::DamageLifeFloor(_)
                | Rewrite::Minus(_)
                | Rewrite::AsCounters(_)
                | Rewrite::AsCountersOnThis(_)
                | Rewrite::SearchTop(_)
                | Rewrite::MayRevealToLibraryTop
                | Rewrite::EntersUnless { .. }
                | Rewrite::EntersAsFlippedForm(_)
                | Rewrite::EntersAsForm(_)
                | Rewrite::EnterAsCopy { .. }
                | Rewrite::EnterAsCopyWithCounter { .. }
                | Rewrite::EnterAsCopyWithCounters { .. }
                | Rewrite::RevealAndPutOnBottom
                | Rewrite::RevealAndShuffleIntoLibrary
                | Rewrite::MayCreateCopiesOf(_)
                | Rewrite::AttachToChosenPlayer
                | Rewrite::BecomeCopyOf { .. },
            ) => return Err(Unreplaced::Rewrite),
        }
    }
    // An Aura gives the ability to the creature it enchants, whose untap step reads it there.
    if (def.faces.iter()).any(|face| (face.grants.iter()).any(|a| a.removes_to_untap().is_some())) {
        mask = mask | ReplacementKind::Untap;
    }
    Ok(mask)
}
