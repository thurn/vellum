// Generated from the card store by `just card header`: notes go below the end marker.
//! Murderous Betrayal {B}{B}{B}
//! Enchantment
//!
//! {B}{B}, Pay half your life, rounded up: Destroy target nonblack creature. It can't be
//! regenerated.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurderousBetrayal
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}{B}"),
        &[CostPart::LifeFor(&Amount::Half {
            of: &Amount::Life(Players::You),
            round_up: true,
        })],
    ))
    .target(&TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Colors(Colors::BLACK)),
    ])))
    .effect(&destroy_without_regeneration(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BETRAYAL: &str = Card::MurderousBetrayal;
    const ELK: &str = Prop::Vanilla;
    const SWAMPS: &[&str] = &[BETRAYAL, Card::Swamp, Card::Swamp];

    pub const SCENARIOS: &[Scenario] = &[
        // Half of 7 is rounded up to 4. The life is paid as the ability is activated.
        Scenario::new("Murderous Betrayal takes 4 of 7 life")
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[ELK, Prop::FlashCreature])
            .life(P0, 7)
            .actions(&[
                ME.activates(BETRAYAL, 0),
                ME.life(3),
                ME.tapped(Card::Swamp, 2),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
                THEM.controls(Prop::FlashCreature, 1),
                ME.life(3),
            ]),
        // Each activation takes half of what is left: 20, 10, 5.
        Scenario::new("Murderous Betrayal halves the life that its last activation left")
            .battlefield(
                P0,
                &[BETRAYAL, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .battlefield(P1, &[ELK, Prop::Flier])
            .actions(&[
                ME.activates(BETRAYAL, 0),
                ME.targets(ELK),
                ME.life(10),
                ME.activates(BETRAYAL, 0),
                ME.targets(Prop::Flier),
                ME.life(5),
                Resolve,
                Resolve,
                THEM.has_cards(Zone::Graveyard, 2),
            ]),
        // Half of 1 is rounded up to 1, which a player with 1 life can pay.
        Scenario::new("Murderous Betrayal takes a player's last life")
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[ELK])
            .life(P0, 1)
            .actions(&[
                ME.can_activate(BETRAYAL, true),
                ME.activates(BETRAYAL, 0),
                wins(THEM),
            ]),
        Scenario::new("Murderous Betrayal needs {B}{B} beside the life")
            .battlefield(P0, &[BETRAYAL, Card::Swamp])
            .hand(P0, &[Card::Swamp])
            .battlefield(P1, &[ELK])
            .actions(&[ME.can_activate(BETRAYAL, false)]),
    ];
}
