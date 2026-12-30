// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Scroll {1}
//! Artifact
//!
//! {3}, {T}: Choose a card name, then reveal a card at random from your hand. If that card has the
//! chosen name, this artifact deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedScroll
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

    const SCROLL: &str = Card::CursedScroll;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Cursed Scroll naming the only card in hand deals 2 damage")
                .battlefield(
                    P0,
                    &[SCROLL, Card::Mountain, Card::Mountain, Card::Mountain],
                )
                .hand(P0, &[Prop::Instant])
                .actions(&[
                    ME.activates(SCROLL, 0),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.names(Prop::Instant),
                    THEM.life(18),
                    ME.has(Zone::Hand, Prop::Instant, 1),
                ]),
        ];
}
