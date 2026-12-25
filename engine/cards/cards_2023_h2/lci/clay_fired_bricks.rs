// Generated from the card store by `just card header`: notes go below the end marker.
//! Clay-Fired Bricks {1}{W}
//! Artifact
//!
//! When this artifact enters, search your library for a basic Plains card, reveal it, put it into
//! your hand, then shuffle. You gain 2 life.
//! Craft with artifact {5}{W}{W} ({5}{W}{W}, Exile this artifact, Exile another artifact you
//! control or an artifact card from your graveyard: Return this card transformed under its owner's
//! control. Craft only as a sorcery.)
//!
//! Cosmium Kiln
//! Artifact
//!
//! When this artifact enters, create two 1/1 colorless Gnome artifact creature tokens.
//! Creatures you control get +1/+1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GNOME: CardDef = Token::GnomeToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::ClayFiredBricks,
    PrintedShape::ClayFiredBricks,
    &[
        Printed::ClayFiredBricks.abilities(&[
            when_enters(&sequence(&[
                search(
                    you(),
                    Filter::All(&[
                        Filter::Supertypes(Supertypes::BASIC),
                        Filter::Subtype(Subtype::Plains),
                    ]),
                    Found::RevealToHand,
                ),
                gain_life(you(), 2),
            ])),
            Ability::craft(Cost::of(
                mana("{5}{W}{W}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Types(Types::ARTIFACT),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::CosmiumKiln.abilities(&[
            when_enters(&create_tokens(you(), &GNOME, 2)),
            Ability::static_ability(&LayerSpec {
                affected: permanents(creature_you_control()),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
        ]),
    ],
)
.creating(&[&GNOME]);
