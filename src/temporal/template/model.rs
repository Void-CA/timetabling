use crate::temporal::TemplateError;
use crate::temporal::day::{Block, BlockKind, DaySchedule};
use crate::temporal::time::{DTime, DTimeSpan};

use super::lunch::LunchPolicy;
use super::pause::PauseRule;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayTemplate {
    start: DTime,
    end: DTime,
    period: DTimeSpan,
    group_size: u32,
    pauses: Vec<PauseRule>,
    lunch_policy: LunchPolicy,
}

impl DayTemplate {
    pub fn new(
        start: DTime,
        end: DTime,
        period: DTimeSpan,
        group_size: u32,
        pauses: Vec<PauseRule>,
    ) -> Result<Self, TemplateError> {
        if period.is_zero() {
            return Err(TemplateError::ZeroPeriod);
        }

        if group_size == 0 {
            return Err(TemplateError::ZeroGroupSize);
        }

        let span = end - start;

        if period > span {
            return Err(TemplateError::PeriodExceedsDay { period, span });
        }

        Ok(Self {
            start,
            end,
            period,
            group_size,
            pauses,
            lunch_policy: LunchPolicy::Always,
        })
    }

    pub fn with_lunch_policy(mut self, policy: LunchPolicy) -> Self {
        self.lunch_policy = policy;
        self
    }

    pub fn start(&self) -> DTime {
        self.start
    }

    pub fn end(&self) -> DTime {
        self.end
    }

    pub fn period(&self) -> DTimeSpan {
        self.period
    }

    pub fn group_size(&self) -> u32 {
        self.group_size
    }

    pub fn pauses(&self) -> &[PauseRule] {
        &self.pauses
    }

    pub fn lunch_policy(&self) -> LunchPolicy {
        self.lunch_policy
    }

    pub fn declared_span(&self) -> DTimeSpan {
        self.end - self.start
    }

    pub fn build(&self) -> Result<DaySchedule, TemplateError> {
        let span = self.declared_span();
        let lunch_count = self
            .pauses
            .iter()
            .filter(|pause| pause.kind() == BlockKind::EatingBreak)
            .count();

        if lunch_count > 1 {
            return Err(TemplateError::MultipleLunchPauses);
        }

        if lunch_count == 0 && self.lunch_policy.requires_lunch(span) {
            return Err(TemplateError::MissingLunch);
        }

        let mut blocks = Vec::new();
        let mut cursor = self.start;
        let mut elapsed = DTimeSpan::zero();
        let mut group_count = 0;
        let mut pause_index = 0;

        loop {
            if let Some(pause) = self.pauses.get(pause_index) {
                let can_place_now = match pause.window() {
                    Some(window) => window.contains(cursor),
                    None => group_count >= self.group_size,
                };

                if can_place_now {
                    if elapsed + pause.duration() > span {
                        return Err(TemplateError::PauseDoesNotFit {
                            kind: pause.kind(),
                            duration: pause.duration(),
                            remaining: span - elapsed,
                        });
                    }

                    blocks.push(block(cursor, cursor + pause.duration(), pause.kind()));
                    cursor = cursor + pause.duration();
                    elapsed = elapsed + pause.duration();
                    group_count = 0;
                    pause_index += 1;
                    continue;
                }

                if let Some(window) = pause.window()
                    && cursor > window.latest()
                {
                    return Err(TemplateError::PauseWindowMissed {
                        kind: pause.kind(),
                        earliest: window.earliest(),
                        latest: window.latest(),
                    });
                }
            }

            if elapsed + self.period > span {
                break;
            }

            if let Some(window) = self.pauses.get(pause_index).and_then(PauseRule::window)
                && cursor < window.earliest()
                && cursor + self.period > window.latest()
            {
                return Err(TemplateError::PauseWindowMissed {
                    kind: self.pauses[pause_index].kind(),
                    earliest: window.earliest(),
                    latest: window.latest(),
                });
            }

            blocks.push(academic(cursor, self.period));
            cursor = cursor + self.period;
            elapsed = elapsed + self.period;
            group_count += 1;
        }

        if let Some(pause) = self.pauses.get(pause_index) {
            return match pause.window() {
                Some(window) => Err(TemplateError::PauseWindowMissed {
                    kind: pause.kind(),
                    earliest: window.earliest(),
                    latest: window.latest(),
                }),
                None => Err(TemplateError::PauseDoesNotFit {
                    kind: pause.kind(),
                    duration: pause.duration(),
                    remaining: span - elapsed,
                }),
            };
        }

        let remaining = span - elapsed;

        if !remaining.is_zero() {
            blocks.push(block(cursor, cursor + remaining, BlockKind::Unavailable));
        }

        Ok(DaySchedule::new(blocks).expect("la plantilla genera un horario válido"))
    }
}

fn academic(start: DTime, duration: DTimeSpan) -> Block {
    block(start, start + duration, BlockKind::Academic)
}

fn block(start: DTime, end: DTime, kind: BlockKind) -> Block {
    Block::new(start, end, kind).expect("el bloque generado es válido")
}
