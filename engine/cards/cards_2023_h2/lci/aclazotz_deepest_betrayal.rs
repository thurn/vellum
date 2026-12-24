// Generated from the card store by `just card header`: notes go below the end marker.
//! Aclazotz, Deepest Betrayal {3}{B}{B}
//! Legendary Creature — Bat God, 4/4
//!
//! Flying, lifelink
//! Whenever Aclazotz attacks, each opponent discards a card. For each opponent who can't, you draw
//! a card.
//! Whenever an opponent discards a land card, create a 1/1 black Bat creature token with flying.
//! When Aclazotz dies, return it to the battlefield tapped and transformed under its owner's
//! control.
//!
//! Temple of the Dead
//! Land
//!
//! (Transforms from Aclazotz, Deepest Betrayal.)
//! {T}: Add {B}.
//! {2}{B}, {T}: Transform this land. Activate only if a player has one or fewer cards in hand and
//! only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();

/// "A player has one or fewer cards in hand": whoever has the fewest.
const A_HAND_HAS_ONE_OR_FEWER: Condition = Condition::Compare(
    Amount::Fewest(Players::EachPlayer, &Amount::Count(&hand_of(&Players::You))),
    Comparison::AtMost,
    Amount::Fixed(1),
);

pub static CARD: CardDef = card_with_shape(
    Card::AclazotzDeepestBetrayal,
    PrintedShape::AclazotzDeepestBetrayal,
    &[
        Printed::AclazotzDeepestBetrayal
            .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
            .abilities(&[
                whenever_attacks(&sequence(&[
                    discard(each_opponent(), 1),
                    for_each_player(Players::Unable, &draw(you(), 1)),
                ])),
                Ability::triggered(
                    &Trigger::of(TriggerEvent::Discards, vellum_card::Subject::A(land()))
                        .whose(each_opponent()),
                )
                .effect(&create_tokens(you(), &BAT, 1)),
                Ability::triggered(&Trigger::DIES)
                    .effect(&return_transformed_tapped(this_card_in_graveyard())),
            ]),
        Printed::TempleOfTheDead.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
            Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
                .only_if(&A_HAND_HAS_ONE_OR_FEWER)
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
    ],
)
.creating(&[&BAT]);
