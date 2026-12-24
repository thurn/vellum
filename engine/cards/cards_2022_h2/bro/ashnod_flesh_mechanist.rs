// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashnod, Flesh Mechanist {B}
//! Legendary Creature — Human Artificer, 1/1
//!
//! Deathtouch
//! Whenever Ashnod attacks, you may sacrifice another creature. If you do, create a tapped
//! Powerstone token.
//! {5}, Exile a creature card from your graveyard: Create a tapped 3/3 colorless Zombie artifact
//! creature token.
// End of the generated card header.
// Provisional (unread 34ca996e2f7e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ashnod, Flesh Mechanist
use crate::tokens::POWERSTONE;
static ZOMBIE: CardDef = Token::ZombieTokenC.card();

pub static CARD: CardDef = Printed::AshnodFleshMechanist
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            if_then(Condition::Did, &create_tapped_tokens(you(), &POWERSTONE, 1)),
        ])),
        Ability::activated(Cost::of(
            mana("{5}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&create_tapped_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE, &POWERSTONE]);
