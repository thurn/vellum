// Generated from the card store by `just card header`: notes go below the end marker.
//! Juxtapose {3}{U}
//! Sorcery
//!
//! You and target player exchange control of the creature you each control with the greatest mana
//! value. Then exchange control of artifacts the same way. If two or more permanents a player
//! controls are tied for greatest, their controller chooses one of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn greatest(kind: Types) -> Filter {
    Filter::GreatestOfController(Stat::ManaValue, kind)
}

const YOUR_CREATURE: Filter = Filter::All(&[creature(), greatest(Types::CREATURE)]);
const YOUR_ARTIFACT: Filter =
    Filter::All(&[Filter::Types(Types::ARTIFACT), greatest(Types::ARTIFACT)]);

// Each player breaks a tie among their own, and then the two chosen are exchanged. A player with
// none leaves nothing to exchange.
pub static CARD: CardDef = Printed::Juxtapose
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose(
                you(),
                permanents_controlled_by(&Players::You, YOUR_CREATURE),
                Prompt::new(Purpose::Choose).most(1),
            ),
            for_each_object(
                those(),
                &sequence(&[
                    choose(
                        target_player(),
                        permanents_controlled_by(&target_player(), YOUR_CREATURE),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    exchange_control(Objects::Each, those()),
                ]),
            ),
            choose(
                you(),
                permanents_controlled_by(&Players::You, YOUR_ARTIFACT),
                Prompt::new(Purpose::Choose).most(1),
            ),
            for_each_object(
                those(),
                &sequence(&[
                    choose(
                        target_player(),
                        permanents_controlled_by(&target_player(), YOUR_ARTIFACT),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    exchange_control(Objects::Each, those()),
                ]),
            ),
        ]))])
    .card();
