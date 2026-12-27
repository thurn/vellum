// Generated from the card store by `just card header`: notes go below the end marker.
//! Amulet of Vigor {1}
//! Artifact
//!
//! Whenever a permanent you control enters tapped, untap it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAPPED_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Tapped, yours()])),
);

pub static CARD: CardDef = Printed::AmuletOfVigor
    .abilities(&[Ability::triggered(&TAPPED_ENTERS).effect(&Effect::Untap(that_card()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AMULET: &str = Card::AmuletOfVigor;
    const TAR_PIT: &str = Card::CreepingTarPit;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a land tapped after it entered untapped stays tapped")
            .battlefield(P0, &[AMULET])
            .hand(P0, &[Card::Forest])
            .actions(&[
                ME.plays(Card::Forest),
                ME.activates(Card::Forest, 0),
                stack(0),
                ME.tapped(Card::Forest, 1),
            ]),
        Scenario::new("two Amulets each untap a land that entered tapped")
            .battlefield(P0, &[AMULET, AMULET])
            .interaction(&[TAR_PIT, Card::Unsummon])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[TAR_PIT, Card::Unsummon])
            .actions(&[
                ME.plays(TAR_PIT),
                stack(2),
                Resolve,
                ME.tapped(TAR_PIT, 0),
                ME.casts(Card::Unsummon),
                ME.tapped(TAR_PIT, 1),
                Resolve,
                Resolve,
                ME.tapped(TAR_PIT, 0),
            ]),
    ];
}
