// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldspine Wurm {8}{G}{G}{G}
//! Creature — Wurm, 15/15
//!
//! Trample
//! When this creature dies, create three 5/5 green Wurm creature tokens with trample.
//! When Worldspine Wurm is put into a graveyard from anywhere, shuffle it into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Worldspine Wurm
static WURM: CardDef = Token::WurmToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::WorldspineWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &WURM, 3)),
        Ability::triggered(&const { Trigger::put_into_graveyard(Players::EachPlayer, None) })
            .in_graveyard()
            .effect(&shuffle_into(owner_of(this()), this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&WURM]);
