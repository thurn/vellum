// Generated from the card store by `just card header`: notes go below the end marker.
//! Banish into Fable {4}{W}{U}
//! Instant
//!
//! When you cast this spell from your hand, copy it if you control an artifact, then copy it if you
//! control an enchantment. You may choose new targets for the copies.
//! Return target nonland permanent to its owner's hand. You create a 2/2 white Knight creature
//! token with vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

static ARTIFACT_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
]));
static ENCHANTMENT_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::BanishIntoFable
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::CastsFrom(Zone::Hand),
                vellum_card::Subject::This,
            )
            .whose(Players::You),
        )
        .on_the_stack()
        .effect(&sequence(&[
            if_then(
                exists(&ARTIFACT_YOU_CONTROL),
                &copy_spell(Objects::TriggeredOn),
            ),
            if_then(
                exists(&ENCHANTMENT_YOU_CONTROL),
                &copy_spell(Objects::TriggeredOn),
            ),
        ])),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[
                return_to_hand(target()),
                create_tokens(you(), &KNIGHT, 1),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .says_you_at(&[1])
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
