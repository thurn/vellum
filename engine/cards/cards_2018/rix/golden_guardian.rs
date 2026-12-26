// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Guardian {4}
//! Artifact Creature — Golem, 4/4
//!
//! Defender
//! {2}: This creature fights another target creature you control. When this creature dies this
//! turn, return it to the battlefield transformed under your control.
//!
//! Gold-Forge Garrison
//! Land
//!
//! (Transforms from Golden Guardian.)
//! {T}: Add two mana of any one color.
//! {4}, {T}: Create a 4/4 colorless Golem artifact creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOLEM: CardDef = Token::GolemToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::GoldenGuardian,
    PrintedShape::GoldenGuardian,
    &[
        Printed::GoldenGuardian
            .keywords(Keywords::DEFENDER)
            .abilities(&[
                Ability::activated(Cost::mana(mana("{2}")))
                    .target(&TargetSpec::permanent(creature_you_control()).other())
                    .effect(&sequence(&[fight(this(), target()), delay_with(1, this())])),
                Ability::triggered(
                    &Trigger::of(
                        TriggerEvent::Dies,
                        vellum_card::Subject::Carried(creature()),
                    )
                    .until(Duration::EndOfTurn),
                )
                .effect(&return_transformed_under(
                    Objects::TriggeredOnIn(Zone::Graveyard),
                    you(),
                )),
            ])
            .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])]),
        Printed::GoldForgeGarrison.abilities(&[
            Ability::mana(Cost::TAP, ManaSet::any_color(2)),
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&create_tokens(
                you(),
                &GOLEM,
                1,
            )),
        ]),
    ],
)
.creating(&[&GOLEM]);
