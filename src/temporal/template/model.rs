use crate::temporal::TemplateError;
use crate::temporal::day::{Block, BlockKind, DaySchedule};
use crate::temporal::time::{DTime, DTimeSpan};

use super::pause::{LunchPolicy, PauseRule, PauseStartWindow};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
                if let Some(window) = pause.window() {
                    let steps = self.choose_window_start(
                        pause,
                        window,
                        cursor,
                        elapsed,
                        group_count,
                        span,
                    )?;

                    for _ in 0..steps {
                        if elapsed + self.period > span {
                            return Err(TemplateError::PauseDoesNotFit {
                                kind: pause.kind(),
                                duration: pause.duration(),
                                remaining: span - elapsed,
                            });
                        }

                        blocks.push(academic(cursor, self.period));
                        cursor = cursor + self.period;
                        elapsed = elapsed + self.period;
                    }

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

                if group_count >= self.group_size {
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
            }

            if elapsed + self.period > span {
                break;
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

impl DayTemplate {
    fn choose_window_start(
        &self,
        pause: &PauseRule,
        window: PauseStartWindow,
        cursor: DTime,
        elapsed: DTimeSpan,
        group_count: u32,
        span: DTimeSpan,
    ) -> Result<usize, TemplateError> {
        if cursor > window.latest() {
            return Err(TemplateError::PauseWindowMissed {
                kind: pause.kind(),
                earliest: window.earliest(),
                latest: window.latest(),
            });
        }

        let preferred = if pause.kind() == BlockKind::EatingBreak {
            LunchPolicy::target()
        } else {
            window.earliest()
        };

        let mut current_cursor = cursor;
        let mut current_elapsed = elapsed;
        let mut current_group = group_count;
        let mut steps = 0;
        let mut best_fallback: Option<(u32, usize)> = None;
        let mut saw_window_boundary = false;

        if current_group > 0 && window.contains(current_cursor) {
            saw_window_boundary = true;

            if current_elapsed + pause.duration() <= span {
                best_fallback = Some((distance(current_cursor, preferred), 0));
            }
        }

        if current_group > 0
            && current_group.is_multiple_of(self.group_size)
            && window.contains(current_cursor)
        {
            if current_elapsed + pause.duration() <= span {
                return Ok(0);
            }

            return Err(TemplateError::PauseDoesNotFit {
                kind: pause.kind(),
                duration: pause.duration(),
                remaining: span - current_elapsed,
            });
        }

        loop {
            if current_elapsed + self.period > span {
                break;
            }

            current_cursor = current_cursor + self.period;
            current_elapsed = current_elapsed + self.period;
            current_group += 1;
            steps += 1;

            if current_cursor > window.latest() {
                break;
            }

            if current_cursor < window.earliest() {
                continue;
            }

            saw_window_boundary = true;

            if current_elapsed + pause.duration() > span {
                break;
            }

            if current_group.is_multiple_of(self.group_size) {
                return Ok(steps);
            }

            let distance = distance(current_cursor, preferred);

            if best_fallback.is_none_or(|(best, _)| distance < best) {
                best_fallback = Some((distance, steps));
            }
        }

        if let Some((_, steps)) = best_fallback {
            return Ok(steps);
        }

        if saw_window_boundary {
            Err(TemplateError::PauseDoesNotFit {
                kind: pause.kind(),
                duration: pause.duration(),
                remaining: span - current_elapsed,
            })
        } else {
            Err(TemplateError::PauseWindowMissed {
                kind: pause.kind(),
                earliest: window.earliest(),
                latest: window.latest(),
            })
        }
    }
}

fn distance(a: DTime, b: DTime) -> u32 {
    a.as_seconds().abs_diff(b.as_seconds())
}

fn academic(start: DTime, duration: DTimeSpan) -> Block {
    block(start, start + duration, BlockKind::Academic)
}

fn block(start: DTime, end: DTime, kind: BlockKind) -> Block {
    Block::new(start, end, kind).expect("el bloque generado es válido")
}
