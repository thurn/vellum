// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Grace {3}{W}{W}
//! Creature — Angel, 5/4
//!
//! Flash
//! Flying
//! When this creature enters, until end of turn, damage that would reduce your life total to less
//! than 1 reduces it to 1 instead.
//! {4}{W}{W}, Exile this card from your graveyard: Your life total becomes 10.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfGrace
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&replace_until(
            &Replacement::damage_life_floor(1),
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{4}{W}{W}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&set_life(you(), Amount::Fixed(10))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANGEL: &str = Card::AngelOfGrace;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Angel of Grace keeps a Lightning Bolt from taking your life below 1")
                .interaction(&[BOLT])
                .life(P0, 2)
                .hand(P0, &[ANGEL])
                .battlefield(P0, &[Card::Plains; 5])
                .hand(P1, &[BOLT])
                .battlefield(P1, &[Card::Mountain])
                .actions(&[
                    ME.casts(ANGEL),
                    Resolve,
                    Resolve,
                    ME.passes(),
                    THEM.casts(BOLT),
                    THEM.targets_player(ME),
                    ME.life(1),
                ]),
        ];
}
