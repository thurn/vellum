// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightcap Badger {3}{G}
//! Creature — Badger Druid, 3/4
//!
//! Each Fungus and Saproling you control has "{T}: Add {G}."
//! At the beginning of your end step, create a 1/1 green Saproling creature token.
//!
//! Fungus Frolic {2}{G}
//! Instant — Adventure
//!
//! Create two 1/1 green Saproling creature tokens. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Provisional (unread 4ea7955ff077, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Brightcap Badger // Fungus Frolic
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::BrightcapBadger,
    PrintedShape::BrightcapBadger,
    &[
        Printed::BrightcapBadger
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Fungus),
                            Filter::Subtype(Subtype::Saproling),
                        ]),
                        Filter::Whose(&Players::You),
                    ])),
                    condition: None,
                    modifications: &[Modification::grant(0)],
                }),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .effect(&create_tokens(you(), &SAPROLING, 1)),
            ])
            .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))]),
        Printed::FungusFrolic.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &SAPROLING,
            2,
        ))]),
    ],
)
.creating(&[&SAPROLING]);
