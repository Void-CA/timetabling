use crate::temporal::time::{DTime, DTimeSpan};

use super::{Block, BlockKind, Schedule, ScheduleError};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

fn block(start: DTime, end: DTime, kind: BlockKind) -> Block {
    Block::new(start, end, kind).unwrap()
}

fn academic(start: DTime, end: DTime) -> Block {
    block(start, end, BlockKind::Academic)
}

fn jornada() -> Vec<Block> {
    vec![
        academic(at(8, 0), at(8, 50)),
        block(at(8, 50), at(9, 10), BlockKind::Break),
        academic(at(9, 10), at(10, 0)),
        block(at(10, 0), at(10, 20), BlockKind::Break),
        academic(at(10, 20), at(11, 10)),
        block(at(11, 10), at(11, 30), BlockKind::Break),
        academic(at(11, 30), at(12, 20)),
        block(at(12, 20), at(13, 40), BlockKind::EatingBreak),
        academic(at(13, 40), at(14, 30)),
        block(at(14, 30), at(14, 50), BlockKind::Break),
        academic(at(14, 50), at(15, 40)),
        block(at(15, 40), at(16, 0), BlockKind::Break),
        academic(at(16, 0), at(16, 50)),
        block(at(16, 50), at(17, 0), BlockKind::Unavailable),
    ]
}

#[test]
fn rechaza_horario_vacio() {
    assert_eq!(Schedule::new(Vec::new()), Err(ScheduleError::EmptySchedule));
}

#[test]
fn rechaza_bloque_de_duracion_cero() {
    assert_eq!(
        Block::new(at(8, 0), at(8, 0), BlockKind::Academic),
        Err(ScheduleError::EmptyBlock)
    );
}

#[test]
fn guarda_limites_y_tipo() {
    let bloque = Block::new(at(8, 0), at(8, 50), BlockKind::Academic).unwrap();

    assert_eq!(bloque.start(), at(8, 0));
    assert_eq!(bloque.end(), at(8, 50));
    assert_eq!(bloque.duration(), DTimeSpan::from_minutes(50));
    assert_eq!(bloque.kind(), BlockKind::Academic);
    assert!(bloque.is_academic());
}

#[test]
fn calcula_duracion_cruzando_medianoche() {
    let bloque = Block::new(at(23, 30), at(1, 0), BlockKind::Academic).unwrap();

    assert_eq!(bloque.duration(), DTimeSpan::from_minutes(90));
}

#[test]
fn ordena_bloques_por_hora_de_inicio() {
    let mut bloques = [
        Block::new(at(10, 0), at(10, 50), BlockKind::Academic).unwrap(),
        Block::new(at(8, 0), at(8, 10), BlockKind::Break).unwrap(),
        Block::new(at(9, 0), at(9, 50), BlockKind::Academic).unwrap(),
    ];

    bloques.sort();

    assert_eq!(bloques[0].start(), at(8, 0));
    assert_eq!(bloques[2].start(), at(10, 0));
}

#[test]
fn rechaza_solapamiento() {
    let blocks = vec![
        academic(at(8, 0), at(8, 50)),
        academic(at(8, 30), at(9, 20)),
    ];

    assert_eq!(
        Schedule::new(blocks),
        Err(ScheduleError::Overlapping {
            previous: 0,
            next: 1,
        })
    );
}

#[test]
fn rechaza_horario_mayor_a_un_dia() {
    let blocks = vec![
        academic(at(8, 0), at(8, 50)),
        academic(at(8, 50), at(9, 40)),
        academic(at(8, 0), at(9, 40)),
    ];

    assert!(matches!(
        Schedule::new(blocks),
        Err(ScheduleError::ExceedsDay { .. })
    ));
}

#[test]
fn acepta_bloques_contiguos() {
    let schedule = Schedule::new(vec![
        academic(at(8, 0), at(8, 50)),
        block(at(8, 50), at(9, 0), BlockKind::Break),
        academic(at(9, 0), at(9, 50)),
    ])
    .unwrap();

    assert_eq!(schedule.blocks().len(), 3);
}

#[test]
fn acepta_huecos_sin_capacidad() {
    let schedule = Schedule::new(vec![
        academic(at(8, 0), at(8, 50)),
        academic(at(10, 0), at(10, 50)),
    ])
    .unwrap();

    assert_eq!(schedule.total_span(), DTimeSpan::from_minutes(170));
}

#[test]
fn suma_solo_la_capacidad_academica() {
    let schedule = Schedule::new(jornada()).unwrap();

    assert_eq!(schedule.academic_capacity(), DTimeSpan::from_minutes(350));
    assert_eq!(schedule.academic_blocks().count(), 7);
}

#[test]
fn calcula_limites_y_extension_de_la_jornada() {
    let schedule = Schedule::new(jornada()).unwrap();

    assert_eq!(schedule.starts_at(), at(8, 0));
    assert_eq!(schedule.ends_at(), at(17, 0));
    assert_eq!(schedule.total_span(), DTimeSpan::from_hours(9));
}

#[test]
fn acepta_jornada_que_cruza_medianoche() {
    let schedule = Schedule::new(vec![
        academic(at(22, 0), at(2, 0)),
        block(at(2, 0), at(2, 30), BlockKind::Break),
        academic(at(2, 30), at(5, 30)),
    ])
    .unwrap();

    assert_eq!(schedule.starts_at(), at(22, 0));
    assert_eq!(schedule.ends_at(), at(5, 30));
    assert_eq!(schedule.total_span(), DTimeSpan::from_minutes(450));
    assert_eq!(schedule.academic_capacity(), DTimeSpan::from_minutes(420));
}

#[test]
fn interpreta_salto_largo_como_siguiente_dia() {
    let schedule = Schedule::new(vec![
        academic(at(10, 0), at(10, 50)),
        academic(at(8, 0), at(8, 50)),
    ])
    .unwrap();

    assert_eq!(schedule.total_span(), DTimeSpan::from_minutes(22 * 60 + 50));
}

#[test]
fn itera_y_accede_por_indice() {
    let schedule = Schedule::new(jornada()).unwrap();

    assert_eq!(schedule[0].start(), at(8, 0));

    let starts: Vec<DTime> = (&schedule).into_iter().map(Block::start).collect();

    assert_eq!(starts.len(), schedule.blocks().len());
    assert_eq!(starts[1], at(8, 50));
}

#[test]
fn muestra_bloques_y_errores() {
    let bloque = block(at(8, 0), at(8, 50), BlockKind::Academic);

    assert_eq!(bloque.to_string(), "08:00 -> 08:50 (Academic)");
    assert_eq!(BlockKind::Unavailable.to_string(), "Unavailable");
    assert_eq!(BlockKind::EatingBreak.to_string(), "EatingBreak");
    assert_eq!(
        ScheduleError::EmptyBlock.to_string(),
        "un bloque no puede tener duración cero"
    );
    assert_eq!(
        ScheduleError::EmptySchedule.to_string(),
        "un horario no puede estar vacío"
    );
    assert_eq!(
        ScheduleError::Overlapping {
            previous: 0,
            next: 1,
        }
        .to_string(),
        "el bloque 1 se solapa con el bloque 0"
    );
}
