// Generated from the card store by `just card header`: notes go below the end marker.
//! Alandra, Sky Dreamer {2}{U}{U}
//! Legendary Creature — Merfolk Wizard, 2/4
//!
//! Whenever you draw your second card each turn, create a 2/2 blue Drake creature token with
//! flying.
//! Whenever you draw your fifth card each turn, Alandra and Drakes you control each get +X/+X until
//! end of turn, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Alandra, Sky Dreamer
static DRAKE: CardDef = Token::DrakeToken.keywords(Keywords::FLYING).card();

/// "Alandra and Drakes you control".
static ALANDRA_AND_DRAKES: Objects = Objects::And(
    &Objects::This,
    &Objects::Other(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Drake),
        Filter::Whose(&Players::You),
    ]))),
);

/// "The number of cards in your hand".
const HAND: Amount = Amount::Count(&hand_of(&Players::You));

pub static CARD: CardDef =
    Printed::AlandraSkyDreamer
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &DRAKE, 1)),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 5) })
                .effect(&modify(
                    ALANDRA_AND_DRAKES,
                    &[Modification::plus_pt_by(&HAND, &HAND)],
                    Duration::EndOfTurn,
                ))
                .where_x(),
        ])
        .card()
        .creating(&[&DRAKE]);
