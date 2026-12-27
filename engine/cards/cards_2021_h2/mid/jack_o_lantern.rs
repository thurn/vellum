// Generated from the card store by `just card header`: notes go below the end marker.
//! Jack-o'-Lantern {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Exile up to one target card from a graveyard. Draw a card.
//! {1}, Exile this card from your graveyard: Add one mana of any color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JackOLantern
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&sequence(&[exile(target()), draw(you(), 1)])),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::This(CostAction::Exile)]),
            ManaSet::any_color(1),
        )
        .in_graveyard(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LANTERN: &str = Card::JackOLantern;
    const GREEN: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("in the graveyard it turns an Island's mana green to cast a creature")
            .battlefield(P0, &[Card::Island, Card::Island])
            .graveyard(P0, &[LANTERN])
            .hand(P0, &[GREEN])
            .actions(&[
                ME.casts(GREEN),
                ME.has(Zone::Exile, LANTERN, 1),
                ME.tapped(Card::Island, 2),
                Resolve,
                ME.controls(GREEN, 1),
            ]),
        Scenario::new("activated on its own it takes {1} and exiles itself for the chosen color")
            .battlefield(P0, &[Card::Island])
            .graveyard(P0, &[LANTERN])
            // Something else to do, so that P0 is asked at priority.
            .hand(P0, &[Card::Forest])
            .actions(&[
                ME.activates(LANTERN, 1),
                ME.chooses_color(Colors::GREEN),
                ME.mana(ManaColor::Green, 1),
                ME.has(Zone::Exile, LANTERN, 1),
                ME.tapped(Card::Island, 1),
            ]),
        // A payment that needs no other color leaves the card where it is.
        Scenario::new("it stays in the graveyard when the lands pay by themselves")
            .battlefield(P0, &[Card::Island, Card::Forest])
            .graveyard(P0, &[LANTERN])
            .hand(P0, &[GREEN])
            .actions(&[ME.casts(GREEN), ME.has(Zone::Graveyard, LANTERN, 1)]),
        // Nobody owns a card in the shared graveyard, so the player paying may exile it.
        Scenario::new("in the shared graveyard it pays for the creature of the player casting")
            .shared_library(&[Card::Island, Card::Island])
            .battlefield(P0, &[Card::Island, Card::Island])
            .shared_graveyard(&[LANTERN])
            .hand(P0, &[GREEN])
            .actions(&[
                ME.casts(GREEN),
                ME.has(Zone::Exile, LANTERN, 1),
                ME.tapped(Card::Island, 2),
                Resolve,
                ME.controls(GREEN, 1),
            ]),
    ];
}
