use super::{PauseRule, PauseStartWindow, break_pause};
use crate::temporal::{BlockKind, DTime, DTimeSpan, TemplateError};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

fn pause(kind: BlockKind, minutes: u32) -> PauseRule {
    PauseRule::new(kind, DTimeSpan::from_minutes(minutes)).unwrap()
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
fn rechaza_ventana_invertida() {
    assert_eq!(
        PauseStartWindow::new(at(13, 0), at(11, 0)),
        Err(TemplateError::InvalidPauseWindow {
            earliest: at(13, 0),
            latest: at(11, 0),
        })
    );
}

#[test]
fn el_almuerzo_usa_la_ventana_por_defecto() {
    let lunch = pause(BlockKind::EatingBreak, 80);
    let window = lunch.window().unwrap();

    assert_eq!(window.earliest(), at(11, 0));
    assert_eq!(window.latest(), at(13, 0));
    assert!(window.contains(at(11, 0)));
    assert!(window.contains(at(13, 0)));
}

#[test]
fn un_break_no_tiene_ventana_por_defecto() {
    assert!(break_pause(20).window().is_none());
}

#[test]
fn muestra_pausas() {
    assert_eq!(break_pause(20).to_string(), "Break 00:20:00");
    assert_eq!(
        pause(BlockKind::EatingBreak, 80).to_string(),
        "EatingBreak 01:20:00"
    );
}
