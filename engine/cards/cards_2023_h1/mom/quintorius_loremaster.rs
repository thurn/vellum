// Generated from the card store by `just card header`: notes go below the end marker.
//! Quintorius, Loremaster {3}{R}{W}
//! Legendary Creature — Elephant Cleric, 3/5
//!
//! Vigilance
//! At the beginning of your end step, exile target noncreature, nonland card from your graveyard.
//! Create a 3/2 red and white Spirit creature token.
//! {1}{R}{W}, {T}, Sacrifice a Spirit: Choose target card exiled with Quintorius. You may cast that
//! card this turn without paying its mana cost. If that spell would be put into a graveyard, put it
//! on the bottom of its owner's library instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Quintorius, Loremaster
static SPIRIT: CardDef = Token::SpiritTokenWr.card();

pub static CARD: CardDef = Printed::QuintoriusLoremaster
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                exile_linked(target()),
                create_tokens(you(), &SPIRIT, 1),
            ])),
        Ability::activated(Cost::of(
            mana("{1}{R}{W}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Spirit)),
            ],
        ))
        .target(&TargetSpec::exiled_with_this(Filter::Any))
        .effect(&permit_cast(
            you(),
            target(),
            Duration::EndOfTurn,
            CastTerms::FREE.bottomed_instead().worded_this_turn(),
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
