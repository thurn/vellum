use std::fmt;

use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::BaselineFailure;
use ignite_core::traits::Error;

/// A reported staging failure that the gate still has to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnfiledRegression {
    Filing(Error),
    /// The fleet has yet to run the check for the request `ticket`. `question` asks the hub
    /// whether it has.
    Verification {
        ticket: TicketId,
        question: Option<Box<BaselineFailure>>,
    },
    Passed,
}

impl fmt::Display for UnfiledRegression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Filing(error) => write!(f, "the hub could not file its regression ({error})"),
            Self::Verification { ticket, .. } => {
                write!(f, "fleet verification is tracked in {ticket}")
            }
            Self::Passed => f.write_str("the fleet passed this check on staging"),
        }
    }
}
