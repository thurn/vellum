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
    Ability, Behavior, CardDef, ChosenKind, Draws, Effect, Objects, Players, Replaced, Replacement,
    Rewrite, Types, Zone, ZoneSet,
};

use crate::event::{ReplacementKind, Replaces};
use crate::filter::reads;

mod chosen;
mod damage;
mod draw;
mod linked;
mod objects;
use objects::with_objects;
mod unreplaced;

use chosen::{chooses_among, permanents_chosen};
pub use draw::{Instead, instead_of_drawing, replaces_draws};
use draw::{draw_kinds, starts_next_draw, starts_next_loss};
pub use unreplaced::Unreplaced;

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
    // which permanents have them ([`crate::table::Capability::GrantsDamageReplacement`],
    // [`crate::table::Capability::MayDieOntoLibrary`],
    // [`crate::table::Capability::GrantsLeavingExiled`],
    // [`crate::table::Capability::GrantsOtherReplacement`]).
    let mut granted = (def.faces.iter().flat_map(|face| face.grants)).filter(|ability| {
        crate::listener::replaces_for_itself(ability)
            || crate::listener::replaces_another_event(ability).is_some()
    });
    kinds(def, &mut granted)?;
    let mask = kinds(def, &mut def.faces.iter().flat_map(|face| face.abilities))?;
    let mut started = Replaces::NONE;
    if starts_next_draw(def) {
        started = started | ReplacementKind::Draw | ReplacementKind::DrawInstructions;
    }
    if starts_next_loss(def) {
        started = started | ReplacementKind::LosingGame;
    }
    Ok(mask | started)
}

/// Damage, and moves whose replacement a player chooses, each if every one of `defs` that replaces
/// such an event does so only from the battlefield
/// ([`GameTable::replaces_only_in_play`](crate::GameTable::replaces_only_in_play)). `replaces` holds
/// the kinds of each.
///
/// A replacement of a card's own move is read wherever the card is, so a card counts only where it
/// replaces what happens to others, or how it enters itself, which adds no kind.
pub(crate) fn only_in_play(defs: &[&CardDef], replaces: &[Replaces]) -> Replaces {
    let looked_for = Replaces::kind(ReplacementKind::Damage) | ReplacementKind::MoveChoice;
    let from_play = |ability: &Ability| {
        ability.replacement().is_none_or(|r| {
            ability.zones() == ZoneSet::BATTLEFIELD
                && matches!(
                    r.replaces,
                    Replaced::PutInto(..)
                        | Replaced::PutIntoNotCycled(..)
                        | Replaced::Dies(_)
                        | Replaced::OtherDies(_)
                        | Replaced::Damage(_)
                        | Replaced::DamageTo(_)
                        | Replaced::ThisEnters
                )
        })
    };
    defs.iter()
        .zip(replaces)
        .fold(looked_for, |only, (def, &kinds)| {
            let mut abilities = def.faces.iter().flat_map(|face| face.abilities);
            if kinds.common(only) == Replaces::NONE || abilities.all(from_play) {
                only
            } else {
                only.without(kinds)
            }
        })
}

