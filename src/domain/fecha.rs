use chrono::{Datelike, Local, NaiveDate};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FechaLocal(pub NaiveDate);

impl FechaLocal {
    /// Valida estrictamente el formato DD/MM/AAAA (exactamente 10 caracteres).
    pub fn parse_dd_mm_aaaa(raw: &str) -> AppResult<Self> {
        let trimmed = raw.trim();
        if trimmed.len() != 10 {
            return Err(AppError::Validacion(format!(
                "La fecha '{}' debe tener formato estricto DD/MM/AAAA (ejemplo: 19/12/2026).",
                trimmed
            )));
        }

        let bytes = trimmed.as_bytes();
        if bytes[2] != b'/' || bytes[5] != b'/' {
            return Err(AppError::Validacion(format!(
                "La fecha '{}' debe usar barras en formato DD/MM/AAAA.",
                trimmed
            )));
        }

        let date = NaiveDate::parse_from_str(trimmed, "%d/%m/%Y").map_err(|_| {
            AppError::Validacion(format!(
                "La fecha '{}' no es una fecha calendario válida en formato DD/MM/AAAA.",
                trimmed
            ))
        })?;

        if date.format("%d/%m/%Y").to_string() != trimmed {
            return Err(AppError::Validacion(format!(
                "La fecha '{}' debe incluir ceros a la izquierda (DD/MM/AAAA).",
                trimmed
            )));
        }

        Ok(Self(date))
    }

    pub fn from_iso(iso: &str) -> AppResult<Self> {
        let date = NaiveDate::parse_from_str(iso.trim(), "%Y-%m-%d").map_err(|_| {
            AppError::Validacion(format!("Fecha interna inválida almacenada: '{}'.", iso))
        })?;
        Ok(Self(date))
    }

    pub fn to_dd_mm_aaaa(self) -> String {
        self.0.format("%d/%m/%Y").to_string()
    }

    pub fn to_iso(self) -> String {
        self.0.format("%Y-%m-%d").to_string()
    }

    pub fn to_mm_aaaa(self) -> String {
        self.0.format("%m/%Y").to_string()
    }

    pub fn hoy() -> Self {
        Self(Local::now().date_naive())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MesAnio {
    pub mes: u32,
    pub anio: i32,
}

impl MesAnio {
    /// Valida estrictamente el formato MM/AAAA (ej. 12/2026).
    pub fn parse_mm_aaaa(raw: &str) -> AppResult<Self> {
        let trimmed = raw.trim();
        if trimmed.len() != 7 || trimmed.as_bytes()[2] != b'/' {
            return Err(AppError::Validacion(format!(
                "El mes y año '{}' debe tener formato estricto MM/AAAA (ejemplo: 12/2026).",
                trimmed
            )));
        }

        let mes: u32 = trimmed[0..2].parse().map_err(|_| {
            AppError::Validacion(format!(
                "Mes inválido en '{}'. Debe ser un número de 01 a 12.",
                trimmed
            ))
        })?;
        let anio: i32 = trimmed[3..7].parse().map_err(|_| {
            AppError::Validacion(format!(
                "Año inválido en '{}'. Debe tener 4 dígitos.",
                trimmed
            ))
        })?;

        if !(1..=12).contains(&mes) || !(2000..=2100).contains(&anio) {
            return Err(AppError::Validacion(format!(
                "Mes y año fuera de rango en '{}'. Usa MM/AAAA válido.",
                trimmed
            )));
        }

        Ok(Self { mes, anio })
    }

    pub fn to_mm_aaaa(self) -> String {
        format!("{:02}/{:04}", self.mes, self.anio)
    }

    pub fn actual() -> Self {
        let hoy = Local::now().date_naive();
        Self {
            mes: hoy.month(),
            anio: hoy.year(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fecha_valida_dd_mm_aaaa() {
        let f = FechaLocal::parse_dd_mm_aaaa("05/03/2026").unwrap();
        assert_eq!(f.to_iso(), "2026-03-05");
        assert_eq!(f.to_dd_mm_aaaa(), "05/03/2026");
        assert_eq!(f.to_mm_aaaa(), "03/2026");
    }

    #[test]
    fn fecha_rechaza_formatos_incorrectos() {
        assert!(FechaLocal::parse_dd_mm_aaaa("2026-03-05").is_err());
        assert!(FechaLocal::parse_dd_mm_aaaa("5/3/2026").is_err());
        assert!(FechaLocal::parse_dd_mm_aaaa("31/02/2026").is_err());
        assert!(FechaLocal::parse_dd_mm_aaaa("19-12-2026").is_err());
    }

    #[test]
    fn mes_anio_valido_e_invalido() {
        assert_eq!(
            MesAnio::parse_mm_aaaa("09/2026").unwrap().to_mm_aaaa(),
            "09/2026"
        );
        assert!(MesAnio::parse_mm_aaaa("13/2026").is_err());
        assert!(MesAnio::parse_mm_aaaa("9/2026").is_err());
        assert!(MesAnio::parse_mm_aaaa("19/09/2026").is_err());
    }
}
