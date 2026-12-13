use super::{PauseRule, ScheduleTemplate, TemplateError};
use crate::temporal::schedule::{Block, BlockKind, Schedule};
use crate::temporal::time::{DTime, DTimeSpan};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

fn pause(kind: BlockKind, minutes: u32) -> PauseRule {
    PauseRule::new(kind, DTimeSpan::from_minutes(minutes)).unwrap()
}

fn block(start: DTime, end: DTime, kind: BlockKind) -> Block {
    Block::new(start, end, kind).unwrap()
}

fn ulsa() -> ScheduleTemplate {
    ScheduleTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        2,
        vec![
            pause(BlockKind::Break, 20),
            pause(BlockKind::EatingBreak, 80),
            pause(BlockKind::Break, 20),
        ],
    )
    .unwrap()
}

#[test]
fn reproduce_la_jornada_de_ulsa() {
    let expected = Schedule::new(vec![
        block(at(8, 0), at(8, 50), BlockKind::Academic),
        block(at(8, 50), at(9, 40), BlockKind::Academic),
        block(at(9, 40), at(10, 0), BlockKind::Break),
        block(at(10, 0), at(10, 50), BlockKind::Academic),
        block(at(10, 50), at(11, 40), BlockKind::Academic),
        block(at(11, 40), at(13, 0), BlockKind::EatingBreak),
        block(at(13, 0), at(13, 50), BlockKind::Academic),
        block(at(13, 50), at(14, 40), BlockKind::Academic),
        block(at(14, 40), at(15, 0), BlockKind::Break),
        block(at(15, 0), at(15, 50), BlockKind::Academic),
        block(at(15, 50), at(16, 40), BlockKind::Academic),
    ])
    .unwrap();

    assert_eq!(ulsa().build(), expected);
}

#[test]
fn cubre_la_jornada_sin_bloques_vacios() {
    let schedule = ulsa().build();

    assert_eq!(schedule.blocks().len(), 11);
    assert_eq!(schedule.academic_blocks().count(), 8);
    assert_eq!(schedule.academic_capacity(), DTimeSpan::from_minutes(400));
    assert_eq!(schedule.total_span(), DTimeSpan::from_minutes(520));
    assert_eq!(schedule.starts_at(), at(8, 0));
    assert_eq!(schedule.ends_at(), at(16, 40));
    assert!(
        schedule
            .blocks()
            .iter()
            .all(|block| block.kind() != BlockKind::Unavailable)
    );
}

#[test]
fn encadena_cada_grupo_con_su_pausa() {
    let schedule = ulsa().build();
    let kinds: Vec<BlockKind> = schedule.blocks().iter().map(Block::kind).collect();

    assert_eq!(
        kinds,
        vec![
            BlockKind::Academic,
            BlockKind::Academic,
            BlockKind::Break,
            BlockKind::Academic,
            BlockKind::Academic,
            BlockKind::EatingBreak,
            BlockKind::Academic,
            BlockKind::Academic,
            BlockKind::Break,
            BlockKind::Academic,
            BlockKind::Academic,
        ]
    );
}

#[test]
fn deja_el_remanente_como_unavailable() {
    let template = ScheduleTemplate::new(
        at(8, 0),
        at(17, 0),
        DTimeSpan::from_minutes(50),
        2,
        vec![
            pause(BlockKind::Break, 20),
            pause(BlockKind::EatingBreak, 80),
            pause(BlockKind::Break, 20),
        ],
    )
    .unwrap();

    let schedule = template.build();
    let last = schedule.blocks().last().unwrap();

    assert_eq!(last.kind(), BlockKind::Unavailable);
    assert_eq!(last.start(), at(16, 40));
    assert_eq!(last.end(), at(17, 0));
}

