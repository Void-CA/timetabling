use std::collections::{BTreeMap, BTreeSet};

use crate::institution::error::ModelError;
use crate::institution::model::{CurriculumEntry, Institution, Program};

pub(super) fn validate_curriculum(institution: &Institution, errors: &mut Vec<ModelError>) {
    let subject_ids: BTreeSet<&str> = institution
        .subjects
        .iter()
        .map(|subject| subject.id.as_str())
        .collect();
    let programs: BTreeMap<&str, &Program> = institution
        .programs
        .iter()
        .map(|program| (program.id.as_str(), program))
        .collect();

    for program in &institution.programs {
        if program.plan_name.trim().is_empty() {
            errors.push(ModelError::EmptyProgramPlan {
                program_id: program.id.clone(),
            });
        }
        if program.term_label.trim().is_empty() {
            errors.push(ModelError::EmptyProgramTermLabel {
                program_id: program.id.clone(),
            });
        }
        if program.term_count == 0 {
            errors.push(ModelError::InvalidProgramTermCount {
                program_id: program.id.clone(),
                term_count: program.term_count,
            });
        }
    }

    let mut seen: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut plan_subjects: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();

    for entry in &institution.curriculum {
        let key = (entry.program_id.as_str(), entry.subject_id.as_str());
        if !seen.insert(key) {
            errors.push(ModelError::DuplicateCurriculumEntry {
                program_id: entry.program_id.clone(),
                subject_id: entry.subject_id.clone(),
            });
        }

        if !subject_ids.contains(entry.subject_id.as_str()) {
            errors.push(ModelError::UnknownCurriculumSubject {
                program_id: entry.program_id.clone(),
                subject_id: entry.subject_id.clone(),
            });
        }

        if let Some(program) = programs.get(entry.program_id.as_str()) {
            plan_subjects
                .entry(entry.program_id.as_str())
                .or_default()
                .insert(entry.subject_id.as_str());

            if entry.level == 0 || entry.level > program.term_count {
                errors.push(ModelError::InvalidCurriculumLevel {
                    program_id: entry.program_id.clone(),
                    subject_id: entry.subject_id.clone(),
                    level: entry.level,
                    term_count: program.term_count,
                });
            }
        } else {
            errors.push(ModelError::UnknownCurriculumProgram {
                program_id: entry.program_id.clone(),
                subject_id: entry.subject_id.clone(),
            });
        }
    }

    for entry in &institution.curriculum {
        let Some(plan_subject_ids) = plan_subjects.get(entry.program_id.as_str()) else {
            continue;
        };
        let mut prerequisites_seen: BTreeSet<&str> = BTreeSet::new();

        for prerequisite_id in &entry.prerequisites {
            if !prerequisites_seen.insert(prerequisite_id.as_str()) {
                errors.push(ModelError::DuplicatePrerequisite {
                    program_id: entry.program_id.clone(),
                    subject_id: entry.subject_id.clone(),
                    prerequisite_id: prerequisite_id.clone(),
                });
                continue;
            }
            if prerequisite_id == &entry.subject_id {
                errors.push(ModelError::SelfPrerequisite {
                    program_id: entry.program_id.clone(),
                    subject_id: entry.subject_id.clone(),
                });
                continue;
            }
            if !plan_subject_ids.contains(prerequisite_id.as_str()) {
                errors.push(ModelError::UnknownPrerequisite {
                    program_id: entry.program_id.clone(),
                    subject_id: entry.subject_id.clone(),
                    prerequisite_id: prerequisite_id.clone(),
                });
            }
        }
    }

    for program in &institution.programs {
        let entries: Vec<&CurriculumEntry> = institution
            .curriculum
            .iter()
            .filter(|entry| entry.program_id == program.id)
            .collect();
        if let Some(path) = find_cycle(&entries) {
            errors.push(ModelError::PrerequisiteCycle {
                program_id: program.id.clone(),
                path,
            });
        }
    }
}

fn find_cycle(entries: &[&CurriculumEntry]) -> Option<Vec<String>> {
    let mut graph: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let plan_subjects: BTreeSet<&str> = entries
        .iter()
        .map(|entry| entry.subject_id.as_str())
        .collect();

    for entry in entries {
        let prerequisites = entry
            .prerequisites
            .iter()
            .map(String::as_str)
            .filter(|prerequisite| {
                *prerequisite != entry.subject_id
                    && plan_subjects.contains(prerequisite)
            })
            .collect();
        graph.insert(entry.subject_id.as_str(), prerequisites);
    }

    let mut state: BTreeMap<&str, u8> = BTreeMap::new();
    let mut stack: Vec<&str> = Vec::new();

    for &node in graph.keys() {
        if state.get(node).copied().unwrap_or(0) == 0
            && let Some(path) = visit(node, &graph, &mut state, &mut stack)
        {
            return Some(path);
        }
    }

    None
}

fn visit<'a>(
    node: &'a str,
    graph: &BTreeMap<&'a str, Vec<&'a str>>,
    state: &mut BTreeMap<&'a str, u8>,
    stack: &mut Vec<&'a str>,
) -> Option<Vec<String>> {
    state.insert(node, 1);
    stack.push(node);

    if let Some(neighbors) = graph.get(node) {
        for &next in neighbors {
            match state.get(next).copied().unwrap_or(0) {
                1 => {
                    let start = stack.iter().position(|&item| item == next).unwrap_or(0);
                    let mut cycle: Vec<String> = stack[start..]
                        .iter()
                        .map(|item| item.to_string())
                        .collect();
                    cycle.push(next.to_string());
                    return Some(cycle);
                }
                0 => {
                    if let Some(cycle) = visit(next, graph, state, stack) {
                        return Some(cycle);
                    }
                }
                _ => {}
            }
        }
    }

    stack.pop();
    state.insert(node, 2);
    None
}
