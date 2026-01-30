use serde::{Deserialize, Serialize};
use std::fmt;

/// All possible states for a knowledge base item
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ItemState {
    ResearchNeeded,
    ResearchInProgress,
    ResearchComplete,
    VettingInProgress,
    VettingComplete,
    RefinementInProgress,
    Published,
    Rejected,
    NeedsMoreResearch,
}

impl ItemState {
    /// Returns the string representation used in the database
    pub fn as_str(&self) -> &'static str {
        match self {
            ItemState::ResearchNeeded => "research-needed",
            ItemState::ResearchInProgress => "research-in-progress",
            ItemState::ResearchComplete => "research-complete",
            ItemState::VettingInProgress => "vetting-in-progress",
            ItemState::VettingComplete => "vetting-complete",
            ItemState::RefinementInProgress => "refinement-in-progress",
            ItemState::Published => "published",
            ItemState::Rejected => "rejected",
            ItemState::NeedsMoreResearch => "needs-more-research",
        }
    }

    /// Parse from database string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "research-needed" => Some(ItemState::ResearchNeeded),
            "research-in-progress" => Some(ItemState::ResearchInProgress),
            "research-complete" => Some(ItemState::ResearchComplete),
            "vetting-in-progress" => Some(ItemState::VettingInProgress),
            "vetting-complete" => Some(ItemState::VettingComplete),
            "refinement-in-progress" => Some(ItemState::RefinementInProgress),
            "published" => Some(ItemState::Published),
            "rejected" => Some(ItemState::Rejected),
            "needs-more-research" => Some(ItemState::NeedsMoreResearch),
            _ => None,
        }
    }

    /// Check if this is a terminal state (no further transitions allowed)
    pub fn is_terminal(&self) -> bool {
        matches!(self, ItemState::Published | ItemState::Rejected)
    }

    /// Get valid transitions from this state
    pub fn valid_transitions(&self) -> &'static [ItemState] {
        match self {
            ItemState::ResearchNeeded => &[ItemState::ResearchInProgress],
            ItemState::ResearchInProgress => &[ItemState::ResearchComplete],
            ItemState::ResearchComplete => &[ItemState::VettingInProgress],
            ItemState::VettingInProgress => &[
                ItemState::VettingComplete,
                ItemState::Rejected,
                ItemState::NeedsMoreResearch,
            ],
            ItemState::VettingComplete => &[ItemState::RefinementInProgress],
            ItemState::RefinementInProgress => &[ItemState::Published],
            ItemState::NeedsMoreResearch => &[ItemState::ResearchInProgress],
            ItemState::Published => &[],
            ItemState::Rejected => &[],
        }
    }

    /// Check if a transition to the target state is valid
    pub fn can_transition_to(&self, target: ItemState) -> bool {
        self.valid_transitions().contains(&target)
    }

    /// Get the folder name for file storage based on state
    pub fn storage_folder(&self) -> Option<&'static str> {
        match self {
            ItemState::ResearchInProgress | ItemState::ResearchComplete => Some("raw"),
            ItemState::VettingInProgress | ItemState::VettingComplete => Some("vetted"),
            ItemState::RefinementInProgress | ItemState::Published => Some("published"),
            _ => None,
        }
    }

    /// Get a human-readable description of the state
    pub fn description(&self) -> &'static str {
        match self {
            ItemState::ResearchNeeded => "Awaiting research",
            ItemState::ResearchInProgress => "Research in progress",
            ItemState::ResearchComplete => "Research complete, awaiting vetting",
            ItemState::VettingInProgress => "Vetting in progress",
            ItemState::VettingComplete => "Vetting complete, awaiting refinement",
            ItemState::RefinementInProgress => "Refinement in progress",
            ItemState::Published => "Published (complete)",
            ItemState::Rejected => "Rejected (failed vetting)",
            ItemState::NeedsMoreResearch => "Needs more research (sent back from vetting)",
        }
    }

    /// Get all states
    pub fn all() -> &'static [ItemState] {
        &[
            ItemState::ResearchNeeded,
            ItemState::ResearchInProgress,
            ItemState::ResearchComplete,
            ItemState::VettingInProgress,
            ItemState::VettingComplete,
            ItemState::RefinementInProgress,
            ItemState::Published,
            ItemState::Rejected,
            ItemState::NeedsMoreResearch,
        ]
    }
}

impl fmt::Display for ItemState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_transitions() {
        // Valid transitions
        assert!(ItemState::ResearchNeeded.can_transition_to(ItemState::ResearchInProgress));
        assert!(ItemState::ResearchInProgress.can_transition_to(ItemState::ResearchComplete));
        assert!(ItemState::VettingInProgress.can_transition_to(ItemState::Rejected));
        assert!(ItemState::VettingInProgress.can_transition_to(ItemState::NeedsMoreResearch));

        // Invalid transitions
        assert!(!ItemState::ResearchNeeded.can_transition_to(ItemState::Published));
        assert!(!ItemState::Published.can_transition_to(ItemState::ResearchNeeded));
        assert!(!ItemState::Rejected.can_transition_to(ItemState::ResearchNeeded));
    }

    #[test]
    fn test_terminal_states() {
        assert!(ItemState::Published.is_terminal());
        assert!(ItemState::Rejected.is_terminal());
        assert!(!ItemState::ResearchNeeded.is_terminal());
        assert!(!ItemState::VettingComplete.is_terminal());
    }

    #[test]
    fn test_roundtrip() {
        for state in ItemState::all() {
            let s = state.as_str();
            let parsed = ItemState::from_str(s).expect("Should parse");
            assert_eq!(*state, parsed);
        }
    }
}
