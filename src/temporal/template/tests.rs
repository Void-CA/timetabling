use super::{DayTemplate, LunchPolicy, PauseRule, PauseStartWindow, TemplateError};
use crate::temporal::day::{Block, BlockKind, DaySchedule};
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

fn ulsa() -> DayTemplate {
    DayTemplate::new(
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

fn academic_groups(schedule: &DaySchedule) -> Vec<usize> {
    let mut groups = Vec::new();
    let mut count = 0;

    for block in schedule.blocks() {
        if block.is_academic() {
            count += 1;
        } else if count > 0 {
            groups.push(count);
            count = 0;
        }
    }

    if count > 0 {
        groups.push(count);
    }

    groups
}

fn pauses(schedule: &DaySchedule) -> Vec<Block> {
    schedule
        .blocks()
        .iter()
        .copied()
        .filter(|block| matches!(block.kind(), BlockKind::Break | BlockKind::EatingBreak))
        .collect()
}

#[test]
fn reproduce_la_jornada_de_ulsa() {
    let expected = DaySchedule::new(vec![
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

    assert_eq!(ulsa().build().unwrap(), expected);
}

#[test]
fn cubre_la_jornada_sin_bloques_vacios() {
    let schedule = ulsa().build().unwrap();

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
    let schedule = ulsa().build().unwrap();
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
    let template = DayTemplate::new(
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

    let schedule = template.build().unwrap();
    let last = schedule.blocks().last().unwrap();

    assert_eq!(last.kind(), BlockKind::Unavailable);
    assert_eq!(last.start(), at(16, 40));
    assert_eq!(last.end(), at(17, 0));
}

#[test]
fn periodo_corto_coloca_todas_las_pausas() {
    let template = DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(5),
        2,
        vec![
            pause(BlockKind::Break, 20),
            pause(BlockKind::EatingBreak, 80),
            pause(BlockKind::Break, 20),
        ],
    )
    .unwrap();

    let schedule = template.build().unwrap();
    let pauses = pauses(&schedule);
    let lunch = schedule
        .blocks()
        .iter()
        .find(|block| block.kind() == BlockKind::EatingBreak)
        .unwrap();

    assert_eq!(pauses.len(), 3);
    assert!(schedule.academic_blocks().count() > 8);
    assert_eq!(lunch.start(), at(11, 0));
    assert_eq!(lunch.duration(), DTimeSpan::from_minutes(80));
    assert!(
        schedule
            .blocks()
            .iter()
            .all(|block| block.kind() != BlockKind::Unavailable)
    );
}

#[test]
fn el_almuerzo_puede_partir_un_grupo() {
    let template = DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        3,
        vec![
            pause(BlockKind::Break, 20),
            pause(BlockKind::EatingBreak, 80),
            pause(BlockKind::Break, 20),
        ],
    )
    .unwrap();

    let schedule = template.build().unwrap();
    let lunch = schedule
        .blocks()
        .iter()
        .find(|block| block.kind() == BlockKind::EatingBreak)
        .unwrap();

    assert_eq!(lunch.start(), at(11, 40));
    assert_eq!(pauses(&schedule).len(), 3);
}

#[test]
fn prefiere_completar_el_grupo_antes_del_almuerzo() {
    let template = DayTemplate::new(
        at(8, 10),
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

    let schedule = template.build().unwrap();
    let lunch = schedule
        .blocks()
        .iter()
        .find(|block| block.kind() == BlockKind::EatingBreak)
        .unwrap();

    assert_eq!(lunch.start(), at(11, 50));
    assert_eq!(academic_groups(&schedule), vec![2, 2, 2, 2]);
}

#[test]
fn no_inserta_pausas_consecutivas() {
    let lunch_window = PauseStartWindow::new(at(10, 50), at(12, 0)).unwrap();
    let template = DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        3,
        vec![
            pause(BlockKind::Break, 20),
            PauseRule::with_start_window(
                BlockKind::EatingBreak,
                DTimeSpan::from_minutes(80),
                Some(lunch_window),
            )
            .unwrap(),
        ],
    )
    .unwrap()
    .with_lunch_policy(LunchPolicy::Optional);

    let schedule = template.build().unwrap();
    let lunch = schedule
        .blocks()
        .iter()
        .find(|block| block.kind() == BlockKind::EatingBreak)
        .unwrap();

    assert_eq!(lunch.start(), at(11, 40));
}

#[test]
fn ventana_de_almuerzo_es_inclusiva() {
    let template = DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(300),
        1,
        vec![pause(BlockKind::EatingBreak, 80)],
    )
    .unwrap();

    let schedule = template.build().unwrap();
    let lunch = schedule
        .blocks()
        .iter()
        .find(|block| block.kind() == BlockKind::EatingBreak)
        .unwrap();

    assert_eq!(lunch.start(), at(13, 0));
}

#[test]
fn pausas_sin_ventana_se_insertan_por_grupo() {
    let template = DayTemplate::new(
        at(8, 0),
        at(10, 0),
        DTimeSpan::from_minutes(50),
        1,
        vec![pause(BlockKind::Break, 20)],
    )
    .unwrap()
    .with_lunch_policy(LunchPolicy::Optional);

    let schedule = template.build().unwrap();

    assert_eq!(schedule.blocks().len(), 3);
    assert_eq!(schedule.blocks()[1].kind(), BlockKind::Break);
    assert_eq!(
        schedule
            .academic_blocks()
            .map(Block::duration)
            .collect::<Vec<_>>(),
        vec![DTimeSpan::from_minutes(50); 2]
    );
}

#[test]
fn genera_lo_mismo_en_cada_construccion() {
    assert_eq!(ulsa().build().unwrap(), ulsa().build().unwrap());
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
    assert_eq!(template.lunch_policy(), LunchPolicy::Always);
}

#[test]
fn rechaza_periodo_cero() {
    assert_eq!(
        DayTemplate::new(at(8, 0), at(16, 40), DTimeSpan::zero(), 2, vec![]),
        Err(TemplateError::ZeroPeriod)
    );
}

#[test]
fn rechaza_grupo_vacio() {
    assert_eq!(
        DayTemplate::new(at(8, 0), at(16, 40), DTimeSpan::from_minutes(50), 0, vec![]),
        Err(TemplateError::ZeroGroupSize)
    );
}

#[test]
fn rechaza_periodo_mayor_que_la_jornada() {
    assert_eq!(
        DayTemplate::new(at(8, 0), at(9, 0), DTimeSpan::from_minutes(90), 2, vec![]),
        Err(TemplateError::PeriodExceedsDay {
            period: DTimeSpan::from_minutes(90),
            span: DTimeSpan::from_minutes(60),
        })
    );
}

#[test]
fn exige_almuerzo_si_la_politica_es_always() {
    let template =
        DayTemplate::new(at(8, 0), at(12, 0), DTimeSpan::from_minutes(50), 2, vec![]).unwrap();

    assert_eq!(template.build(), Err(TemplateError::MissingLunch));
}

#[test]
fn la_politica_de_seis_horas_incluye_el_limite() {
    let exact = DayTemplate::new(at(8, 0), at(14, 0), DTimeSpan::from_minutes(50), 2, vec![])
        .unwrap()
        .with_lunch_policy(LunchPolicy::RequiredIfAtLeast(DTimeSpan::from_hours(6)));

    assert_eq!(exact.build(), Err(TemplateError::MissingLunch));

    let shorter = DayTemplate::new(at(8, 0), at(13, 59), DTimeSpan::from_minutes(50), 2, vec![])
        .unwrap()
        .with_lunch_policy(LunchPolicy::RequiredIfAtLeast(DTimeSpan::from_hours(6)));

    assert!(shorter.build().is_ok());
}

#[test]
fn permite_sin_almuerzo_si_la_jornada_es_corta() {
    let template = DayTemplate::new(at(8, 0), at(12, 0), DTimeSpan::from_minutes(50), 2, vec![])
        .unwrap()
        .with_lunch_policy(LunchPolicy::RequiredIfAtLeast(DTimeSpan::from_hours(6)));

    assert!(template.build().is_ok());
}

#[test]
fn exige_almuerzo_si_la_jornada_supera_el_minimo() {
    let template = DayTemplate::new(at(8, 0), at(16, 0), DTimeSpan::from_minutes(50), 2, vec![])
        .unwrap()
        .with_lunch_policy(LunchPolicy::RequiredIfAtLeast(DTimeSpan::from_hours(6)));

    assert_eq!(template.build(), Err(TemplateError::MissingLunch));
}

#[test]
fn rechaza_multiples_almuerzos() {
    let template = DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        2,
        vec![
            pause(BlockKind::EatingBreak, 80),
            pause(BlockKind::EatingBreak, 80),
        ],
    )
    .unwrap();

    assert_eq!(template.build(), Err(TemplateError::MultipleLunchPauses));
}

#[test]
fn rechaza_pausa_que_no_cabe() {
    let template = DayTemplate::new(
        at(8, 0),
        at(8, 30),
        DTimeSpan::from_minutes(10),
        2,
        vec![pause(BlockKind::Break, 20)],
    )
    .unwrap()
    .with_lunch_policy(LunchPolicy::Optional);

    assert!(matches!(
        template.build(),
        Err(TemplateError::PauseDoesNotFit { .. })
    ));
}

#[test]
fn rechaza_ventana_de_almuerzo_inalcanzable() {
    let template = DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(320),
        2,
        vec![pause(BlockKind::EatingBreak, 80)],
    )
    .unwrap();

    assert!(matches!(
        template.build(),
        Err(TemplateError::PauseWindowMissed { .. })
    ));
}

#[test]
fn muestra_errores_del_template() {
    assert_eq!(
        TemplateError::ZeroGroupSize.to_string(),
        "un grupo debe tener al menos un período académico"
    );
    assert_eq!(
        TemplateError::InvalidPauseKind.to_string(),
        "una pausa solo puede ser un descanso o un almuerzo"
    );
    assert_eq!(
        TemplateError::MissingLunch.to_string(),
        "la jornada requiere un almuerzo"
    );
    assert_eq!(
        TemplateError::PauseWindowMissed {
            kind: BlockKind::EatingBreak,
            earliest: at(11, 0),
            latest: at(13, 0),
        }
        .to_string(),
        "la pausa EatingBreak debe iniciar entre 11:00 y 13:00"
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
