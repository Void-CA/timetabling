use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Tipo de espacio físico del catálogo institucional.
///
/// Cada espacio tiene un único tipo y cada materia/grupo requiere un único
/// tipo; la compatibilidad de espacio es igualdad de tipo.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum SpaceKind {
    #[default]
    Aula,
    TallerElectromecanica,
    SalonComputo,
    LaboratorioRobotica,
    LaboratorioElectronica,
    TallerDibujo,
}

impl SpaceKind {
    pub const ALL: [Self; 6] = [
        Self::Aula,
        Self::TallerElectromecanica,
        Self::SalonComputo,
        Self::LaboratorioRobotica,
        Self::LaboratorioElectronica,
        Self::TallerDibujo,
    ];

    /// Identificador estable usado en JSON, importaciones y documentación.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Aula => "aula",
            Self::TallerElectromecanica => "taller-electromecanica",
            Self::SalonComputo => "salon-computo",
            Self::LaboratorioRobotica => "laboratorio-robotica",
            Self::LaboratorioElectronica => "laboratorio-electronica",
            Self::TallerDibujo => "taller-dibujo",
        }
    }

    /// Etiqueta visible para personas.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Aula => "Aula",
            Self::TallerElectromecanica => "Taller de Electromecánica",
            Self::SalonComputo => "Salón de Cómputo",
            Self::LaboratorioRobotica => "Laboratorio de Robótica",
            Self::LaboratorioElectronica => "Laboratorio de Electrónica",
            Self::TallerDibujo => "Taller de Dibujo",
        }
    }

    /// Acepta etiquetas en español, slugs y variantes sin acentos.
    pub fn parse(value: &str) -> Result<Self, InvalidSpaceKind> {
        match normalize(value).as_str() {
            "aula" => Ok(Self::Aula),
            "taller electromecanica"
            | "taller electromecanico"
            | "taller de electromecanica"
            | "taller de electromecanico"
            | "electromecanica"
            | "electromecanico" => Ok(Self::TallerElectromecanica),
            "salon computo"
            | "salon de computo"
            | "salon computacion"
            | "salon de computacion"
            | "computo"
            | "computacion"
            | "laboratorio computo"
            | "laboratorio de computo"
            | "laboratorio computacion"
            | "laboratorio de computacion"
            | "lab de computo" => Ok(Self::SalonComputo),
            "laboratorio robotica"
            | "laboratorio de robotica"
            | "lab de robotica"
            | "robotica" => Ok(Self::LaboratorioRobotica),
            "laboratorio electronica"
            | "laboratorio de electronica"
            | "lab de electronica"
            | "electronica" => Ok(Self::LaboratorioElectronica),
            "taller dibujo" | "taller de dibujo" | "dibujo" => Ok(Self::TallerDibujo),
            _ => Err(InvalidSpaceKind {
                value: value.to_string(),
            }),
        }
    }

    pub fn allowed_labels() -> String {
        Self::ALL
            .iter()
            .map(|kind| kind.label())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

impl fmt::Display for SpaceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl FromStr for SpaceKind {
    type Err = InvalidSpaceKind;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidSpaceKind {
    pub value: String,
}

impl fmt::Display for InvalidSpaceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "tipo de espacio inválido: '{}' (permitidos: {})",
            self.value,
            SpaceKind::allowed_labels()
        )
    }
}

impl std::error::Error for InvalidSpaceKind {}

fn normalize(value: &str) -> String {
    let lower = strip_accents(value.trim()).to_lowercase();
    let mut out = String::new();
    let mut pending_space = false;
    for ch in lower.chars() {
        if ch.is_alphanumeric() {
            if pending_space && !out.is_empty() {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        } else {
            pending_space = true;
        }
    }
    out
}

fn strip_accents(value: &str) -> String {
    value
        .chars()
        .map(|ch| match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'A',
            'É' | 'È' | 'Ë' | 'Ê' => 'E',
            'Í' | 'Ì' | 'Ï' | 'Î' => 'I',
            'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'O',
            'Ú' | 'Ù' | 'Ü' | 'Û' => 'U',
            'Ñ' => 'N',
            'Ç' => 'C',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializa_slugs_y_etiquetas_del_enum() {
        assert_eq!(SpaceKind::Aula.slug(), "aula");
        assert_eq!(SpaceKind::TallerElectromecanica.slug(), "taller-electromecanica");
        assert_eq!(SpaceKind::SalonComputo.slug(), "salon-computo");
        assert_eq!(SpaceKind::LaboratorioRobotica.slug(), "laboratorio-robotica");
        assert_eq!(SpaceKind::LaboratorioElectronica.slug(), "laboratorio-electronica");
        assert_eq!(SpaceKind::TallerDibujo.slug(), "taller-dibujo");

        for kind in SpaceKind::ALL {
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(json, format!("\"{}\"", kind.slug()));
            assert_eq!(serde_json::from_str::<SpaceKind>(&json).unwrap(), kind);
            assert_eq!(SpaceKind::parse(kind.label()).unwrap(), kind);
            assert_eq!(SpaceKind::parse(kind.slug()).unwrap(), kind);
        }
        assert_eq!(SpaceKind::default(), SpaceKind::Aula);
    }

    #[test]
    fn rechaza_tipos_desconocidos() {
        let error = SpaceKind::parse("laboratorio de magia").unwrap_err();
        let message = error.to_string();
        assert!(message.contains("tipo de espacio inválido"));
        assert!(message.contains("Salón de Cómputo"));
    }
}
