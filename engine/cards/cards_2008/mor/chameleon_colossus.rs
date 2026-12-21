// Generated from the card store by `just card header`: notes go below the end marker.
//! Chameleon Colossus {2}{G}{G}
//! Creature — Shapeshifter, 4/4
//!
//! Changeling (This card is every creature type.)
//! Protection from black
//! {2}{G}{G}: This creature gets +X/+X until end of turn, where X is its power.
// End of the generated card header.

use crate::prelude::*;

const POWER: Amount = Amount::Power(Objects::This);

pub static CARD: CardDef = Printed::ChameleonColossus
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{2}{G}{G}"))).effect(&modify(
            this(),
            &[Modification::plus_pt_by(&POWER, &POWER)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COLOSSUS: &str = Card::ChameleonColossus;
    const TENDRILS: &str = Card::ConstrictingTendrils;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chameleon Colossus leaves the other green creature vulnerable to Deathmark")
            .interaction(&[Card::Deathmark])
            .battlefield(P0, &[Card::Swamp])
            .battlefield(P1, &[COLOSSUS, Prop::GreenCreature])
            .hand(P0, &[Card::Deathmark])
            .actions(&[
                ME.casts(Card::Deathmark),
                Resolve,
                THEM.controls(COLOSSUS, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        Scenario::new("Chameleon Colossus with negative power gets no bonus")
            .interaction(&[TENDRILS])
            .battlefield(P0, &[COLOSSUS, Card::Island, Card::Island])
            .permanents(P0, &[Permanent::new(Card::Forest); 4])
            .hand(P0, &[TENDRILS, TENDRILS])
            .actions(&[
                ME.casts(TENDRILS),
                Resolve,
                ME.casts(TENDRILS),
                Resolve,
                ME.pt(COLOSSUS, -2, 4),
                ME.activates(COLOSSUS, 1),
                Resolve,
                ME.pt(COLOSSUS, -2, 4),
            ]),
    ];
}
