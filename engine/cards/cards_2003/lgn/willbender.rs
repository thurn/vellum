// Generated from the card store by `just card header`: notes go below the end marker.
//! Willbender {1}{U}
//! Creature — Human Wizard, 1/2
//!
//! Morph {1}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, change the target of target spell or ability with a single
//! target.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Willbender
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::spell_or_ability().with_a_single_target())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeTheTarget,
        }))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILLBENDER: &str = Card::Willbender;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Turning face up moves a burn spell to another creature")
                .interaction(&[Card::LightningBolt])
                .hand(P0, &[WILLBENDER])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Prop::GreenCreature,
                    ],
                )
                .hand(P1, &[Card::LightningBolt])
                .battlefield(P1, &[Card::Mountain, Prop::Vanilla])
                .actions(&[
                    ME.casts_face(WILLBENDER, FaceIx::DOWN),
                    Resolve,
                    ME.passes(),
                    THEM.casts(Card::LightningBolt),
                    THEM.targets(Prop::GreenCreature),
                    Action::TurnFaceUp {
                        player: P0,
                        card: WILLBENDER,
                    },
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.has(Zone::Battlefield, Prop::GreenCreature, 1),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ]),
        ];
}