#[test]
fn se_detiene_cuando_se_agotan_las_pausas() {
    let template = ScheduleTemplate::new(
        at(8, 0),
        at(10, 40),
        DTimeSpan::from_minutes(50),
        2,
        vec![pause(BlockKind::Break, 20)],
    )
    .unwrap();

    let schedule = template.build();
    let last = schedule.blocks().last().unwrap();

    assert_eq!(schedule.blocks().len(), 4);
    assert_eq!(last.kind(), BlockKind::Unavailable);
    assert_eq!(last.duration(), DTimeSpan::from_minutes(40));
}

#[test]
fn grupos_de_un_periodo_alternan_pausas() {
    let template = ScheduleTemplate::new(
        at(8, 0),
        at(10, 0),
        DTimeSpan::from_minutes(50),
        1,
        vec![pause(BlockKind::Break, 20)],
    )
    .unwrap();

    let schedule = template.build();
    let academic: Vec<DTimeSpan> = schedule.academic_blocks().map(Block::duration).collect();

    assert_eq!(schedule.blocks().len(), 3);
    assert_eq!(academic, vec![DTimeSpan::from_minutes(50); 2]);
}

#[test]
fn genera_lo_mismo_en_cada_construccion() {
    assert_eq!(ulsa().build(), ulsa().build());
}

#[test]
fn expone_sus_parametros() {
    let template = ulsa();

    assert_eq!(template.start(), at(8, 0));
    assert_eq!(template.end(), at(16, 40));
    assert_eq!(template.period(), DTimeSpan::from_minutes(50));
    assert_eq!(template.group_size(), 2);
    assert_eq!(template.pauses().len(), 3);
    assert_eq!(template.declared_span(), DTimeSpan::from_minutes(520));
}

#[test]
fn rechaza_periodo_cero() {
    assert_eq!(
        ScheduleTemplate::new(at(8, 0), at(16, 40), DTimeSpan::zero(), 2, vec![]),
        Err(TemplateError::ZeroPeriod)
    );
}

#[test]
fn rechaza_grupo_vacio() {
    assert_eq!(
        ScheduleTemplate::new(at(8, 0), at(16, 40), DTimeSpan::from_minutes(50), 0, vec![]),
        Err(TemplateError::ZeroGroupSize)
    );
}

#[test]
fn rechaza_periodo_mayor_que_la_jornada() {
    assert_eq!(
        ScheduleTemplate::new(at(8, 0), at(9, 0), DTimeSpan::from_minutes(90), 2, vec![]),
        Err(TemplateError::PeriodExceedsDay {
            period: DTimeSpan::from_minutes(90),
            span: DTimeSpan::from_minutes(60),
        })
    );
}

#[test]
fn rechaza_pausa_cero() {
    assert_eq!(
        PauseRule::new(BlockKind::Break, DTimeSpan::zero()),
        Err(TemplateError::ZeroPause)
    );
}

#[test]
fn rechaza_pausa_que_no_sea_descanso_o_almuerzo() {
    assert_eq!(
        PauseRule::new(BlockKind::Academic, DTimeSpan::from_minutes(20)),
        Err(TemplateError::InvalidPauseKind)
    );
    assert_eq!(
        PauseRule::new(BlockKind::Unavailable, DTimeSpan::from_minutes(20)),
        Err(TemplateError::InvalidPauseKind)
    );
}

#[test]
fn muestra_pausas_y_errores() {
    assert_eq!(pause(BlockKind::Break, 20).to_string(), "Break 00:20:00");
    assert_eq!(BlockKind::EatingBreak.to_string(), "EatingBreak");
    assert_eq!(
        TemplateError::ZeroGroupSize.to_string(),
        "un grupo debe tener al menos un período académico"
    );
    assert_eq!(
        TemplateError::InvalidPauseKind.to_string(),
        "una pausa solo puede ser un descanso o un almuerzo"
    );
    assert_eq!(
        TemplateError::PeriodExceedsDay {
            period: DTimeSpan::from_minutes(90),
            span: DTimeSpan::from_minutes(60),
        }
        .to_string(),
        "el período 01:30:00 no cabe en una jornada de 01:00:00"
    );
}
