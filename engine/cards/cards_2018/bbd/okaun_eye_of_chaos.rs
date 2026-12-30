// Generated from the card store by `just card header`: notes go below the end marker.
//! Okaun, Eye of Chaos {4}{R}
//! Legendary Creature — Cyclops Berserker, 3/3
//!
//! Partner with Zndrsplt, Eye of Wisdom (When this creature enters, target player may put Zndrsplt
//! into their hand from their library, then shuffle.)
//! At the beginning of combat on your turn, flip a coin until you lose a flip.
//! Whenever a player wins a coin flip, double Okaun's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OkaunEyeOfChaos
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Zndrsplt, Eye of Wisdom")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Zndrsplt, Eye of Wisdom"),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&Effect::Choice(ChoiceEffect::FlipUntilLoss)),
        Ability::triggered(&Trigger::wins_coin_flip(Players::EachPlayer)).effect(&modify(
            this(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();
