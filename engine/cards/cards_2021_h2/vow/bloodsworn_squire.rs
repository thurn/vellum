// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodsworn Squire {3}{B}
//! Creature — Vampire Soldier, 3/3
//!
//! {1}{B}, Discard a card: This creature gains indestructible until end of turn. Tap it. Then if
//! there are four or more creature cards in your graveyard, transform this creature. (Damage and
//! effects that say "destroy" don't destroy it.)
//!
//! Bloodsworn Knight
//! Creature — Vampire Knight, */*
//!
//! Bloodsworn Knight's power and toughness are each equal to the number of creature cards in your
//! graveyard.
//! {1}{B}, Discard a card: This creature gains indestructible until end of turn. Tap it. (Damage
//! and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread e33c553c3216, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BloodswornSquire,
    PrintedShape::BloodswornSquire,
    &[
        Printed::BloodswornSquire
            .abilities(&[Ability::activated(Cost::of(
                mana("{1}{B}"),
                &[CostPart::discard(Filter::Any)],
            ))
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                Effect::Tap(this()),
                if_then(
                    Condition::Compare(
                        Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Types(Types::CREATURE),
                        )),
                        Comparison::AtLeast,
                        Amount::Fixed(4),
                    ),
                    &transform(this()),
                ),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::StopThen])]),
        Printed::BloodswornKnight.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[pt_are(
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::CREATURE),
                    )),
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::CREATURE),
                    )),
                )],
            }),
            Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::discard(Filter::Any)])).effect(
                &sequence(&[
                    modify(
                        this(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                    Effect::Tap(this()),
                ]),
            ),
        ]),
    ],
);
