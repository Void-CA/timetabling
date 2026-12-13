use crate::temporal::schedule::{Block, BlockKind, Schedule};
use crate::temporal::template::{PauseRule, ScheduleTemplate};
use crate::temporal::time::{DTime, DTimeSpan};

use super::{DaySummary, Interruption, Run};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

fn minutes(value: u32) -> DTimeSpan {
    DTimeSpan::from_minutes(value)
}

fn block(start: DTime, end: DTime, kind: BlockKind) -> Block {
    Block::new(start, end, kind).unwrap()
}

fn academic(start: DTime, end: DTime) -> Block {
    block(start, end, BlockKind::Academic)
}

fn summary(blocks: Vec<Block>) -> DaySummary {
    Schedule::new(blocks).unwrap().summary()
}

fn ulsa() -> DaySummary {
    ScheduleTemplate::new(
        at(8, 0),
        at(16, 40),
        minutes(50),
        2,
        vec![
            PauseRule::new(BlockKind::Break, minutes(20)).unwrap(),
            PauseRule::new(BlockKind::EatingBreak, minutes(80)).unwrap(),
            PauseRule::new(BlockKind::Break, minutes(20)).unwrap(),
        ],
    )
    .unwrap()
    .build()
    .summary()
}

#[test]
fn ulsa_produce_cuatro_runs_de_cien_minutos() {
    let summary = ulsa();

    assert_eq!(summary.runs().len(), 4);
    assert_eq!(
        summary
            .run_lengths()
            .map(|span| span.as_minutes())
            .collect::<Vec<u32>>(),
        vec![100, 100, 100, 100]
    );
    assert_eq!(summary.longest_run().unwrap().duration(), minutes(100));
    assert_eq!(summary.mean_run(), Some(minutes(100)));
    assert_eq!(summary.runs()[0].start(), at(8, 0));
    assert_eq!(summary.runs()[0].end(), at(9, 40));
    assert_eq!(summary.runs()[3].start(), at(15, 0));
    assert_eq!(summary.runs()[3].end(), at(16, 40));
}

#[test]
fn ulsa_episodios_de_una_pausa_cada_uno() {
    let summary = ulsa();

    assert_eq!(summary.interruptions().len(), summary.runs().len() - 1);
    assert_eq!(
        summary
            .interruptions()
            .iter()
            .map(|interruption| interruption.duration().as_minutes())
            .collect::<Vec<u32>>(),
        vec![20, 80, 20]
    );
    assert!(
        summary
            .interruptions()
            .iter()
            .all(|interruption| interruption.blocks().len() == 1)
    );
    assert_eq!(
        summary
            .interruptions()
            .iter()
            .flat_map(|interruption| interruption.blocks())
            .map(Block::kind)
            .collect::<Vec<BlockKind>>(),
        vec![BlockKind::Break, BlockKind::EatingBreak, BlockKind::Break]
    );
}

