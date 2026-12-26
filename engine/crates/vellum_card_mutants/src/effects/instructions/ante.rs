//! Neighbours of the instructions of a game played for ante ([`AnteEffect`]).

use vellum_card::{AnteEffect, Effect, KeywordEffect, LibraryPosition, Zone};

use super::super::super::operands::{chooser, objects_in};
use super::super::super::{Kind, leak};

/// For "ante [objects]", other objects, the graveyard in place of the ante zone and nothing at
/// all. For the return of the others from the ante zone, nothing at all. For a new owner, other
/// players, other cards and the old owner. For the exchange with a library's top card, other
/// objects, one half of the exchange and nothing at all. For the exchange of ownership, other
/// objects, the other zone, the move without the exchange and nothing at all.
pub(super) fn ante(effect: AnteEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        AnteEffect::Ante(objects) => {
            let anted = |o| Effect::Keyword(leak(KeywordEffect::Ante(leak(AnteEffect::Ante(o)))));
            for (name, objects) in objects_in(objects, &anted) {
                add(Kind::EffectObjects, name, anted(objects));
            }
            add(
                Kind::Destination,
                "into the graveyard".to_owned(),
                Effect::PutIntoGraveyard(objects),
            );
            add(Kind::Keyword, "no ante".to_owned(), Effect::NOTHING);
        }
        AnteEffect::ReturnFromAnte { .. } => {
            add(Kind::Keyword, "the ante stays".to_owned(), Effect::NOTHING);
        }
        AnteEffect::BecomeOwner { player, cards } => {
            let owns = |player, cards| {
                let owns = AnteEffect::BecomeOwner { player, cards };
                Effect::Keyword(leak(KeywordEffect::Ante(leak(owns))))
            };
            for (name, player) in chooser(player) {
                add(Kind::EffectPlayers, name, owns(player, cards));
            }
            for (name, cards) in objects_in(cards, &|cards| owns(player, cards)) {
                add(Kind::EffectObjects, name, owns(player, cards));
            }
            add(Kind::Keyword, "the owner stays".to_owned(), Effect::NOTHING);
        }
        AnteEffect::ExchangeWithLibraryTop(objects) => {
            let exchanged = |o| {
                let exchange = AnteEffect::ExchangeWithLibraryTop(o);
                Effect::Keyword(leak(KeywordEffect::Ante(leak(exchange))))
            };
            for (name, objects) in objects_in(objects, &exchanged) {
                add(Kind::EffectObjects, name, exchanged(objects));
            }
            // The card goes on top of the library and none comes back.
            add(
                Kind::Destination,
                "no card to the ante".to_owned(),
                Effect::PutIntoLibrary {
                    objects,
                    position: LibraryPosition::Top,
                },
            );
            add(Kind::Keyword, "no exchange".to_owned(), Effect::NOTHING);
        }
        AnteEffect::ExchangeOwnership { with, to } => {
            let exchanged = |with, to| {
                let exchange = AnteEffect::ExchangeOwnership { with, to };
                Effect::Keyword(leak(KeywordEffect::Ante(leak(exchange))))
            };
            for (name, with) in objects_in(with, &|with| exchanged(with, to)) {
                add(Kind::EffectObjects, name, exchanged(with, to));
            }
            let (name, other) = if to == Zone::Hand {
                ("into the graveyard", Zone::Graveyard)
            } else {
                ("into the hand", Zone::Hand)
            };
            add(Kind::Destination, name.to_owned(), exchanged(with, other));
            // The card changes zones and keeps its owner.
            add(
                Kind::Destination,
                "the owners stay".to_owned(),
                Effect::PutIntoGraveyard(with),
            );
            add(Kind::Keyword, "no exchange".to_owned(), Effect::NOTHING);
        }
    }
}
