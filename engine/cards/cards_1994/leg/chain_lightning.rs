// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain Lightning {R}
//! Sorcery
//!
//! Chain Lightning deals 3 damage to any target. Then that player or that permanent's controller
//! may pay {R}{R}. If the player does, they may copy this spell and may choose a new target for
//! that copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const THEY: Players = Players::TargetOrController(SpecIx::new(0));

pub static CARD: CardDef = Printed::ChainLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            may_pay(THEY, mana("{R}{R}")),
            if_then(
                if_you_do(),
                &may(THEY, &copy_spell_for(THEY, Objects::This)),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The creature's controller can pay to send Chain Lightning back")
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[Card::ChainLightning])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Prop::Vanilla])
            .actions(&[
                ME.casts(Card::ChainLightning),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.yes(),
                THEM.yes(),
                THEM.targets_player(ME),
                stack(1),
                Resolve,
                ME.life(17),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        Scenario::new("Bouncing the only target leaves no option to copy Chain Lightning")
            .interaction(&[Card::Unsummon])
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[Card::ChainLightning])
            .battlefield(
                P1,
                &[Card::Mountain, Card::Mountain, Card::Island, Prop::Vanilla],
            )
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                ME.casts(Card::ChainLightning),
                ME.targets(Prop::Vanilla),
                THEM.casts(Card::Unsummon),
                Resolve,
                stack(0),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::ChainLightning, 1),
            ]),
        Scenario::new("Making the copy does not trigger Guttersnipe")
            .interaction(&[Card::Guttersnipe])
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[Card::ChainLightning])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Guttersnipe])
            .actions(&[
                ME.casts(Card::ChainLightning),
                ME.targets_player(THEM),
                Resolve,
                THEM.yes(),
                THEM.yes(),
                THEM.targets_player(ME),
                stack(1),
                Resolve,
                ME.life(17),
                THEM.life(17),
            ]),
    ];
}