#[test]
fn conserva_las_fronteras_de_periodo() {
    let summary = ulsa();
    let starts: Vec<DTime> = summary.period_starts().collect();

    assert_eq!(starts.len(), 8);
    assert_eq!(starts[0], at(8, 0));
    assert_eq!(starts[7], at(15, 50));
    assert!(starts.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(
        starts
            .iter()
            .all(|start| summary.run_index_at(*start).is_some())
    );
}

#[test]
fn fusiona_bloques_academicos_contiguos() {
    let summary = summary(vec![
        academic(at(8, 0), at(9, 40)),
        academic(at(9, 40), at(11, 20)),
    ]);

    assert_eq!(summary.runs().len(), 1);
    assert_eq!(summary.runs()[0].duration(), minutes(200));
    assert_eq!(summary.runs()[0].blocks().len(), 2);
    assert_eq!(summary.period_starts().count(), 2);
    assert!(summary.interruptions().is_empty());
}

#[test]
fn detecta_huecos_entre_runs() {
    let summary = summary(vec![
        academic(at(8, 0), at(8, 50)),
        academic(at(10, 0), at(10, 50)),
    ]);

    assert_eq!(summary.runs().len(), 2);
    assert_eq!(summary.interruptions().len(), 1);
    assert_eq!(summary.interruptions()[0].blocks().len(), 1);
    assert_eq!(
        summary.interruptions()[0].blocks()[0].kind(),
        BlockKind::Unavailable
    );
    assert_eq!(
        summary.interruptions()[0].blocks()[0].duration(),
        minutes(70)
    );
    assert_eq!(
        summary.interruptions()[0].to_string(),
        "Unavailable 01:10:00"
    );
}

#[test]
fn unifica_unassigned_con_hueco() {
    let explicito = summary(vec![
        academic(at(8, 0), at(8, 50)),
        block(at(8, 50), at(9, 30), BlockKind::Unavailable),
        academic(at(9, 30), at(10, 20)),
    ]);
    let implicito = summary(vec![
        academic(at(8, 0), at(8, 50)),
        academic(at(10, 0), at(10, 50)),
    ]);

    assert_eq!(
        explicito.interruptions()[0].blocks()[0].kind(),
        BlockKind::Unavailable
    );
    assert_eq!(explicito.interruptions()[0].duration(), minutes(40));
    assert_eq!(
        implicito.interruptions()[0].blocks()[0].kind(),
        BlockKind::Unavailable
    );
    assert_eq!(implicito.interruptions()[0].duration(), minutes(70));
}

#[test]
fn agrupa_pausas_adyacentes_en_un_solo_episodio() {
    let summary = summary(vec![
        academic(at(8, 0), at(8, 50)),
        block(at(8, 50), at(9, 10), BlockKind::Break),
        block(at(9, 10), at(9, 30), BlockKind::EatingBreak),
        academic(at(9, 30), at(10, 20)),
    ]);

    let interruption = &summary.interruptions()[0];

    assert_eq!(interruption.blocks().len(), 2);
    assert_eq!(interruption.duration(), minutes(40));
    assert_eq!(
        interruption.to_string(),
        "Break 00:20:00 + EatingBreak 00:20:00"
    );
}

#[test]
fn acepta_un_horario_sin_runs() {
    let summary = summary(vec![block(at(8, 0), at(8, 20), BlockKind::Break)]);

    assert!(summary.runs().is_empty());
    assert!(summary.interruptions().is_empty());
    assert_eq!(summary.period_starts().count(), 0);
    assert!(summary.longest_run().is_none());
    assert!(summary.mean_run().is_none());
    assert_eq!(summary.run_lengths().count(), 0);
    assert_eq!(summary.run_index_at(at(8, 10)), None);
}

#[test]
fn calcula_runs_cruzando_medianoche() {
    let summary = summary(vec![
        academic(at(22, 0), at(23, 30)),
        academic(at(23, 30), at(1, 0)),
        block(at(1, 0), at(1, 30), BlockKind::Break),
        academic(at(1, 30), at(4, 30)),
    ]);

    assert_eq!(summary.runs().len(), 2);
    assert_eq!(
        summary
            .run_lengths()
            .map(|span| span.as_minutes())
            .collect::<Vec<u32>>(),
        vec![180, 180]
    );
    assert_eq!(summary.interruptions()[0].duration(), minutes(30));
    assert_eq!(
        summary.period_starts().collect::<Vec<DTime>>(),
        vec![at(22, 0), at(23, 30), at(1, 30)]
    );
}

#[test]
fn ubica_el_run_que_contiene_un_instante() {
    let summary = summary(vec![
        academic(at(8, 0), at(9, 40)),
        academic(at(10, 0), at(10, 50)),
    ]);

    assert_eq!(summary.run_index_at(at(8, 0)), Some(0));
    assert_eq!(summary.run_index_at(at(9, 39)), Some(0));
    assert_eq!(summary.run_index_at(at(9, 40)), None);
    assert_eq!(summary.run_index_at(at(10, 0)), Some(1));
    assert_eq!(summary.run_index_at(at(11, 0)), None);
}

#[test]
fn muestra_runs_y_episodios() {
    let summary = summary(vec![
        academic(at(8, 0), at(9, 40)),
        block(at(9, 40), at(10, 0), BlockKind::Break),
        academic(at(10, 0), at(10, 50)),
    ]);

    assert_eq!(summary.runs()[0].to_string(), "08:00 -> 09:40 (01:40:00)");
    assert_eq!(summary.interruptions()[0].to_string(), "Break 00:20:00");
    assert_eq!(BlockKind::Unavailable.to_string(), "Unavailable");
}

#[test]
fn un_run_expone_sus_periodos_y_contiene_instantes() {
    let run = Run::new(vec![
        academic(at(8, 0), at(8, 50)),
        academic(at(8, 50), at(9, 40)),
    ]);

    assert_eq!(run.start(), at(8, 0));
    assert_eq!(run.end(), at(9, 40));
    assert_eq!(run.duration(), minutes(100));
    assert_eq!(
        run.period_starts().collect::<Vec<DTime>>(),
        vec![at(8, 0), at(8, 50)]
    );
    assert!(run.contains(at(8, 0)));
    assert!(run.contains(at(9, 39)));
    assert!(!run.contains(at(9, 40)));
}

#[test]
fn una_interrupcion_suma_sus_bloques() {
    let interruption = Interruption::new(vec![
        block(at(8, 50), at(9, 10), BlockKind::Break),
        block(at(9, 10), at(9, 30), BlockKind::EatingBreak),
    ]);

    assert_eq!(interruption.start(), at(8, 50));
    assert_eq!(interruption.end(), at(9, 30));
    assert_eq!(interruption.duration(), minutes(40));
    assert_eq!(interruption.blocks().len(), 2);
}
