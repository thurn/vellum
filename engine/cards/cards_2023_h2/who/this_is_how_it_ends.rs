// Generated from the card store by `just card header`: notes go below the end marker.
//! This Is How It Ends {3}{B}
//! Instant
//!
//! Target creature's owner shuffles it into their library, then faces a villainous choice — They
//! lose 5 life, or they shuffle another creature they own into their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature that the player who faces the choice owns, whoever controls it. The target is in its
/// owner's library by then, so any of these is another one.
const ANOTHER_THEY_OWN: Filter = Filter::All(&[creature(), Filter::Owned(&Players::ThatPlayer)]);

pub static CARD: CardDef = Printed::ThisIsHowItEnds
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            shuffle_into(owner_of(target()), target()),
            for_each_player(
                owner_of(target()),
                &villainous_choice(
                    that_player(),
                    &[
                        lose_life(that_player(), 5),
                        sequence(&[
                            choose(
                                that_player(),
                                permanents(ANOTHER_THEY_OWN),
                                Prompt::new(Purpose::Choose).most(1),
                            ),
                            shuffle_into(that_player(), those()),
                        ]),
                    ],
                ),
            ),
        ]))])
    .card();
