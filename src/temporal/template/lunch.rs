use crate::temporal::time::DTimeSpan;

/// Política de obligatoriedad del almuerzo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LunchPolicy {
    #[default]
    Always,
    RequiredIfAtLeast(DTimeSpan),
    Optional,
}

impl LunchPolicy {
    pub fn requires_lunch(&self, span: DTimeSpan) -> bool {
        match self {
            Self::Always => true,
            Self::RequiredIfAtLeast(minimum) => span >= *minimum,
            Self::Optional => false,
        }
    }
}
