// Generated from the card store by `just card header`: notes go below the end marker.
//! Imotekh the Stormlord {2}{B}{B}
//! Legendary Artifact Creature — Necron, 3/3
//!
//! Phaeron — Whenever one or more artifact cards leave your graveyard, create two 2/2 black Necron
//! Warrior artifact creature tokens.
//! Grand Strategist — At the beginning of combat on your turn, another target artifact creature you
//! control gets +2/+2 and gains menace until end of turn.
// End of the generated card header.
// Provisional (unread 8916dbfe9ac1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Imotekh the Stormlord
static NECRON_WARRIOR: CardDef = Token::NecronWarriorToken.card();

pub static CARD: CardDef =
    Printed::ImotekhTheStormlord
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::ARTIFACT))
                        .batched()
                },
            )
            .effect(&create_tokens(you(), &NECRON_WARRIOR, 2)),
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                .target(
                    &TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    )
                    .other(),
                )
                .effect(&modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::MENACE),
                    ],
                    Duration::EndOfTurn,
                )),
        ])
        .flavor_words(&[
            FlavorWord::new(0, "Phaeron"),
            FlavorWord::new(1, "Grand Strategist"),
        ])
        .card()
        .creating(&[&NECRON_WARRIOR]);
