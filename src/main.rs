pub mod activity;
pub mod helpers;
pub mod placement;
pub mod prelude;
pub mod structure;
pub mod time;

use crate::helpers::ulsa;
use crate::prelude::*;

fn report(activity: &Activity, summary: &DaySummary) {
    println!();
    println!("Actividad: {activity}");
    println!("  Política:  {}", activity.split_policy());

    let placements = Placement::find(summary, activity);

    println!("  ¿Aloja?    {}", !placements.is_empty());
    println!("  Placements: {}", placements.len());

    for placement in &placements {
        println!("    {placement}");
    }
}

fn main() {
    let day = ulsa().build();
    let summary = day.summary();

    for block in &day {
        println!("{block}");
    }

    println!();
    println!("Jornada:   {} -> {}", day.starts_at(), day.ends_at());
    println!("Extensión: {}", day.total_span());
    println!("Capacidad académica: {}", day.academic_capacity());
    println!("Bloques académicos: {}", day.academic_blocks().count());

    println!();
    println!("Runs contiguos:");

    for run in summary.runs() {
        println!("  {run}");
    }

    println!(
        "Continuidad máxima: {}",
        summary
            .longest_run()
            .map(|run| run.duration().to_string())
            .unwrap_or_else(|| "ninguna".to_string())
    );
    println!(
        "Continuidad media:  {}",
        summary
            .mean_run()
            .map(|span| span.to_string())
            .unwrap_or_else(|| "ninguna".to_string())
    );

    let clase =
        Activity::new(ActivityType::Class, DTimeSpan::from_minutes(150)).expect("actividad válida");
    let conferencia = Activity::new(ActivityType::Conference, DTimeSpan::from_minutes(100))
        .expect("actividad válida");
    let flexible = Activity::new(ActivityType::Class, DTimeSpan::from_minutes(150))
        .expect("actividad válida")
        .split(SplitPolicy::Split {
            max_interruptions: 1,
            breaks: true,
            eating_breaks: false,
            min_chunk: DTimeSpan::zero(),
        });
    let jornada_completa = Activity::new(ActivityType::Meeting, DTimeSpan::from_minutes(400))
        .expect("actividad válida")
        .interruptible();

    report(&clase, &summary);
    report(&conferencia, &summary);
    report(&flexible, &summary);
    report(&jornada_completa, &summary);
}
