//! Escritorios virtuales de Windows 11. Explorer conserva el orden y los nombres.
use crate::util::{reg_bytes, reg_text};
use std::time::Duration;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_D, VK_LEFT, VK_RIGHT};

const RUTA: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";
pub type Id = [u8; 16];

pub struct Escritorio {
    pub id: Id,
    pub nombre: String,
    pub activo: bool,
}

fn clave(id: Id) -> String {
    let mut bytes = id;
    bytes[..4].reverse();
    bytes[4..6].reverse();
    bytes[6..8].reverse();
    let s = format!("{:032X}", u128::from_be_bytes(bytes));
    format!("{{{}-{}-{}-{}-{}}}", &s[..8], &s[8..12], &s[12..16], &s[16..20], &s[20..])
}

fn actual() -> Option<Id> {
    reg_bytes(HKEY_CURRENT_USER, RUTA, "CurrentVirtualDesktop")?.try_into().ok()
}

fn orden() -> Vec<Id> {
    let datos = reg_bytes(HKEY_CURRENT_USER, RUTA, "VirtualDesktopIDs").unwrap_or_default();
    let (ids, resto) = datos.as_chunks::<16>();
    if resto.is_empty() {
        ids.to_vec()
    } else {
        vec![]
    }
}

pub fn listar() -> Vec<Escritorio> {
    let activo = actual();
    orden()
        .into_iter()
        .enumerate()
        .map(|(i, id)| {
            let ruta = format!(r"{RUTA}\Desktops\{}", clave(id));
            let nombre = reg_text(HKEY_CURRENT_USER, &ruta, "Name").filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("Escritorio {}", i + 1));
            Escritorio { id, nombre, activo: Some(id) == activo }
        })
        .collect()
}

/// Ejecutar fuera del hilo de la interfaz. Cada paso debe llegar al escritorio esperado.
pub fn activar(destino: Option<Id>) -> bool {
    let Some(id) = destino else { return crate::keys::atajo_escritorio(VK_D) };
    let lista = orden();
    recorrer(&lista, id, actual, |tecla, esperado| {
        if !crate::keys::atajo_escritorio(tecla) {
            return false;
        }
        (0..60).any(|_| {
            std::thread::sleep(Duration::from_millis(20));
            actual() == Some(esperado)
        })
    })
}

fn recorrer(lista: &[Id], destino: Id, leer: impl Fn() -> Option<Id>, mut avanzar: impl FnMut(VIRTUAL_KEY, Id) -> bool) -> bool {
    let indice = |id| lista.iter().position(|&otro| id == otro);
    let (Some(mut desde), Some(hasta)) = (leer().and_then(indice), indice(destino)) else { return false };
    while desde != hasta {
        if leer() != Some(lista[desde]) {
            return false;
        }
        let (tecla, siguiente) = if hasta > desde { (VK_RIGHT, desde + 1) } else { (VK_LEFT, desde - 1) };
        if !avanzar(tecla, lista[siguiente]) {
            return false;
        }
        desde = siguiente;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn nombres_con_guid_de_windows() {
        let id = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        assert_eq!(clave(id), "{04030201-0605-0807-090A-0B0C0D0E0F10}");
    }

    #[test]
    fn cambia_en_orden_y_respeta_el_escritorio_actual() {
        let lista = [[1; 16], [2; 16], [3; 16]];
        let activo = Cell::new(lista[0]);
        let mut pasos = vec![];
        for destino in [lista[2], lista[2], lista[1]] {
            assert!(recorrer(
                &lista,
                destino,
                || Some(activo.get()),
                |tecla, siguiente| {
                    pasos.push(tecla);
                    activo.set(siguiente);
                    true
                }
            ));
            assert_eq!(activo.get(), destino);
        }
        assert_eq!(pasos, [VK_RIGHT, VK_RIGHT, VK_LEFT]);
        assert!(!recorrer(&lista, [9; 16], || Some(activo.get()), |_, _| unreachable!()));
        assert!(!recorrer(&lista, lista[0], || None, |_, _| unreachable!()));
        assert!(!recorrer(&lista, lista[0], || Some(activo.get()), |_, _| false));
    }
}
