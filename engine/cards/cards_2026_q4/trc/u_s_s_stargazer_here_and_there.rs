// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Stargazer, Here and There {3}
//! Legendary Artifact — Spacecraft, 4/3
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
//! 6+ | Flying
//! Picard Maneuver — Whenever U.S.S. Stargazer attacks, create a tapped and attacking 4/3 colorless
//! Spacecraft Illusion artifact creature token with flying. Exile that token at end of combat.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: U.S.S. Stargazer, Here and There
static SPACECRAFT_ILLUSION: CardDef = Token::SpacecraftIllusionToken
    .keywords(Keywords::FLYING)
    .card();

pub static CARD: CardDef = Printed::USSStargazerHereAndThere
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<6>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .grants(&[whenever_attacks(&sequence(&[
        create_attacking_tokens(you(), &SPACECRAFT_ILLUSION, 1, each_opponent()),
        delay_with(2, those()),
    ]))])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&SPACECRAFT_ILLUSION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIP: &str = Card::USSStargazerHereAndThere;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The attacking token is exiled at end of combat")
                .permanents(P0, &[Permanent::new(SHIP).counters(CounterKind::Charge, 6)])
                .actions(&[
                    ME.attacks_with(SHIP),
                    Resolve,
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(12),
                    ME.controls(Token::SpacecraftIllusionToken.name, 0),
                ]),
        ];
}
