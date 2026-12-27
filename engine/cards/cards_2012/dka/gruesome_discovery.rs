// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Discovery {2}{B}{B}
//! Sorcery
//!
//! Target player discards two cards.
//! Morbid — If a creature died this turn, instead that player reveals their hand, you choose two
//! cards from it, then that player discards those cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruesomeDiscovery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sequence(&[
                reveal(hand_of(&target_player())),
                choose_cards_among(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    2,
                ),
                discard_cards(those()),
            ]),
            &Effect::Discard {
                player: target_player(),
                count: Amount::Fixed(2),
            },
        ))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Then]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .flavor_words(&[FlavorWord::instead_if(0, "Morbid")])
    .card();
