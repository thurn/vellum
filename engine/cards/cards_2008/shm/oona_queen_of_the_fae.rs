// Generated from the card store by `just card header`: notes go below the end marker.
//! Oona, Queen of the Fae {3}{U/B}{U/B}{U/B}
//! Legendary Creature — Faerie Wizard, 5/5
//!
//! Flying
//! {X}{U/B}: Choose a color. Target opponent exiles the top X cards of their library. For each card
//! of the chosen color exiled this way, create a 1/1 blue and black Faerie Rogue creature token
//! with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FAERIE_ROGUE: CardDef = Token::FaerieRogueToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::OonaQueenOfTheFae
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{U/B}")))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::Color),
            exile(top_of_library_amount(&target_player(), &Amount::X)),
            create_tokens_arriving(
                you(),
                &FAERIE_ROGUE,
                Amount::Count(&matching(
                    &Objects::ExiledThisWay,
                    Filter::Chosen(ChosenKind::Color),
                )),
                Arrival::NONE,
            ),
        ]))])
    .card()
    .creating(&[&FAERIE_ROGUE]);
