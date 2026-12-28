//! Lectura de la cuota del plan, independiente de los chats abiertos.
use super::codex_local;
use smooth_core::usage::{self, Plan};
use smooth_platform::util::{now, thread};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Management::Deployment::PackageManager;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

#[derive(Default)]
struct Lectura {
    ingreso: Option<i64>,
    intento: Option<Instant>,
    plan: Option<Plan>,
}

impl Lectura {
    fn actualizar(&mut self, ingreso: i64, local: Option<Plan>, directa: bool, consultar: impl FnOnce() -> Option<Plan>) -> Option<Plan> {
        if self.ingreso != Some(ingreso) {
            *self = Self { ingreso: Some(ingreso), ..Self::default() };
        }
        if directa && self.intento.is_none_or(|t| t.elapsed() >= Duration::from_secs(300)) {
            self.intento = Some(Instant::now());
            if let Some(plan) = consultar() {
                self.plan = Some(plan);
            }
        }
        if let Some(plan) = local {
            if self.plan.as_ref().is_none_or(|anterior| plan.seen > anterior.seen) {
                self.plan = Some(plan);
            }
        }
        self.plan.clone()
    }
}

pub(super) fn leer(home: &Path, ingreso: Option<i64>, directa: bool) -> Option<Plan> {
    static ULTIMA: Mutex<Lectura> = Mutex::new(Lectura { ingreso: None, intento: None, plan: None });
    let local = codex_local(home, ingreso);
    let mut ultima = ULTIMA.lock().ok()?;
    let Some(inicio) = ingreso else {
        *ultima = Lectura::default();
        return local;
    };
    ultima.actualizar(inicio, local, directa, consultar)
}

fn consultar() -> Option<Plan> {
    // Usar el paquete de Windows del usuario, sin leer credenciales ni ejecutar comandos del PATH.
    let paquetes = PackageManager::new().ok()?.FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from("OpenAI.Codex_2p2nqsd0c76g0")).ok()?;
    let ruta = paquetes.First().ok()?.Current().ok()?.InstalledPath().ok()?;
    let exe = PathBuf::from(ruta.to_string_lossy()).join(r"app\resources\codex.exe");
    let mut proceso =
        Command::new(exe).args(["app-server", "--listen", "stdio://"]).creation_flags(CREATE_NO_WINDOW.0).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let (tx, rx) = mpsc::channel();
    let entrada = proceso.stdin.take();
    let salida = proceso.stdout.take();
    thread("cuota-codex", move || {
        if let (Some(entrada), Some(salida)) = (entrada, salida) {
            let _ = tx.send(intercambiar(entrada, BufReader::new(salida)));
        }
    });
    let plan = rx.recv_timeout(Duration::from_secs(15)).ok().flatten();
    let _ = proceso.kill();
    let _ = proceso.wait();
    plan
}

fn intercambiar(mut entrada: impl Write, salida: impl BufRead) -> Option<Plan> {
    let inicio = serde_json::json!({"id":1, "method":"initialize", "params":{"clientInfo":{"name":"smooth_german", "version":env!("CARGO_PKG_VERSION")}}});
    writeln!(entrada, "{inicio}").ok()?;
    for linea in salida.lines().map_while(Result::ok) {
        let mensaje: serde_json::Value = serde_json::from_str(&linea).ok()?;
        match mensaje["id"].as_u64() {
            Some(1) => {
                mensaje.get("result")?;
                writeln!(entrada, r#"{{"method":"initialized","params":{{}}}}"#).ok()?;
                writeln!(entrada, r#"{{"id":2,"method":"account/rateLimits/read","params":{{}}}}"#).ok()?;
            }
            Some(2) => return usage::respuesta_codex(mensaje.get("result")?, now()),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn mover_el_unico_chat_al_archivo_conserva_la_cuota() {
        let home = std::env::temp_dir().join(format!("smooth-cuota-{}", std::process::id()));
        let dia = home.join("sessions/2026/12/28");
        let archivo = home.join("archived_sessions");
        std::fs::create_dir_all(&dia).unwrap();
        std::fs::create_dir_all(&archivo).unwrap();
        let chat = dia.join("prueba.jsonl");
        let destino = archivo.join("prueba.jsonl");
        std::fs::write(&chat, r#"{"timestamp":200,"payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":7}}}}"#).unwrap();
        let antes = codex_local(&home, Some(100)).unwrap();
        std::fs::rename(chat, &destino).unwrap();
        assert_eq!(codex_local(&home, Some(100)), Some(antes));
        assert_eq!(codex_local(&home, Some(201)), None);
        std::fs::remove_file(destino).unwrap();
        for ruta in [dia.as_path(), &home.join("sessions/2026/12"), &home.join("sessions/2026"), &home.join("sessions"), &archivo, &home] {
            let _ = std::fs::remove_dir(ruta);
        }
    }

    #[test]
    fn archivar_y_cambiar_de_cuenta() {
        let mut ultima = Lectura::default();
        let plan = |seen| Some(Plan { seen, ..Plan::default() });
        assert_eq!(ultima.actualizar(10, None, true, || plan(20)), plan(20));
        assert_eq!(ultima.actualizar(10, plan(19), true, || panic!()), plan(20));
        assert_eq!(ultima.actualizar(10, plan(24), true, || panic!()), plan(24));
        ultima.intento = None;
        assert_eq!(ultima.actualizar(10, None, true, || None), plan(24));
        assert_eq!(ultima.actualizar(30, None, false, || panic!()), None);
    }

    #[test]
    fn consulta_sin_conversaciones_y_con_notificaciones_intermedias() {
        let datos = br#"{"id":1,"result":{}}
{"method":"aviso"}
{"id":2,"result":{"rateLimits":{"primary":{"usedPercent":7,"windowDurationMins":10080}}}}"#;
        let mut peticiones = vec![];
        let plan = intercambiar(&mut peticiones, &datos[..]).unwrap();
        assert_eq!(plan.windows[0].used, 7.0);
        assert!(String::from_utf8(peticiones).unwrap().contains("account/rateLimits/read"));
        assert!(intercambiar(Vec::new(), &br#"{"id":1,"error":{}}"#[..]).is_none());
    }
}
