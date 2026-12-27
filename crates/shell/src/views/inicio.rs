//! Inicio local con accesos en sus posiciones originales, sin depender de la aplicación de origen.
use crate::state::*;
use crate::ui::*;
use smooth_core::config::Edge;
use smooth_core::i18n::tr;
use smooth_core::inicio::{Acceso, Inicio};
use smooth_core::{rect, Rect};

pub fn cargar() -> Option<Inicio> {
    let ruta = crate::app::file("inicio.json");
    let datos = smooth_core::store::read(&ruta)?;
    serde_json::from_str::<Inicio>(&datos).ok().filter(Inicio::valido)
}

pub fn activo(st: &State) -> Option<&Inicio> {
    st.inicio.as_ref().filter(|_| st.vista_inicio != VistaInicio::Lista && st.draft(Field::Search).trim().is_empty())
}

pub fn panel(st: &State, ctx: Ctx) -> Option<Rect> {
    let inicio = activo(st)?;
    let escala = inicio.escala(ctx.w - 24.0, ctx.h - 72.0);
    let (ancho, alto) = (inicio.ancho as f32 * escala, inicio.alto as f32 * escala);
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - 60.0 - alto } else { 60.0 };
    Some(rect(((ctx.w - ancho) / 2.0).round(), y, ancho, alto))
}

pub fn accion(a: &Acceso) -> Act {
    match a.destino.as_str() {
        "inicio:windows" => Act::InicioWindows,
        d if d.starts_with("https://") || d.starts_with("shell:") || d.starts_with("ms-settings:") => Act::Url(d.to_string()),
        _ => Act::Launch(a.destino.clone()),
    }
}

fn acceso(ui: &mut Ui, a: &Acceso, indice: usize, x: f32, y: f32, k: f32) {
    let zona = rect(x - 50.0 * k, y - 41.0 * k, 100.0 * k, 98.0 * k);
    if a.hijos.is_empty() {
        let s = ui.spot(zona, &a.nombre, 12.0 * k, accion(a));
        s.tip = Some(a.nombre.clone());
        if matches!(s.act, Act::Launch(_)) {
            s.alt = Act::Open(What::Menu(Menu::StartApp(a.destino.clone())));
        }
        ui.picture(&IconRef::App(a.imagen().into()), rect(x - 16.0 * k, y - 16.0 * k, 32.0 * k, 32.0 * k));
        ui.center(&a.nombre, rect(x - 46.0 * k, y + 33.0 * k, 92.0 * k, 20.0 * k), 12.0 * k, 500, ui.c.text);
    } else {
        ui.spot(zona, &a.nombre, 12.0 * k, Act::CambiarInicio(VistaInicio::Carpeta(indice))).tip = Some(a.nombre.clone());
        for (j, hijo) in a.hijos.iter().take(9).enumerate() {
            let izq = x + ((j % 3) as f32 * 32.0 - 43.0) * k;
            let arriba = y + ((j / 3) as f32 * 32.0 - 41.0) * k;
            ui.picture(&IconRef::App(hijo.imagen().into()), rect(izq, arriba, 22.0 * k, 22.0 * k));
        }
    }
}

pub fn dibujar(ui: &mut Ui, inicio: &Inicio) {
    let area = ui.p.area();
    let k = inicio.escala(area.w, area.h);
    if ui.c.dark {
        ui.p.fill(area, 24.0, smooth_core::color::Color::BLACK);
        if let Some(fondo) = ui.st.icon("inicio-fondo:") {
            ui.p.image(&fondo, area, 24.0, 1.0);
        }
    }
    let x = 23.0 * k;
    let lado = 38.0 * k;
    let volver = Act::CambiarInicio(VistaInicio::Accesos);
    let lista = Act::CambiarInicio(VistaInicio::Lista);
    let y = area.h;
    for (pos, gl, nombre, act) in [
        (30.0 * k, g::APPS, tr("Pinned"), volver.clone()),
        (76.0 * k, '\u{E8FD}', tr("All apps"), lista.clone()),
        (y - 115.0 * k, g::PERSON, tr("Account settings"), Act::Url("ms-settings:yourinfo".into())),
        (y - 69.0 * k, g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
        (y - 23.0 * k, g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
    ] {
        ui.icon_button(rect(x - lado / 2.0, pos - lado / 2.0, lado, lado), gl, nombre, act).tip = Some(nombre.into());
    }
    ui.p.fill(rect(0.0, 18.0 * k, 4.0 * k, 23.0 * k), 2.0, ui.c.text);
    if let VistaInicio::Carpeta(i) = ui.st.vista_inicio {
        if let Some(grupo) = inicio.accesos.get(i) {
            let ancho = 504.0 * k;
            let alto = (106.0 + grupo.hijos.len().div_ceil(4) as f32 * 112.0) * k;
            let caja = area.center(ancho, alto);
            ui.card(caja);
            ui.icon_button(rect(caja.x + 16.0, caja.y + 12.0, 34.0, 34.0), g::BACK, tr("Back"), volver);
            ui.center(&grupo.nombre, rect(caja.x, caja.y + 16.0, ancho, 26.0), 16.0, 600, ui.c.text);
            for (j, hijo) in grupo.hijos.iter().enumerate() {
                acceso(ui, hijo, j, caja.x + (84.0 + (j % 4) as f32 * 112.0) * k, caja.y + (112.0 + (j / 4) as f32 * 112.0) * k, k);
            }
            return;
        }
    }
    for (i, a) in inicio.accesos.iter().enumerate() {
        acceso(ui, a, i, a.x as f32 * k, a.y as f32 * k, k);
    }
    let centro = area.cx() + 11.0 * k;
    ui.p.circle(centro, y - 16.0 * k, 4.5 * k, ui.c.text);
    ui.p.circle(centro + 28.0 * k, y - 16.0 * k, 3.0 * k, ui.c.faint);
    ui.icon_button(rect(centro + 40.0 * k, y - 31.0 * k, 28.0 * k, 28.0 * k), g::RIGHT, tr("All apps"), lista.clone());
    ui.spot(rect(centro + 14.0 * k, y - 30.0 * k, 26.0 * k, 28.0 * k), tr("All apps"), 10.0, lista);
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn inicio_centrado_sobre_la_barra_y_busqueda_original() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "es", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 8, monitor: 1, w: 1920.0, h: 1080.0 };
        assert_eq!(panel(&st, ctx), None);
        st.inicio = Some(serde_json::from_str(r#"{"ancho":1356,"alto":1008,"accesos":[{"nombre":"Ejemplo","x":98,"y":94,"destino":"calculadora"}]}"#).unwrap());
        assert_eq!(panel(&st, ctx), Some(rect(282.0, 12.0, 1356.0, 1008.0)));
        let chico = panel(&st, Ctx { w: 1280.0, h: 720.0, ..ctx }).unwrap();
        assert!(chico.x >= 0.0 && chico.y >= 0.0 && chico.right() <= 1280.0 && chico.bottom() <= 720.0);
        st.vista_inicio = VistaInicio::Lista;
        assert_eq!(panel(&st, ctx), None);
        st.vista_inicio = VistaInicio::Accesos;
        st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("ejemplo"));
        assert_eq!(panel(&st, ctx), None);
        assert!(crate::search::results(&st, "ejemplo").iter().any(|h| h.title == "Ejemplo"));
    }
}
