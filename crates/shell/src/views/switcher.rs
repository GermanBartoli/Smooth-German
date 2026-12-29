//! Alt+Tab: live pictures of every window, numbered, filtered by typing.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 16.0;
const HEAD: f32 = 32.0;
const CABECERA: f32 = 48.0;
const PIE: f32 = 72.0;

/// Columns and tile size for `n` windows on this screen.
fn grid(n: usize, ctx: Ctx) -> (usize, f32, f32) {
    let n = n.max(1);
    let room = (ctx.w * 0.86 - 2.0 * PAD, ctx.h * 0.74 - 2.0 * PAD);
    let tile = |cols: usize| (room.0 / cols as f32).min(330.0).min((room.1 / n.div_ceil(cols) as f32 - HEAD) * 1.6);
    // Allow a small reduction in tile width to avoid an unnecessarily tall grid.
    // E.g. nine windows on a 1920x1080 screen fit 5+4 almost as large as 3+3+3.
    let most = (1..=n.min(9)).map(tile).fold(0.0, f32::max);
    let shape = |cols: usize| {
        let rows = n.div_ceil(cols);
        let w = tile(cols);
        let wide = cols as f32 * w / (rows as f32 * (w / 1.6 + HEAD));
        let empty = (cols * rows - n) as f32 / cols as f32;
        (wide / 2.6).ln().abs() + 0.75 * empty
    };
    let cols = (1..=n.min(9)).filter(|c| tile(*c) >= most * 0.95).min_by(|a, b| shape(*a).total_cmp(&shape(*b))).unwrap_or(1);
    let w = tile(cols);
    (cols, w, w / 1.6 + HEAD)
}

/// Column and row of the `i`th of `n` windows. A last row that is not full stands in the middle.
fn cell(i: usize, n: usize, cols: usize) -> (f32, f32) {
    let row = i / cols;
    let free = cols - (n - row * cols).min(cols);
    ((i % cols) as f32 + free as f32 / 2.0, row as f32)
}

