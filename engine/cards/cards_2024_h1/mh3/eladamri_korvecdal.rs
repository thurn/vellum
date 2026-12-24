// Generated from the card store by `just card header`: notes go below the end marker.
//! Eladamri, Korvecdal {1}{G}{G}
//! Legendary Creature — Elf Warrior, 3/3
//!
//! You may look at the top card of your library any time.
//! You may cast creature spells from the top of your library.
//! {G}, {T}, Tap two untapped creatures you control: Reveal a card from your hand or the top card
//! of your library. If you reveal a creature card this way, put it onto the battlefield. Activate
//! only during your turn.
// End of the generated card header.

use crate::prelude::*;

/// "A card from your hand or the top card of your library".
const HAND_OR_TOP: Objects = Objects::And(
    &cards_in(Zone::Hand, &Players::You, Filter::Any),
    &top_of_library(&Players::You, 1),
);

const PUT_IT: PutOnto = onto_battlefield(those());

/// The choice is made unseen: an opponent learns the card when it is revealed.
const CHOOSE_IT: Effect = Effect::Choose {
    player: Players::You,
    among: HAND_OR_TOP,
    prompt: Prompt::new(Purpose::Choose).most(1),
    optional: false,
    hidden: true,
};

pub static CARD: CardDef = Printed::EladamriKorvecdal
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: creature(),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::TAP, CostPart::tap_n(creature(), 2)],
        ))
        .effect(&sequence(&[
            CHOOSE_IT,
            reveal(those()),
            if_then(
                Condition::Is(those(), creature()),
                &put_onto_battlefield(&PUT_IT),
            ),
        ]))
        .during_your_turn(),
    ])
    .card();
