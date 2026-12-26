// Generated from the card store by `just card header`: notes go below the end marker.
//! Infestation Expert {4}{G}
//! Creature — Human Werewolf, 3/4
//!
//! Whenever this creature enters or attacks, create a 1/1 green Insect creature token.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Infested Werewolf
//! Creature — Werewolf, 4/5
//!
//! Whenever this creature enters or attacks, create two 1/1 green Insect creature tokens.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Saber Ants
static INSECT: CardDef = Token::InsectToken.card();

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = card_with_shape(
    Card::InfestationExpert,
    PrintedShape::InfestationExpert,
    &[
        Printed::InfestationExpert.abilities(&[
            Ability::triggered(&ENTERS_OR_ATTACKS).effect(&create_tokens(you(), &INSECT, 1)),
            Ability::daybound(),
        ]),
        Printed::InfestedWerewolf.abilities(&[
            Ability::triggered(&ENTERS_OR_ATTACKS).effect(&create_tokens(you(), &INSECT, 2)),
            Ability::nightbound(),
        ]),
    ],
)
.creating(&[&INSECT]);
