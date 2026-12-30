// Generated from the card store by `just card header`: notes go below the end marker.
//! Welcome to . . . {1}{G}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — For each opponent, up to one target noncreature artifact they control becomes a 0/4 Wall
//! artifact creature with defender for as long as you control this Saga.
//! II — Create a 3/3 green Dinosaur creature token with trample. It gains haste until end of turn.
//! III — Destroy all Walls. Exile this Saga, then return it to the battlefield transformed under
//! your control.
//!
//! Jurassic Park
//! Legendary Land
//!
//! (Transforms from Welcome to ....)
//! Each Dinosaur card in your graveyard has escape. The escape cost is equal to the card's mana
//! cost plus exile three other cards from your graveyard. (You may cast cards from your graveyard
//! for their escape cost.)
//! {T}: Add {G} for each Dinosaur you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DINOSAUR: CardDef = Token::DinosaurToken.keywords(Keywords::TRAMPLE).card();

/// "Noncreature artifact".
const NONCREATURE_ARTIFACT: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::CREATURE)),
    Filter::Types(Types::ARTIFACT),
]);

pub static CARD: CardDef = card_with_shape(
    Card::WelcomeTo,
    PrintedShape::WelcomeTo,
    &[
        Printed::WelcomeTo.abilities(&[
            Ability::chapter(1)
                .target(&TargetSpec::permanent(NONCREATURE_ARTIFACT).for_each_opponent())
                .effect(&modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(4)),
                        Modification::SetSubtype(Subtype::Wall),
                        Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                        Modification::AddKeywords(Keywords::DEFENDER),
                    ],
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                )),
            Ability::chapter(2).effect(&sequence(&[
                create_tokens(you(), &DINOSAUR, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
            Ability::chapter(3).effect(&sequence(&[
                destroy(permanents(Filter::Subtype(Subtype::Wall))),
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::JurassicPark.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Everywhere(Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    yours(),
                    Filter::InZone(Zone::Graveyard),
                ])),
                condition: None,
                modifications: &[Modification::GrantEscape],
            }),
            Ability::mana_of(
                Cost::TAP,
                &[Term::counted(
                    ManaColor::Green,
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Dinosaur),
                        yours(),
                    ]))),
                )],
            ),
        ]),
    ],
)
.creating(&[&DINOSAUR]);
