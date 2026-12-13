use crate::temporal::time::DTimeSpan;

use super::error::ActivityError;
use super::split::SplitPolicy;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActivityType {
    Class,
    Conference,
    Meeting,
    Lab,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    kind: ActivityType,
    duration: DTimeSpan,
    split: SplitPolicy,
}

impl Activity {
    pub fn new(kind: ActivityType, duration: DTimeSpan) -> Result<Self, ActivityError> {
        if duration.is_zero() {
            return Err(ActivityError::EmptyDuration);
        }

        Ok(Self {
            kind,
            duration,
            split: SplitPolicy::Contiguous,
        })
    }

    pub fn interruptible(mut self) -> Self {
        self.split = SplitPolicy::permissive();
        self
    }

    pub fn contiguous(mut self) -> Self {
        self.split = SplitPolicy::Contiguous;
        self
    }

    pub fn split(mut self, policy: SplitPolicy) -> Self {
        self.split = policy;
        self
    }

    pub fn kind(&self) -> ActivityType {
        self.kind
    }

    pub fn duration(&self) -> DTimeSpan {
        self.duration
    }

    pub fn split_policy(&self) -> SplitPolicy {
        self.split
    }

    pub fn is_interruptible(&self) -> bool {
        self.split != SplitPolicy::Contiguous
    }
}
