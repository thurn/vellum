// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of the Wretched {2}{B}
//! Artifact
//!
//! When this artifact enters, you may sacrifice a nontoken creature. If you do, draw X cards, then
//! mill X cards, where X is that creature's power.
//! Craft with one or more creatures {2}{B}{B}
//! {2}{B}: Return this card from your graveyard to your hand.
//!
//! Wretched Bonemass
//! Creature — Skeleton Horror, */*
//!
//! Wretched Bonemass's power and toughness are each equal to the total power of the exiled cards
//! used to craft it.
//! This creature has flying as long as an exiled card used to craft it has flying. The same is true
//! for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace,
//! protection, reach, trample, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICED_POWER: Amount = Amount::Power(Objects::Sacrificed);
const MATERIALS_POWER: Amount = Amount::Power(Objects::ExiledWithThis);
const MATERIALS: LentFrom = LentFrom::ExiledWithThis(Filter::Any);

/// The keywords it names besides protection. One of them, hexproof, takes each "hexproof from
/// [quality]" of a card as that same ability.
const BORROWED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF_FAMILY)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::MENACE)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = card_with_shape(
    Card::AltarOfTheWretched,
    PrintedShape::AltarOfTheWretched,
    &[
        Printed::AltarOfTheWretched.abilities(&[
            when_enters(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::All(&[nontoken(), creature()]), 1),
                ),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        Effect::Draw {
                            player: you(),
                            count: SACRIFICED_POWER,
                        },
                        Effect::Mill {
                            player: you(),
                            count: SACRIFICED_POWER,
                        },
                    ]),
                ),
            ]))
            .where_x(),
            Ability::craft(Cost::of(
                mana("{2}{B}{B}"),
                &CostPart::craft(Chosen::materials(creature(), Measure::AtLeast(1))),
            )),
            Ability::activated(Cost::mana(mana("{2}{B}")))
                .in_graveyard()
                .effect(&return_to_hand(this())),
        ]),
        Printed::WretchedBonemass.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: this(),
                condition: None,
                modifications: &[pt_are(&MATERIALS_POWER, &MATERIALS_POWER)],
            }),
            Ability::static_ability(&LayerSpec {
                affected: this(),
                condition: None,
                modifications: &[
                    Modification::BorrowKeywords {
                        keywords: BORROWED,
                        from: &MATERIALS,
                    },
                    Modification::BorrowProtection(&MATERIALS),
                ],
            }),
        ]),
    ],
);
