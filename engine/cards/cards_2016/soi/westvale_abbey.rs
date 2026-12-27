// Generated from the card store by `just card header`: notes go below the end marker.
//! Westvale Abbey
//! Land
//!
//! {T}: Add {C}.
//! {5}, {T}, Pay 1 life: Create a 1/1 white and black Human Cleric creature token.
//! {5}, {T}, Sacrifice five creatures: Transform this land, then untap it.
//!
//! Ormendahl, Profane Prince
//! Legendary Creature — Demon, 9/7
//!
//! Flying, lifelink, indestructible, haste
// End of the generated card header.
// Provisional (unread 9cc9e4726b65, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Westvale Abbey // Ormendahl, Profane Prince
static HUMAN_CLERIC: CardDef = Token::HumanClericToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::WestvaleAbbey,
    PrintedShape::WestvaleAbbey,
    &[
        Printed::WestvaleAbbey
            .abilities(&[
                Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
                Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::Life(1)]))
                    .effect(&create_tokens(you(), &HUMAN_CLERIC, 1)),
                Ability::activated(Cost::of(
                    mana("{5}"),
                    &[
                        CostPart::TAP,
                        CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 5),
                    ],
                ))
                .effect(&sequence(&[transform(this()), Effect::Untap(this())])),
            ])
            .wordings(&[Wording::of(2)
                .joined(&[Join::Then])
                .refers(&[(1, Reference::It)])]),
        Printed::OrmendahlProfanePrince.keywords(
            Keywords::FLYING
                .union(Keywords::HASTE)
                .union(Keywords::INDESTRUCTIBLE)
                .union(Keywords::LIFELINK),
        ),
    ],
)
.creating(&[&HUMAN_CLERIC]);
