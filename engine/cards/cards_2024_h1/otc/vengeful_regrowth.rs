// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Regrowth {4}{G}{G}
//! Sorcery
//!
//! Return up to three target land cards from your graveyard to the battlefield tapped. Create that
//! many 4/2 green Plant Warrior creature tokens with reach.
//! Flashback {6}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 0bbe34152d66, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vengeful Regrowth
use vellum_card::PutOnto;
static PLANT_WARRIOR: CardDef = Token::PlantWarriorToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::VengefulRegrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            create_tokens_arriving(you(), &PLANT_WARRIOR, Amount::ThatMany, Arrival::NONE),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{G}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&PLANT_WARRIOR]);
