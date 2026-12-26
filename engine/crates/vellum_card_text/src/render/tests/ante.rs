//! The instructions of a game played for ante.

use crate::prelude::{
    Ability, AnteEffect, Cost, Effect, Filter, KeywordEffect, Objects, Players, TargetSpec,
    sequence, target,
};
use crate::render::render_ability;

/// Jeweled Bird antes itself and takes back the rest: "Ante Jeweled Bird. ... put all other
/// cards you own from the ante into your graveyard".
#[test]
fn anting_and_taking_back_the_ante_say_what_moves() {
    static BOTH: Effect = sequence(&[
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(Objects::This))),
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ReturnFromAnte {
            except: Objects::Those,
        })),
    ]);
    assert_eq!(
        render_ability(&Ability::activated(Cost::NONE).effect(&BOTH)),
        "{0}: Ante this permanent. Put all other cards you own from the ante into your graveyard."
    );
}

/// Darkpact says "that card" of the card in the ante that its controller now owns.
#[test]
fn a_new_owner_and_the_exchange_name_the_card_in_the_ante() {
    static IN_THE_ANTE: TargetSpec = TargetSpec::ante_card(Filter::Any);
    static BOTH: Effect = sequence(&[
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::BecomeOwner {
            player: Players::You,
            cards: target(),
        })),
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ExchangeWithLibraryTop(
            target(),
        ))),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().target(&IN_THE_ANTE).effect(&BOTH)),
        "You own target card in the ante. Exchange that card with the top card of your library."
    );
}