/// The kinds of event that `abilities`, each of a face of `def` or granted by one, replace, or
/// the first the engine cannot apply ([`check`]).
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
                | Rewrite::ExchangeRulesTextWithChosen(_)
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
            // "As this enters, discard your hand" and "sacrifice all lands you control". The card
            // checks hold the first to the whole hand.
            (Replaced::ThisEnters, Rewrite::Also)
                if matches!(
                    ability.body(),
                    Behavior::Data(
                        Effect::Discard {
                            player: Players::You,
                            count: vellum_card::Amount::Count(Objects::InZoneOf {
                                zone: Zone::Hand,
                                players: Players::You,
                                filter: vellum_card::Filter::Any,
                            }),
                        } | Effect::Sacrifice(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        })
                    )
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
            // (`Pending::EnterChoosing`), which an anchor word and a word of each player are not.
            // Neither are two basic land types, which are two questions.
            (
                Replaced::ThisEnters,
                Rewrite::Choose(
                    ChosenKind::Anchor
                    | ChosenKind::WordOfEach
                    | ChosenKind::SecondBasicLandType,
                    _,
                ),
            )
                if def.faces.iter().any(|face| face.types.contains(Types::LAND)) =>
            {
                return Err(Unreplaced::Rewrite);
            }
            // As above: a land being played asks for one value alone, among those printed.
            (
                Replaced::ThisEnters,
                Rewrite::ChooseNamesWithOpponent { .. }
                | Rewrite::ChooseSharedCardType(_)
                | Rewrite::ChooseKeywords { .. },
            )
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
            | (
                Replaced::Destroyed(Objects::AttachedTo) | Replaced::DestroyedMatching(_),
                Rewrite::Instead,
            )
                if matches!(ability.body(), Behavior::Data(effect) if !effect.asks()) => {}
            // Dredge and the return instead of a learn work from a graveyard, not the battlefield,
            // so they add no kind to the mask the layers fold over permanents: the game's table says
            // whether any card has dredge ([`crate::table::Capability::Dredge`]), and learn looks in
            // the graveyard itself.
            // The regeneration of its own permanent is found as another effect of a destruction is.
            (Replaced::Destroyed(Objects::This), Rewrite::Regenerate)
            | (Replaced::Draw(Players::You, Draws::Each), Rewrite::Dredge(1..))
            | (Replaced::Learn, Rewrite::ReturnToBattlefield)
            // The card chosen as this becomes attached, one exiled with it, is asked for as it is
            // attached, and so are a name, a creature type and a color, also as it enters attached, in a game with [`crate::table::Capability::ActsAsAttached`].
            | (
                Replaced::ThisAttaches(_),
                Rewrite::ChooseCard(
                    Objects::ExiledWithThis | Objects::Matching(Objects::ExiledWithThis, _),
                )
                | Rewrite::Choose(ChosenKind::CardName, _)
                | Rewrite::Choose(ChosenKind::CreatureType | ChosenKind::Color, None),
            )
            | (
                Replaced::ThisTransforms,
                Rewrite::AttachToChosenPlayer
                | Rewrite::Choose(ChosenKind::Player | ChosenKind::Opponent, None),
            )
            | (
                Replaced::ThisEnters,
                Rewrite::SacrificeAllFirst(_)
                | Rewrite::EntersTapped
                | Rewrite::NoteLifeTotal
                | Rewrite::PayLifeAsEnters
                | Rewrite::PayLifeAsEntersUpTo(_)
                | Rewrite::LoseLifeAsEnters(_)
                | Rewrite::EntersPrepared
                | Rewrite::BecomesDay
                | Rewrite::Sunburst
                | Rewrite::Compleated
                | Rewrite::OrderPlanarTopTwo
                | Rewrite::EntersTappedUnlessFewLands(_)
                | Rewrite::EntersTappedUnlessYouControl(..)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::EnterTappedForCounters(..)
                | Rewrite::RevealOrControlCounter { .. }
                | Rewrite::EntersTappedUnlessRevealOrControl(_)
                | Rewrite::EntersTappedUnlessReveal(_)
                | Rewrite::ReturnToBattlefield
                | Rewrite::EntersWithCounters(..)
                | Rewrite::EnterWithRolledCounters(_)
                | Rewrite::EnterWithRolledBasePt { .. }
                | Rewrite::EntersWithCountersAs(..)
                | Rewrite::EntersWithCountersAnd(..)
                | Rewrite::EntersWithCountersAndAbility(..)
                | Rewrite::Choose(..)
                | Rewrite::ChooseByOpponent(_)
                | Rewrite::ChooseOpponentSecretly
                | Rewrite::ChooseNamesWithOpponent { .. }
                | Rewrite::ChooseRandomNumber { .. }
                | Rewrite::ChooseSharedCardType(1..)
                | Rewrite::ChooseKeywords {
                    count: 1..=2,
                    ..
                }
                | Rewrite::EntersAttachedToChosen(_)
                | Rewrite::ChoosePermanent { .. }
                | Rewrite::ExchangeRulesTextWithChosen(_)
                | Rewrite::PutCounterOnControlled { .. }
                | Rewrite::ForEach { .. }
                | Rewrite::Tribute(_)
                | Rewrite::EntersUnderChosenOpponent
                | Rewrite::MayAddCounter { .. }
                | Rewrite::EntersWithChoiceOfCounters([_, _, ..])
                | Rewrite::EntersWithChosenCounters { .. }
                | Rewrite::EntersWithCounterChoice { .. }
                | Rewrite::EnterAsCopy { .. }
                | Rewrite::EnterAsCopyWithCounter { .. }
                | Rewrite::EnterAsCopyGaining { .. }
                | Rewrite::EnterAsCopyThenGain { .. }
                | Rewrite::EnterAsCopyWithCounters { .. }
                | Rewrite::CopyOneExilePair { .. }
                | Rewrite::EnterAsCopyWithCopiedCounters { .. }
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
                | Rewrite::MayAttachTo(_)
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
            )
            // No game rolls a planar die, so no kind of event is watched for it.
            | (Replaced::RollDie(_), Rewrite::ExtraPlanarDie) => {}
            // The discard moves the card itself, inside whatever instruction or payment makes it,
            // which does not say that a permanent may enter: a card that asks something as it
            // enters could ask in a run that cannot wait for the answer.
            (
                Replaced::DiscardedByOpponent,
                Rewrite::ToZone(Zone::Battlefield)
                | Rewrite::ToZoneWithCounters(Zone::Battlefield, _, 1..),
            ) if !def.faces.iter().any(vellum_card::Face::asks_as_enters) =>
            {
                mask = mask | ReplacementKind::Discard;
            }
            // The player who discards is asked before the card moves, so the runs of a game with
            // one must be able to wait for the answer.
            (Replaced::ControllerDiscardsByOpponent, Rewrite::MayRevealToLibraryTop)
            | (Replaced::ControllerDiscardsByEffect, Rewrite::EffectDiscardToTop) => {
                mask = mask | ReplacementKind::Discard | ReplacementKind::MoveChoice;
            }
            // The player chooses what they sacrifice once the instruction that put the permanent
            // there is done, so the runs of a game with one must be able to wait for the answer.
            // The interpreter reads the players, "an opponent who controls at least as many lands as
            // you do" among them.
            (Replaced::EntersFor { players, .. }, Rewrite::ThenSacrifice(_)) => {
                let whose = if let Players::Who(&whose, _) = players {
                    whose
                } else {
                    players
                };
                reads_players(whose)?;
                mask = mask | ReplacementKind::Entry | ReplacementKind::MoveChoice;
            }
            // The engine pays a discard from the hand, a sacrifice or an exile from the graveyard, of
            // a number of objects.
            (Replaced::ThisEnters, Rewrite::EntersUnless { cost, .. })
                if cost.paid_to_enter().is_some() => {}
            (Replaced::Draw(players, _), rewrite @ (Rewrite::Instead | Rewrite::MayInstead)) => {
                reads_players(players)?;
                mask |= draw_kinds(ability, matches!(rewrite, Rewrite::MayInstead))?;
            }
            (Replaced::Draw(players, Draws::Each), Rewrite::DrawFromBottom) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::DrawFromBottom;
            }
            (Replaced::DrawOfAny(players), Rewrite::Plus(n)) if n > 0 => {
                reads_players(players)?;
                mask = mask | ReplacementKind::DrawCount;
            }
            // The player who would draw may have to choose which of several applies first, so the
            // runs of a game with one must be able to wait for the answer.
            (Replaced::DrawOfAny(players), Rewrite::SplitOpponentDraw) => {
                if players != Players::EachOpponent {
                    return Err(Unreplaced::Players);
                }
                mask = mask | ReplacementKind::DrawCount | ReplacementKind::DrawInstructions;
            }
            // "If this creature would die, exile it instead", "if another creature would die" or "if
            // a creature dealt damage by this creature this turn would die": replaces moving a permanent from the battlefield to
            // a graveyard.
            (
                Replaced::ThisDies | Replaced::Dies(_) | Replaced::OtherDies(_),
                Rewrite::ToZone(instead),
            ) if instead != Zone::Graveyard => {
                mask = mask | ReplacementKind::Move;
                // Its own card is not linked to it (see CR 400.7).
                if replaces != Replaced::ThisDies {
                    mask = linked::exiled(mask, def, instead);
                }
            }
            // "If this permanent would leave the battlefield, exile it instead": any move of the
            // permanent off the battlefield.
            (Replaced::ThisLeaves, Rewrite::ToZone(Zone::Exile)) => {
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
            // "If this would be put into a graveyard from anywhere, exile it instead": the
            // permanent's own move, applied by its ability. Its card is not linked to it (see
            // CR 400.7).
            (Replaced::ThisPutInto(zone), Rewrite::ToZone(instead)) if zone != instead => {
                mask = mask | ReplacementKind::Move;
            }
            (
                Replaced::PutInto(_, zone) | Replaced::PutIntoNotCycled(_, zone),
                Rewrite::ToZone(instead),
            ) if zone != instead => {
                mask = mask | ReplacementKind::Move;
                if zone == Zone::Battlefield {
                    mask = mask | ReplacementKind::Entry;
                }
                mask = linked::exiled(mask, def, instead);
            }
            // See CR 616.1e: "Any of the applicable replacement and/or prevention effects
            // may be chosen." Exile with counters, or with an extra turn, is a distinct choice
            // from ordinary exile, and
            // so is the bottom of a library, where an owner also orders cards (see CR 401.4).
            (
                Replaced::ThisDies,
                Rewrite::ToZoneWithCounters(Zone::Exile, _, 1..)
                | Rewrite::ExileAndTakeTurn
                | Rewrite::ToLibraryBottom
                | Rewrite::ToHandRevealedUnplayable
                | Rewrite::MayToLibraryTop,
            )
            | (Replaced::PutInto(_, Zone::Graveyard), Rewrite::RevealAndPutOnBottom)
            // Its reflexive ability triggers once the batch has moved.
            | (Replaced::Dies(_), Rewrite::ExileThenTrigger(_))
            // The card's own entry, read from its face or the face it enters as a copy of.
            | (Replaced::ThisEntersUnpaid, Rewrite::ToZone(_)) => {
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
            (Replaced::Enters { not_cast: false, .. }, Rewrite::EnterModified([_, ..])) => {
                mask = mask | ReplacementKind::EntersModified;
            }
            // "Each other creature you control enters with an additional +1/+1 counter on it":
            // counters placed on the entering object, applied with the other replacements of
            // counters as it enters.
            (
                Replaced::Enters {
                    not_cast: false, ..
                }
                | Replaced::EntersNotCastFromHand(_) | Replaced::EntersPlayed(_),
                Rewrite::EntersWithCounters(
                    _,
                    &vellum_card::Amount::Fixed(1..)
                    | &vellum_card::Amount::Tally(..)
                    | &vellum_card::Amount::PlayersWho(..)
                    | &vellum_card::Amount::Power(Objects::This)
                    | &vellum_card::Amount::Toughness(Objects::This)
                    | &vellum_card::Amount::Counters(Objects::This, _)
                    | &vellum_card::Amount::Distinct(
                        vellum_card::Quality::CreatureType,
                        &Objects::All { zone: Zone::Battlefield, .. },
                    )
                    | &vellum_card::Amount::Paid(vellum_card::PaidAmount::ManaSpentFrom {
                        objects: Objects::Those,
                        ..
                    })
                    | &vellum_card::Amount::Paid(vellum_card::PaidAmount::ManaSpentFromType {
                        objects: Objects::Those,
                        ..
                    })
                    | &vellum_card::Amount::Count(&Objects::All {
                        zone: Zone::Battlefield,
                        ..
                    }),
                )
                | Rewrite::EntersTapped
                | Rewrite::EntersTappedAndAttacking,
            ) => {
                mask = mask | ReplacementKind::Counters;
                // What one permanent enters with depends on those that entered before it.
                if let Rewrite::EntersWithCounters(
                    _,
                    vellum_card::Amount::Count(_)
                    | vellum_card::Amount::Distinct(..)
                    | vellum_card::Amount::Power(_)
                    | vellum_card::Amount::Toughness(_)
                    | vellum_card::Amount::Counters(..),
                ) = rewrite
                {
                    mask = mask | ReplacementKind::Entry;
                }
            }
            // The kinds of counter on this permanent are read as each other one enters.
            (
                Replaced::Enters {
                    not_cast: false, ..
                },
                Rewrite::WithEachCounterKindOn(Objects::This),
            ) => mask = mask | ReplacementKind::Counters | ReplacementKind::Entry,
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
            (Replaced::Mill(players), rewrite @ (Rewrite::Plus(1..) | Rewrite::Multiply(2..))) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::Mill;
                if matches!(rewrite, Rewrite::Multiply(_)) {
                    mask = mask | ReplacementKind::MillTimes;
                }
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
                vellum_card::Amount::StartingLife(Players::You) | vellum_card::Amount::Fixed(_),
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
            (Replaced::RadiationLoss, Rewrite::GainThatMuchLife) => {
                mask = mask | ReplacementKind::LifeLoss | ReplacementKind::RadiationLoss;
            }
            (Replaced::LoseLife(players), Rewrite::Multiply(n)) if n > 1 => {
                if !matches!(players, Players::Enchanted) {
                    reads_players(players)?;
                }
                mask = mask | ReplacementKind::LifeLoss;
            }
            (Replaced::CoinFlips { players, .. }, Rewrite::WinFlips) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::CoinFlips;
            }
            // Its player is asked which of two coins to ignore as they flip them, so the runs of a
            // game with one must be able to wait for the answer.
            (
                Replaced::CoinFlips {
                    players,
                    first_each_turn: false,
                },
                Rewrite::FlipTwoIgnoreOne,
            ) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::CoinFlips | ReplacementKind::CoinChoice;
            }
            (Replaced::VillainousChoice(players), Rewrite::AdditionalVillainousChoice) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::VillainousChoice;
            }
            // The new targets of the extra copy are chosen even where the effect that copies the
            // spell asks nothing, so the runs of a game with one must be able to wait for them.
            (Replaced::CopySpell(players), Rewrite::ExtraSpellCopy) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::CopySpell;
            }
            (Replaced::RollDie(players), Rewrite::ExtraDieIgnoreLowest) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::RollDie;
            }
            // Its player is asked whether to change a result or roll again as they roll, so the runs
            // of a game with one must be able to wait for the answer.
            (
                Replaced::RollDie(players),
                Rewrite::AdjustDie { .. }
                | Rewrite::PaidRerollOnce(_)
                | Rewrite::ExchangeDieWithBasePt { .. },
            ) => {
                reads_players(players)?;
                mask = mask | ReplacementKind::RollDie | ReplacementKind::DieChoice;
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
            _ => mask = with_objects(mask, replaces, rewrite)?,
        }
    }
    // An Aura gives the ability to the creature it enchants, whose untap step reads it there.
    if (def.faces.iter()).any(|face| (face.grants.iter()).any(|a| a.removes_to_untap().is_some())) {
        mask = mask | ReplacementKind::Untap;
    }
    Ok(mask)
}
