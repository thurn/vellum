//! Neighbours of the choices among cards in a hand, library, graveyard or exile, and of those
//! that move a card between zones.

use vellum_card::{
    ChoiceEffect, Effect, FaceDownEffect, Filter, KeywordEffect, LinkedChoice, Players, ZoneSet,
};

use super::super::super::super::leak;
use super::super::super::super::operands::objects;
use super::super::super::super::targets::{Scope, filters_matching};
use super::super::super::accepted;
use super::in_each_graveyard;
use super::{Kind, objects_in};

/// Neighbours for the arms of [`ChoiceEffect`] that `super::neighbours` sends here.
#[allow(clippy::too_many_lines, reason = "one arm per choice")]
pub(super) fn neighbours(choice: ChoiceEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "the caller names every choice that comes here"
    )]
    match choice {
        ChoiceEffect::KeepInGraveyardExileRest { players, keep } => {
            let build = |players, keep| {
                Effect::Choice(ChoiceEffect::KeepInGraveyardExileRest { players, keep })
            };
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, keep));
            for near in [keep.saturating_sub(1), keep.saturating_add(1)] {
                if near > 0 && near != keep {
                    let name = format!("keep {near}");
                    add(Kind::Amount, name, build(players, near));
                }
            }
        }
        // The same exile by other players, and with one zone fewer to choose from.
        ChoiceEffect::ExileOneOfOwn { player, zones } => {
            let build =
                |player, zones| Effect::Choice(ChoiceEffect::ExileOneOfOwn { player, zones });
            let (name, others) = if player == Players::You {
                ("each opponent", Players::EachOpponent)
            } else {
                ("you", Players::You)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, zones));
            for zone in zones.iter() {
                let fewer = build(player, zones.without(ZoneSet::of(zone)));
                if accepted(fewer) {
                    add(Kind::EffectObjects, format!("not from {zone:?}"), fewer);
                }
            }
        }
        ChoiceEffect::PutTappedFromEither {
            player,
            filter,
            zones,
        } => {
            let build = |player, filter, zones| {
                Effect::Choice(ChoiceEffect::PutTappedFromEither {
                    player,
                    filter,
                    zones,
                })
            };
            let (name, others) = if player == Players::You {
                ("each opponent", Players::EachOpponent)
            } else {
                ("you", Players::You)
            };
            add(
                Kind::EffectPlayers,
                name.to_owned(),
                build(others, filter, zones),
            );
            for zone in zones.iter() {
                let fewer = build(player, filter, zones.without(ZoneSet::of(zone)));
                if accepted(fewer) {
                    add(Kind::EffectObjects, format!("not from {zone:?}"), fewer);
                }
            }
        }
        ChoiceEffect::Linked(LinkedChoice::ShuffleThenRevealOne { shuffled, matching }) => {
            let build = |matching| {
                Effect::Choice(ChoiceEffect::Linked(LinkedChoice::ShuffleThenRevealOne {
                    shuffled,
                    matching,
                }))
            };
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(matching, Scope::Card, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::Linked(LinkedChoice::ExileByCardType { player, zone }) => {
            if player != Players::You {
                let changed = ChoiceEffect::Linked(LinkedChoice::ExileByCardType {
                    player: Players::You,
                    zone,
                });
                add(
                    Kind::EffectPlayers,
                    "your graveyard".to_owned(),
                    Effect::Choice(changed),
                );
            }
        }
        ChoiceEffect::RevealForDestroyed { matching } => {
            let build = |matching| Effect::Choice(ChoiceEffect::RevealForDestroyed { matching });
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(matching, Scope::Card, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::DraftExiled { tapped } => {
            let changed = ChoiceEffect::DraftExiled { tapped: !tapped };
            add(
                Kind::Amount,
                format!("tapped {}", !tapped),
                Effect::Choice(changed),
            );
        }
        ChoiceEffect::MayRevealAnyNumberFromHand { filter } => {
            if filter != Filter::Any {
                let changed = ChoiceEffect::MayRevealAnyNumberFromHand {
                    filter: Filter::Any,
                };
                add(
                    Kind::SearchFilter,
                    "any card".to_owned(),
                    Effect::Choice(changed),
                );
            }
        }
        ChoiceEffect::RevealHandAndTopChooseBottom { player } => {
            if player != Players::EachOpponent {
                let changed = ChoiceEffect::RevealHandAndTopChooseBottom {
                    player: Players::EachOpponent,
                };
                add(
                    Kind::EffectPlayers,
                    "each opponent".to_owned(),
                    Effect::Choice(changed),
                );
            }
        }
        ChoiceEffect::EachTakesFromRight { filter } => {
            let build = |filter| Effect::Choice(ChoiceEffect::EachTakesFromRight { filter });
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(filter, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::ChooseCardInEachGraveyard {
            players,
            among,
            prompt,
        } => in_each_graveyard(players, among, prompt, add),
        ChoiceEffect::ChooseOwnedFrom {
            from,
            owners,
            filter,
        } => {
            let build = |from, owners, filter| {
                Effect::Choice(ChoiceEffect::ChooseOwnedFrom {
                    from,
                    owners,
                    filter,
                })
            };
            let (name, others) = if owners == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            let changed = build(from, others, filter);
            if accepted(changed) {
                add(Kind::EffectPlayers, name.to_owned(), changed);
            }
            for (name, from) in objects(from) {
                let changed = build(from, owners, filter);
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
            let valid = |filter: Filter| accepted(build(from, owners, filter));
            for (name, changed) in filters_matching(filter, Scope::Card, &valid) {
                add(Kind::SearchFilter, name, build(from, owners, changed));
            }
        }
        ChoiceEffect::ReturnOneOf { player, among } => {
            let other = if player == Players::You {
                Players::EachOpponent
            } else {
                Players::You
            };
            let changed = Effect::Choice(ChoiceEffect::ReturnOneOf {
                player: other,
                among,
            });
            add(Kind::EffectPlayers, format!("{other:?}"), changed);
        }
        // A sticker of any kind for one of one kind, and an art sticker for one of any.
        ChoiceEffect::PlaceSticker {
            player,
            on,
            spec,
            then,
        } => {
            const ART: vellum_card::StickerSpec =
                vellum_card::StickerSpec::of(vellum_card::StickerKind::Art);
            let (said, other) = if spec.kind.is_some() {
                ("any kind of sticker", &vellum_card::StickerSpec::ANY)
            } else {
                ("an art sticker", &ART)
            };
            let changed = Effect::Choice(ChoiceEffect::PlaceSticker {
                player,
                on,
                spec: other,
                then,
            });
            add(Kind::EffectObjects, said.to_owned(), changed);
        }
        // A copy of each of them, with no choice.
        ChoiceEffect::CreateCopyOfOne { among } => {
            let each = vellum_card::effect::build::create_copy(Players::You, among);
            add(Kind::EffectObjects, "each of them".to_owned(), each);
        }
        ChoiceEffect::ExilePiles { down, up, then } => {
            if down > 0 {
                let fewer = Effect::Choice(ChoiceEffect::ExilePiles {
                    down: down - 1,
                    up,
                    then,
                });
                add(Kind::Amount, format!("top {} face down", down - 1), fewer);
            }
            if up > 0 {
                let fewer = Effect::Choice(ChoiceEffect::ExilePiles {
                    down,
                    up: up - 1,
                    then,
                });
                add(Kind::Amount, format!("top {} face up", up - 1), fewer);
            }
        }
        ChoiceEffect::MayCopyCardThatLeft {
            objects,
            matching,
            duration,
        } => {
            let other = if duration == vellum_card::Duration::EndOfTurn {
                vellum_card::Duration::Indefinite
            } else {
                vellum_card::Duration::EndOfTurn
            };
            add(
                Kind::ModifyDuration,
                format!("{other:?}"),
                Effect::Choice(ChoiceEffect::MayCopyCardThatLeft {
                    objects,
                    matching,
                    duration: other,
                }),
            );
        }
        ChoiceEffect::ExileThroughValue { players, threshold } => {
            if threshold > 0 {
                let lower = Effect::Choice(ChoiceEffect::ExileThroughValue {
                    players,
                    threshold: threshold - 1,
                });
                add(Kind::Amount, format!("threshold {}", threshold - 1), lower);
            }
        }
        ChoiceEffect::CastWithinOrHand { card, ceiling } => {
            let _ = ceiling;
            let to_hand = Effect::ReturnToHand(card);
            add(
                Kind::EffectObjects,
                "always put into hand".to_owned(),
                to_hand,
            );
        }
        // Each way up without the choice, and the choice for other cards.
        ChoiceEffect::ReturnEitherFace(cards) => {
            let down = Effect::Keyword(leak(KeywordEffect::FaceDown(
                FaceDownEffect::ReturnFaceDown(cards),
            )));
            let halves = [
                ("face up only", Effect::ReturnToBattlefield(cards)),
                ("face down only", down),
            ];
            for (name, half) in halves {
                add(Kind::SearchFilter, name.to_owned(), half);
            }
            let either = |cards| Effect::Choice(ChoiceEffect::ReturnEitherFace(cards));
            for (name, cards) in objects_in(cards, &either) {
                add(Kind::EffectObjects, name, either(cards));
            }
        }
        _ => {}
    }
}
