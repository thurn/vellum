// Generated from the card store by `just card header`: notes go below the end marker.
//! Covetous Castaway {1}{U}
//! Creature — Human, 1/3
//!
//! When this creature dies, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! Disturb {3}{U}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Ghostly Castigator
//! Creature — Spirit, 3/4
//!
//! Flying
//! When this creature enters, you may shuffle up to three target cards from your graveyard into
//! your library.
//! If Ghostly Castigator would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CovetousCastaway,
    PrintedShape::CovetousCastaway,
    &[
        Printed::CovetousCastaway
            .abilities(&[Ability::triggered(&Trigger::DIES).effect(&mill(you(), 3))])
            .casting(&[CastingOption::Disturb(mana("{3}{U}{U}"))]),
        Printed::GhostlyCastigator
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::up_to(
                        3,
                        TargetKind::GraveyardCard,
                        Filter::Owned(&Players::You),
                    ))
                    .effect(&may(you(), &shuffle_into(you(), target()))),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Ghostly Castigator"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{U}{U}"))])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])]),
    ],
);
