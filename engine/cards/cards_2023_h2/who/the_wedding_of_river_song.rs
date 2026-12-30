// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wedding of River Song {2}{W}
//! Sorcery
//!
//! Draw two cards, then you may exile a nonland card from your hand with a number of time counters
//! on it equal to its mana value. Then target opponent does the same. Cards exiled this way that
//! don't have suspend gain suspend.
//! Time travel. (For each suspended card you own and each permanent you control with a time counter
//! on it, you may add or remove a time counter.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// What you do first, and then the target opponent. A card of mana value 0 gets no counter, and
/// still gains suspend.
static DRAW_THEN_MAY_SUSPEND: Effect = sequence(&[
    draw(that_player(), 2),
    may_choose_hidden(
        that_player(),
        cards_in(Zone::Hand, &that_player(), nonland()),
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile(those()),
    for_each_object(those(), &SUSPEND_FOR_MANA_VALUE),
]);

static SUSPEND_FOR_MANA_VALUE: Effect = sequence(&[
    Effect::AddCounters {
        objects: Objects::Each,
        kind: CounterKind::Time,
        count: Amount::ManaValue(Objects::Each),
    },
    Effect::Keyword(&KeywordEffect::GainSuspend(Objects::Each)),
]);

pub static CARD: CardDef = Printed::TheWeddingOfRiverSong
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            starting_with_you(you_and_target_player(), &DRAW_THEN_MAY_SUSPEND),
            time_travel(),
        ]))])
    .card();
