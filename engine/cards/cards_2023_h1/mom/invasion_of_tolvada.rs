// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Tolvada {3}{W}{B}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, return target nonbattle permanent card from your graveyard to the
//! battlefield.
//!
//! The Broken Sky
//! Enchantment
//!
//! Creature tokens you control get +1/+0 and have lifelink.
//! At the beginning of your end step, create a 1/1 white and black Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Invasion of Tolvada // The Broken Sky
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    card_with_shape(
        Card::InvasionOfTolvada,
        PrintedShape::InvasionOfTolvada,
        &[
            Printed::InvasionOfTolvada.abilities(&[
                Ability::siege(),
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::Not(&Filter::Types(Types::BATTLE)),
                            Filter::Whose(&Players::You),
                        ]),
                    ))
                    .effect(&return_to_battlefield(target())),
            ]),
            Printed::TheBrokenSky.abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[creature_you_control(), Filter::Token])),
                    condition: None,
                    modifications: &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::LIFELINK),
                    ],
                }),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .effect(&create_tokens(you(), &SPIRIT, 1)),
            ]),
        ],
    )
    .creating(&[&SPIRIT]);
