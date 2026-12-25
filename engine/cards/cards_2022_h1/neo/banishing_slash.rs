// Generated from the card store by `just card header`: notes go below the end marker.
//! Banishing Slash {W}{W}
//! Sorcery
//!
//! Destroy up to one target artifact, enchantment, or tapped creature. Then if you control an
//! artifact and an enchantment, create a 2/2 white Samurai creature token with vigilance.
// End of the generated card header.
// Provisional (unread f480cc9315be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Banishing Slash
static SAMURAI: CardDef = Token::SamuraiToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::BanishingSlash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::All(&[
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ENCHANTMENT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                ]),
                &create_tokens(you(), &SAMURAI, 1),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&SAMURAI]);
