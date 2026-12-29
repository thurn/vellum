// Generated from the card store by `just card header`: notes go below the end marker.
//! Taster of Wares {2}{B}
//! Creature — Goblin Warlock, 3/2
//!
//! When this creature enters, target opponent reveals X cards from their hand, where X is the
//! number of Goblins you control. You choose one of those cards. That player exiles it. If an
//! instant or sorcery card is exiled this way, you may cast it for as long as you control this
//! creature, and mana of any type can be spent to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Goblins you control", as the ability resolves.
const GOBLINS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Goblin),
    yours(),
])));

pub static CARD: CardDef = Printed::TasterOfWares
    .abilities(&[when_enters(&sequence(&[
        Effect::ChooseCards {
            player: target_player(),
            among: hand_of(&target_player()),
            count: GOBLINS,
            limit: PickLimit::Exactly,
            prompt: Prompt::new(Purpose::Choose),
        },
        reveal(those()),
        choose(
            you(),
            those(),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Exile, Place::None),
        ),
        exile(those()),
        permit_cast(
            you(),
            Objects::Matching(
                &those(),
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            ),
            Duration::WhileSource(SourceBound::YOU_CONTROL),
            CastTerms::PLAIN.any_mana(),
        ),
    ]))
    .target(&TargetSpec::opponent())])
    .card();