fn espacio(st: &State, mut ctx: Ctx) -> (Ctx, f32) {
    if st.tareas.is_some() {
        let extra = CABECERA + PIE;
        ctx.h = ctx.h.min((ctx.h - extra - 40.0) / 0.74);
        (ctx, extra)
    } else {
        (ctx, if st.draft(Field::Filter).is_empty() { 0.0 } else { 40.0 })
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = st.switch.len();
    let (ctx, extra) = espacio(st, ctx);
    let (mut ancho, alto) = if n == 0 {
        (380.0, 130.0)
    } else {
        let (cols, w, h) = grid(n, ctx);
        ((cols as f32 * w + 2.0 * PAD).max(260.0), n.div_ceil(cols) as f32 * h + 2.0 * PAD)
    };
    if st.tareas.is_some() {
        ancho = ancho.max(654.0).min(ctx.w * 0.9);
    }
    (ancho, alto + extra)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    if let Some(tareas) = &st.tareas {
        let cabecera = a.cut_top(CABECERA);
        let pie = a.cut_bottom(PIE);
        // Las ventanas son los primeros controles para conservar el orden de las flechas.
        ventanas(ui, a);
        encabezado(ui, cabecera);
        fila_escritorios(ui, pie, tareas);
        return;
    }
    if !st.draft(Field::Filter).is_empty() {
        let mut f = a.cut_top(34.0);
        a.cut_top(6.0);
        ui.p.icon(g::SEARCH, f.cut_left(28.0), 14.0, c.dim);
        ui.edit(f, Field::Filter, "", 14.0);
    }
    ventanas(ui, a);
}

fn encabezado(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    a = a.cut_top(34.0).inset(4.0, 0.0);
    let cerrar = a.cut_right(34.0);
    ui.icon_button(cerrar, g::CLOSE, "Cerrar", Act::Close);
    a.cut_right(8.0);
    if a.w > 320.0 {
        ui.text("Vista de tareas", a.cut_left(165.0), 18.0, 600, c.text);
    }
    let mut filtro = a.cut_right(284.0);
    ui.p.fill(filtro, 15.0, c.card);
    ui.p.icon(g::SEARCH, filtro.cut_left(36.0), 14.0, c.dim);
    filtro.cut_right(12.0);
    ui.edit(filtro, Field::Filter, "Escribí para buscar una ventana", 13.0);
}

fn fila_escritorios(ui: &mut Ui, mut a: Rect, tareas: &VistaTareas) {
    let c = ui.c;
    a.cut_top(10.0);
    ui.p.fill(a.cut_top(1.0).inset(6.0, 0.0), 0.0, c.line);
    a.cut_top(15.0);
    a = a.inset(4.0, 2.0);
    let n = tareas.escritorios.len();
    let nuevo = a.cut_right(if a.w >= 440.0 { 164.0 } else { 44.0 });
    let boton = ui.button(nuevo, Some(g::ADD), if nuevo.w > 44.0 { "Nuevo escritorio" } else { "" }, Kind::Normal, Act::Escritorio(None));
    boton.label = "Nuevo escritorio".into();
    if tareas.foco == Some(n) {
        ui.out.ring = Some((nuevo, 14.0));
    }
    a.cut_right(12.0);
    if n == 0 {
        ui.text("Escritorios no disponibles", a, 13.0, 400, c.dim);
        return;
    }
    let capacidad = ((a.w - 72.0) / 132.0).floor().max(1.0) as usize;
    let visibles = if n as f32 * 132.0 <= a.w { n } else { capacidad.min(n) };
    let elegido = tareas.foco.filter(|i| *i < n).unwrap_or_else(|| tareas.actual());
    let desde = elegido.saturating_sub(visibles / 2).min(n - visibles);
    if visibles < n {
        let izq = a.cut_left(36.0);
        let der = a.cut_right(36.0);
        if desde > 0 {
            ui.icon_button(izq, g::LEFT, "Escritorios anteriores", Act::EnfocarEscritorio(desde - 1));
        }
        if desde + visibles < n {
            ui.icon_button(der, g::RIGHT, "Escritorios siguientes", Act::EnfocarEscritorio(desde + visibles));
        }
    }
    let ancho = (a.w / visibles as f32).min(194.0);
    for i in desde..desde + visibles {
        let e = &tareas.escritorios[i];
        let r = a.cut_left(ancho).inset(4.0, 0.0);
        let color = if e.activo { c.accent } else { c.dim };
        ui.p.fill(r, 14.0, if e.activo { c.accent.alpha(0.14) } else { c.card });
        if e.activo {
            ui.p.stroke(r, 14.0, 1.0, c.accent.alpha(0.55));
        }
        let mut texto = r.inset(10.0, 0.0);
        ui.p.icon(g::SCREEN, texto.cut_left(24.0), 16.0, color);
        texto.cut_left(6.0);
        ui.text(&e.nombre, texto, 13.0, 600, if e.activo { c.text } else { c.dim });
        let boton = ui.spot(r, &e.nombre, 14.0, tareas.accion(i));
        boton.role = Role::Radio(e.activo);
        boton.tip = Some(e.nombre.clone());
        if tareas.foco == Some(i) {
            ui.out.ring = Some((r, 14.0));
        }
    }
}

fn ventanas(ui: &mut Ui, a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.switch.is_empty() {
        return ui.empty(a, g::WINDOW, tr("No windows"), if st.draft(Field::Filter).is_empty() { "" } else { tr("Nothing matches") });
    }
    let (cols, w, h) = grid(st.switch.len(), espacio(st, ui.ctx).0);
    let left = a.cx() - cols as f32 * w / 2.0;
    let mut close = None;
    for (i, hwnd) in st.switch.iter().enumerate() {
        let Some(win) = st.wins.iter().find(|x| x.hwnd == *hwnd) else { continue };
        let id = st.owner.get(hwnd).cloned().unwrap_or_default();
        let (x, y) = cell(i, st.switch.len(), cols);
        let r = rect(left + x * w, a.y + y * h, w, h).inset(4.0, 4.0);
        let on = i == st.selected && st.tareas.as_ref().is_none_or(|t| t.foco.is_none());
        if on {
            ui.out.ring = Some((r, 16.0));
        }
        let s = ui.spot(r, &win.title, 16.0, Act::Window(*hwnd));
        s.role = Role::Radio(on);
        // Where pointing does not choose, it still has to show what a click would hit.
        s.glow = st.cfg.switcher.by_click.then_some(16.0);
        let mut t = rect(r.x + 10.0, r.y + 5.0, r.w - 14.0, 22.0);
        ui.picture(&IconRef::App(id.clone()), t.cut_left(18.0).center(17.0, 17.0));
        t.cut_left(7.0);
        if st.pointed == Some(*hwnd) {
            close = Some((t.cut_right(24.0).center(24.0, 24.0), format!("{} {}", tr("Close"), win.title), *hwnd));
        } else if i < 9 {
            ui.center(&(i + 1).to_string(), t.cut_right(18.0), 11.0, 600, c.faint);
        }
        ui.text(&win.title, t, 12.0, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        let shot = rect(r.x + 7.0, r.y + 30.0, r.w - 14.0, r.h - 37.0);
        ui.plate(shot, 11.0, c.card);
        if win.minimized {
            // The window manager keeps the last picture of it, which covers this. One that was never open has none.
            ui.picture(&IconRef::App(id), shot.center(48.0, 48.0));
        }
        ui.out.thumbs.push((*hwnd, shot));
    }
    // Behind all the others, which keep their numbers while the pointer goes from one to the next.
    if let Some((r, label, hwnd)) = close {
        ui.icon_button(r, g::CLOSE, &label, Act::CloseWindow(hwnd));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Draw the windows given as (window, app, minimized), and say which have a live picture.
    fn drawn(st: &mut State, windows: &[(isize, &str, bool)]) -> Vec<isize> {
        out(st, windows).thumbs.iter().map(|t| t.0).collect()
    }
    fn out(st: &mut State, windows: &[(isize, &str, bool)]) -> Out {
        use windows::Win32::System::WinRT::*;
        // The compositor wants one on its thread.
        let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
        for &(hwnd, id, minimized) in windows {
            st.wins.push(smooth_platform::wins::Win { hwnd, title: "Files".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized, monitor: 0 });
            st.owner.insert(hwnd, id.into());
            st.switch.push(hwnd);
        }
        let st = &*st;
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        let (w, h) = size(st, ctx);
        let mut out = Out::default();
        let gfx = smooth_compose::Gfx::new().unwrap();
        gfx.offscreen(w.ceil() as u32, h.ceil() as u32, 1.0, |p| {
            p.inner(rect(0.0, 0.0, w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                draw(&mut ui);
                out = ui.done();
            })
        })
        .unwrap();
        out
    }
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    #[test]
    fn minimized_windows_have_a_picture_too() {
        let mut st = state();
        st.selected = 1;
        let salida = out(&mut st, &[(1, "", false), (2, "", true)]);
        assert_eq!(salida.thumbs.iter().map(|t| t.0).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(salida.ring.unwrap().0, salida.spots[1].r);
        assert_eq!(salida.spots[1].role, Role::Radio(true));
        assert_eq!(salida.spots[0].role, Role::Radio(false));
        assert!(matches!(salida.spots[0].act, Act::Window(1)));
    }
    #[test]
    fn the_window_under_the_pointer_can_be_closed() {
        let mut st = state();
        st.pointed = Some(1);
        let is = out(&mut st, &[(1, "", false), (2, "", false)]).spots.into_iter().map(|s| s.act).collect::<Vec<_>>();
        assert!(matches!(is[..], [Act::Window(1), Act::Window(2), Act::CloseWindow(1)]), "the windows keep their places");
    }
    #[test]
    fn a_chosen_icon_is_shown_here_too() {
        let mut st = state();
        st.cfg.bar.icons.insert("a".into(), r"C:\a.png".into());
        drawn(&mut st, &[(1, "a", false), (2, "b", false)]);
        let mut asked: Vec<String> = st.wanted.borrow_mut().drain().collect();
        asked.sort();
        assert_eq!(asked, [r"C:\a.png", "a", "b"], "its own one as well, until the chosen one is there");
    }

    #[test]
    fn tareas_con_ventanas_y_escritorios_en_pantallas_pequenas() {
        use windows::Win32::System::WinRT::*;
        let opciones = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _cola = unsafe { CreateDispatcherQueueController(opciones) }.unwrap();
        let gfx = smooth_compose::Gfx::new().unwrap();
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "es", accent: None };
        let mut st = State::new(Default::default(), look);
        let escritorios = (0..9).map(|i| smooth_platform::escritorios::Escritorio { id: [i; 16], nombre: format!("Escritorio {i}"), activo: i == 4 }).collect();
        st.tareas = Some(VistaTareas { escritorios, foco: None });
        for (w, h, cantidad, foco) in [(540.0, 960.0, 0, Some(9)), (800.0, 600.0, 4, Some(8)), (1920.0, 1080.0, 10, None)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            st.tareas.as_mut().unwrap().foco = foco;
            st.switch = (1..=cantidad).collect();
            st.wins =
                st.switch.iter().map(|&hwnd| smooth_platform::wins::Win { hwnd, title: "Prueba".into(), aumid: String::new(), exe: String::new(), pid: 1, minimized: false, monitor: 0 }).collect();
            let (ancho, alto) = size(&st, ctx);
            assert!(ancho <= w && alto <= h);
            gfx.offscreen(ancho.ceil() as u32, alto.ceil() as u32, 1.0, |p| {
                let mut ui = Ui::new(p, &st, ctx);
                draw(&mut ui);
                assert_eq!(ui.out.thumbs.len(), st.switch.len());
                assert!(ui.out.ring.is_some());
                let botones = &ui.out.spots;
                assert!(botones.iter().any(|b| matches!(b.act, Act::Escritorio(None))));
                if foco == Some(9) {
                    assert!(botones.iter().any(|b| matches!(b.act, Act::EnfocarEscritorio(_))));
                    assert!(botones.iter().any(|b| b.role == Role::Radio(true) && matches!(b.act, Act::Close)));
                } else {
                    assert!(botones.iter().any(|b| matches!(b.act, Act::Escritorio(Some(_)))));
                }
                assert!(botones.iter().all(|b| b.r.x >= 0.0 && b.r.y >= 0.0 && b.r.right() <= ancho && b.r.bottom() <= alto));
                assert!(botones.iter().take(st.switch.len()).all(|b| matches!(b.act, Act::Window(_))));
            })
            .unwrap();
        }
    }

    #[test]
    fn any_number_of_windows_fits_the_screen() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (1080.0, 1920.0), (2560.0, 1440.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            for n in 1..60 {
                let (cols, tw, th) = grid(n, ctx);
                assert!(cols as f32 * tw + 2.0 * PAD <= w && n.div_ceil(cols) as f32 * th + 2.0 * PAD <= h * 0.8, "{n} on {w}x{h}");
                assert!(tw > 40.0, "{n} on {w}x{h}: {tw}");
            }
        }
    }

    #[test]
    fn a_short_last_row_stands_in_the_middle() {
        let cells = |n, cols| (0..n).map(|i| cell(i, n, cols)).collect::<Vec<_>>();
        assert_eq!(cells(5, 3), [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.5, 1.0), (1.5, 1.0)]);
        assert_eq!(cells(4, 2), [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        assert_eq!(cells(1, 1), [(0.0, 0.0)]);
    }

    #[test]
    fn nine_windows_use_two_centered_rows_on_landscape_screens() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (2560.0, 1440.0), (3840.0, 2160.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            assert_eq!(grid(8, ctx).0, 4);
            let (cols, tw, th) = grid(9, ctx);
            assert_eq!(cols, 5);
            assert_eq!(cell(5, 9, cols), (0.5, 1.0));
            assert_eq!(cell(8, 9, cols), (3.5, 1.0));
            assert!(cols as f32 * tw + 2.0 * PAD <= w * 0.86 + 0.01);
            assert!(2.0 * th + 2.0 * PAD <= h * 0.74 + 0.01);
            assert_eq!(grid(10, ctx).0, 5);
        }
    }

    #[test]
    fn wide_rather_than_tall() {
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let cols = |n| grid(n, ctx).0;
        assert_eq!((cols(1), cols(2), cols(3), cols(4)), (1, 2, 3, 2));
        assert_eq!((cols(5), cols(6), cols(7), cols(8), cols(9)), (3, 3, 4, 4, 5));
    }
}
