//! The instructions of a game played for ante.

use crate::prelude::{Ability, AnteEffect, Cost, Effect, KeywordEffect, Objects, sequence};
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
