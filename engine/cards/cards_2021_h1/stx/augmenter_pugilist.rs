// Generated from the card store by `just card header`: notes go below the end marker.
//! Augmenter Pugilist {1}{G}{G}
//! Creature — Troll Druid, 3/3
//!
//! Trample
//! As long as you control eight or more lands, this creature gets +5/+5.
//!
//! Echoing Equation {3}{U}{U}
//! Sorcery
//!
//! Choose target creature you control. Each other creature you control becomes a copy of it until
//! end of turn, except those creatures aren't legendary.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EIGHT_LANDS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

const CHOSEN: Objects = target();

pub static CARD: CardDef = card_with_shape(
    Card::AugmenterPugilist,
    PrintedShape::AugmenterPugilist,
    &[
        Printed::AugmenterPugilist
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(EIGHT_LANDS),
                modifications: &[Modification::ModifyPt(5, 5)],
            })]),
        Printed::EchoingEquation
            .abilities(&[Ability::spell()
                .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
                .effect(&Effect::BecomeCopy {
                    objects: permanents(Filter::All(&[
                        creature(),
                        yours(),
                        Filter::Not(&Filter::OneOf(&CHOSEN)),
                    ])),
                    of: target(),
                    except: Some(ExceptIx::new(0)),
                    duration: Duration::EndOfTurn,
                })])
            .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
                Supertypes::LEGENDARY,
            )])]),
    ],
);
