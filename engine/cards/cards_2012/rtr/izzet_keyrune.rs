// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Keyrune {3}
//! Artifact
//!
//! {T}: Add {U} or {R}.
//! {U}{R}: Until end of turn, this artifact becomes a 2/1 blue and red Elemental artifact creature.
//! Whenever this artifact deals combat damage to a player, you may draw a card. If you do, discard
//! a card.
// End of the generated card header.
// Provisional (unread fe6ea74073fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{U}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(1)),
                Modification::SetColors(Colors::BLUE.union(Colors::RED)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Elemental),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .card();
