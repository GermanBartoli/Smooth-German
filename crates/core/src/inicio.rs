//! Distribución local de accesos. No depende del programa que creó el menú original.
use serde::Deserialize;

#[derive(Default, Deserialize)]
pub struct Inicio {
    pub ancho: u16,
    pub alto: u16,
    pub accesos: Vec<Acceso>,
}

#[derive(Deserialize)]
pub struct Acceso {
    pub nombre: String,
    #[serde(default)]
    pub destino: String,
    #[serde(default)]
    pub icono: String,
    #[serde(default)]
    pub hijos: Vec<Acceso>,
    #[serde(default)]
    pub x: u16,
    #[serde(default)]
    pub y: u16,
}

impl Acceso {
    pub fn imagen(&self) -> &str {
        if self.icono.is_empty() {
            &self.destino
        } else {
            &self.icono
        }
    }
}

impl Inicio {
    pub fn valido(&self) -> bool {
        self.ancho >= 320
            && self.alto >= 240
            && !self.accesos.is_empty()
            && self.accesos.iter().all(|a| a.x < self.ancho && a.y < self.alto && if a.hijos.is_empty() { !a.destino.is_empty() } else { a.hijos.iter().all(|h| !h.destino.is_empty()) })
    }

    /// La misma escala para los dos ejes evita deformar la cuadrícula.
    pub fn escala(&self, ancho: f32, alto: f32) -> f32 {
        (ancho / self.ancho as f32).min(alto / self.alto as f32).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn conserva_los_huecos_y_los_hijos_con_nombres_repetidos() {
        let inicio: Inicio = serde_json::from_str(
            r#"{"ancho":1356,"alto":1008,"accesos":[
            {"nombre":"Grupo","x":98,"y":94,"hijos":[{"nombre":"Perfil","destino":"uno"},{"nombre":"Perfil","destino":"dos"}]},
            {"nombre":"Calculadora","x":410,"y":198,"destino":"calculadora"}
        ]}"#,
        )
        .unwrap();
        assert!(inicio.valido());
        assert_eq!(inicio.accesos[0].hijos[1].imagen(), "dos");
        assert_eq!(inicio.accesos[1].x, 410);
        assert_eq!(inicio.escala(1920.0, 1008.0), 1.0);
        assert_eq!(inicio.escala(678.0, 768.0), 0.5);
        assert!(!Inicio::default().valido());
    }
}
