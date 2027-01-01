// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Reflections {3}{U}
//! Sorcery
//!
//! Tempting offer — Choose target creature you control. Create a token that's a copy of that
//! creature. Each opponent may create a token that's a copy of that creature. For each opponent who
//! does, create a token that's a copy of that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemptWithReflections
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            create_copy(you(), target()),
            offer_each(
                each_opponent(),
                &create_copy(that_player(), target()),
                &sequence(&[]),
            ),
            // Your extra tokens are one event, not one for each opponent who accepted.
            create_copies_arriving(you(), target(), Amount::ThatMany, None, &Arrival::NONE),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting offer")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEMPT: &str = Card::TemptWithReflections;
    const KAMBAL: &str = Card::KambalProfiteeringMayor;
    const BEARS: &str = Prop::GreenCreature;
    const BOARD: [&str; 6] = [
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        KAMBAL,
        BEARS,
    ];
    const THIRD: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        // Kambal triggers once for each event in which opponents' tokens enter, and only once
        // a turn, so both opponents' copies are copied only if they entered together.
        Scenario::new("the copies of two opponents who accept enter together")
            .seats(3)
            .interaction(&[KAMBAL])
            .battlefield(P0, &BOARD)
            .hand(P0, &[TEMPT])
            .actions(&[
                ME.casts(TEMPT),
                ME.targets(BEARS),
                Resolve,
                THEM.yes(),
                THIRD.yes(),
                // Your two Kambal triggers for losing life, and the one that copies.
                Action::order_trigger(P0, KAMBAL, 1),
                Action::order_trigger(P0, KAMBAL, 1),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                THEM.controls(BEARS, 1),
                THIRD.controls(BEARS, 1),
                ME.controls(BEARS, 6),
            ]),
    ];
}
