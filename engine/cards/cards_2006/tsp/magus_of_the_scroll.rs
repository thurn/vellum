// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Scroll {R}
//! Creature — Human Wizard, 1/1
//!
//! {3}, {T}: Choose a card name, then reveal a card at random from your hand. If that card has the
//! chosen name, this creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheScroll
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::CardName),
                Effect::ChooseAtRandom(hand_of(&you())),
                Effect::Reveal(those()),
                if_then(
                    exists(&Objects::RevealedAsNamed),
                    &deal_damage_to_any_target(2),
                ),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGUS: &str = Card::MagusOfTheScroll;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Magus of the Scroll naming the only card in hand deals 2 damage")
                .interaction(&[BOLT])
                .battlefield(P0, &[MAGUS, Card::Mountain, Card::Mountain, Card::Mountain])
                .hand(P0, &[BOLT])
                .actions(&[
                    ME.activates(MAGUS, 0),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.names(BOLT),
                    THEM.life(18),
                    ME.has(Zone::Hand, BOLT, 1),
                ]),
        ];
}
