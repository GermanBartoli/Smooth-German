# Mejoras propias de Smooth-German

Este inventario describe lo que Germán quiere conservar al incorporar cambios de [Smooth](https://github.com/fursonek/smooth). Las [reglas de integración](AGENTS.md) indican cómo comprobarlo. Si dos cambios históricos se contradicen, prevalece el comportamiento vigente de esta página.

La primera revisión cubre los 17 commits propios entre [Smooth 0.6.0](https://github.com/fursonek/smooth/commit/f8599a83c7216d11eca02cb884f4af203839281f) y [Smooth-German 0.6.12](https://github.com/GermanBartoli/Smooth-German/releases/tag/v0.6.12). Los números de versión de ambos proyectos avanzan por separado. La siguiente integración incorpora [Smooth 0.7.1](https://github.com/fursonek/smooth/releases/tag/v0.7.1).

## Cómo se actualiza

1. **El autor publica una versión estable.** El [flujo de publicación](.github/workflows/release.yml) consulta la última estable todos los días a las 10:24 UTC, también bajo demanda desde GitHub Actions. Compara el commit con la historia de nuestro repositorio. Una rama de desarrollo o una versión preliminar no inicia la integración.
2. **Smooth-German integra y comprueba.** El flujo trabaja en una copia aislada. Si la etiqueta ya está ocupada, busca otra disponible. Un conflicto de Git o un cambio automático en los flujos o en los documentos de protección exige revisión. Solo se publica el commit probado, con el ejecutable y su SHA-256.
3. **La PC instala la versión elegida.** En **Configuración → Acerca de**, usá **Comprobar de nuevo → Ver qué hay de nuevo → Actualizar ahora**. La comprobación periódica avisa cuando hay novedades. La instalación requiere elegirla. Cada equipo recibe el ejecutable de su arquitectura, x64 o ARM64. El botón descarga la última versión estable de [Smooth-German](https://github.com/GermanBartoli/Smooth-German/releases/latest) si es más nueva. La integración del código original ocurre en GitHub.

### Cómo saber si hay cambios pendientes

| Qué querés comprobar | Dónde mirarlo | Cómo interpretarlo |
| --- | --- | --- |
| Trabajo en curso del autor | [Propuestas abiertas](https://github.com/fursonek/smooth/pulls) y [commits de main](https://github.com/fursonek/smooth/commits/main/) | Una propuesta en borrador puede contener cambios que todavía no llegaron a la rama principal. |
| Nueva versión del autor | [Última versión estable original](https://github.com/fursonek/smooth/releases/latest) | Confirmar que la etiqueta esté integrada por su commit. Comparar solo los números de ambos proyectos puede dar una respuesta equivocada. |
| Resultado de la integración | [Ejecuciones de publicación](https://github.com/GermanBartoli/Smooth-German/actions/workflows/release.yml) | Revisar la última ejecución programada y su registro. Puede terminar bien sin publicar si la versión ya estaba integrada. Si falla, revisar los conflictos y las pruebas. |
| Versión que podés instalar | [Última versión de Smooth-German](https://github.com/GermanBartoli/Smooth-German/releases/latest) y **Configuración → Acerca de** | Comparar la versión publicada con la de la PC. Si hay una más nueva, revisar las notas antes de actualizar. |

Para listar los commits de la rama principal del autor que faltan en tu copia, ejecutá `git fetch --no-tags upstream` y luego `git log --oneline HEAD..upstream/main`. Si el listado está vacío, ya tenés todos los commits de esa rama. Para revisar una propuesta por separado, sustituí `upstream/main` por su referencia remota verificada.

## Qué conservar y cómo comprobarlo

### Inicio y teclado

- **Dos modos de Inicio.** En **Configuración → Atajos**, la opción de Inicio externo viene activada en una instalación nueva. Win, Ctrl+Esc y el botón Inicio abren el menú registrado en Windows, incluido Start11 si está configurado. Win+S mantiene la búsqueda de Smooth. Al desactivar el Inicio externo, se usa el de Smooth. Conservar la elección guardada al actualizar.
- **Distribución local.** Con un `inicio.json` válido, mostrar los accesos en sus posiciones, con sus huecos, carpetas, iconos y fondo opcional `inicio-fondo.png`. Admitir hijos con nombres repetidos y destinos distintos. Centrar y ajustar el menú a la pantalla sin deformarlo. Esc vuelve desde una carpeta. Conservar la segunda página de aplicaciones y anclajes, la búsqueda de accesos y el menú habitual cuando falta el diseño o es inválido.
- **Después de Win+L.** Al desbloquear, la primera pulsación de cualquiera de las dos teclas Windows debe abrir el Inicio elegido. Probar sin pulsar otra tecla antes.
- **Argus y otras aplicaciones elevadas.** Con Inicio propio, dar foco a Argus y pulsar Win. Si Windows muestra su menú, cerrarlo antes de dar el teclado a Smooth. Debe quedar un único Inicio activo, listo para escribir. Esc vuelve a Argus. La búsqueda independiente de Windows, el Inicio externo y el modo de prueba se respetan. Puede verse brevemente el menú nativo durante el cambio.

Desde 0.7.1, la opción de Inicio externo sigue en Atajos y usa la preferencia guardada. La [detección del Inicio nativo](crates/shell/src/start.rs) combina la visibilidad de Windows con la comprobación de la ventana en primer plano. Verificar que Win+S conserve el buscador elegido.

Revisar [atajos](crates/platform/src/keys.rs), [detección de ventanas](crates/platform/src/wins.rs), [sesión](crates/shell/src/win.rs), [foco](crates/shell/src/app.rs), [distribución](crates/core/src/inicio.rs), [menú](crates/shell/src/views/inicio.rs) y [búsqueda](crates/shell/src/search.rs).

### Barra, campana y notificaciones

- **Borde inferior.** Con ocultación automática, llevar el puntero al borde y pulsar Inicio o una aplicación sin subir el mouse. Probar también durante la aparición de la barra, entre iconos y con distintas escalas de pantalla.
- **Distribución.** Al poner el reloj al final o antes de Mostrar escritorio, agrupar a la derecha clima, conexión, sonido, hora y campana. Las aplicaciones quedan centradas respecto de la pantalla cuando hay lugar. El saludo puede quedar a la izquierda y Codex a la derecha. Comprobar que los controles sigan accesibles con poco ancho y paneles abiertos.
- **Avisos nuevos.** La campana queda centrada verticalmente con un solo trazo. Su contorno se ilumina suavemente si hay avisos nuevos, en tema claro y oscuro. El punto de color de la versión 0.6.4 fue retirado.
- **Apertura y lectura.** El clic en la campana y Win+N abren Notificaciones sobre el botón en el monitor correspondiente. Al ver la lista se apaga el indicador y se conservan los mensajes y el total. Al reiniciar se recuerdan los avisos vistos por identificador y fecha, sin guardar su texto en `avisos-vistos.json`. Un aviso nuevo enciende la campana otra vez. Respetar No molestar, incluidos los avisos de códigos, y mantener separados los controles de reloj y música.

Al abrir una configuración 0.6 con música, aplicaciones, Codex, bandeja, reloj y Mostrar escritorio, comprobar que las aplicaciones queden en el centro y el reloj y la campana a la derecha, aunque el botón de escritorio pase a la zona derecha. Probar además las tres zonas configurables de 0.7, la barra vertical y la distancia al borde sin ocultación.

Revisar [distribución de la barra](crates/shell/src/layout.rs), [zonas de clic y paneles](crates/shell/src/overlay.rs), [campana](crates/shell/src/views/bar.rs), [estado](crates/shell/src/state.rs) y [limpieza de datos](crates/core/src/store.rs).

### Ventanas y escritorios

- **Alt+Tab.** Tab y Mayús+Tab recorren las ventanas. Mover el mouse no cambia la selección del teclado. Desde 0.7.1, elegir solo con clic viene activado y se puede cambiar expresamente en las opciones de Alt+Tab. Soltar Alt activa la miniatura resaltada. Un clic elige otra. Verificar el marco, las ventanas minimizadas y el filtrado.
- **Win+D seguido de Alt+Tab.** Anotar el orden de todas las ventanas antes de mostrar el escritorio. Desde el escritorio queda seleccionada la primera, que era la última activa. La pulsación rápida vuelve a ella. El resto conserva su orden de uso aunque Windows reordene las ventanas minimizadas. Desde una aplicación, Alt+Tab elige la anterior. Verificar también aperturas y cierres de ventanas.
- **Win+Tab.** La vista propia queda abierta al soltar Windows. Se puede buscar entre las ventanas del escritorio actual. Tab y Mayús+Tab recorren la lista circularmente, incluso manteniendo Win. Esc o un segundo Win+Tab cierran la vista. El interruptor de Win+Tab es independiente del de Alt+Tab y permite devolver la vista a Windows.
- **Escritorios virtuales.** F6 alterna entre ventanas y escritorios. Las flechas mueven el foco y Enter confirma. Permitir cambiar de escritorio o crear uno con el teclado y el mouse. Conservar nombres, selección accesible, aviso de error si Windows no completa la acción y controles visibles con pocos píxeles, muchos escritorios o ninguna ventana.

Revisar [entrada](crates/shell/src/input.rs), [orden de uso](crates/shell/src/app.rs), [selector](crates/shell/src/views/switcher.rs), [escritorios](crates/platform/src/escritorios.rs), [accesibilidad](crates/shell/src/uia.rs) y [preferencias](crates/core/src/config.rs).

### Calendario y agenda

Las flechas cambian de semana o mes sin poner en azul otra fecha. Probar el paso del 28 de diciembre al 4 de enero. **Hoy** y el clic en una fecha mantienen el resaltado correspondiente. La agenda identifica la fecha y la selección accesible coincide con la visual.

Revisar [estado del calendario](crates/shell/src/state.rs), [acciones](crates/shell/src/acts.rs) y [agenda](crates/shell/src/views/home.rs).

### Límites de IA y Codex

- Con Codex habilitado, una sesión local y Límites de IA en la barra, consultar la cuota mediante la aplicación de Codex para Windows cada cinco minutos como máximo, salvo que la cuenta esté oculta. Usar `account/rateLimits/read` y distinguir el plan de los límites de modelos específicos.
- Entre consultas aprovechar la lectura más reciente de los chats activos y archivados. Archivar el último chat debe conservar el porcentaje. Si la consulta falla, usar el último dato válido de la misma sesión. Descartar el anterior al cambiar de cuenta.
- Comprobar un plan con solo cuota semanal y otro con dos períodos. Verificar porcentaje usado o restante, duración y reinicio. Usar muestras ficticias en pruebas. Nunca publicar chats, datos de sesión ni credenciales.

En 0.7.1 la aplicación de Windows y la opción de línea de comandos comparten el [diálogo con Codex](crates/shell/src/ask.rs). Dejar desactivada la opción de línea de comandos para usar la aplicación como hasta 0.6.13. Comprobar que ocultar la cuenta impida ambas consultas.

Revisar [lectura directa](crates/shell/src/jobs/codex.rs), [archivos locales](crates/shell/src/jobs.rs), [interpretación de la cuota](crates/core/src/usage.rs) y [ajustes](crates/shell/src/views/settings.rs).

### Identidad, instalación y publicación

- Mantener `Smooth-German` en el producto, la salida de `smooth.exe --version`, la instalación, los accesos directos y la desinstalación. Conservar los datos en `%LOCALAPPDATA%\Smooth-German`, separados de Smooth. Verificar que la configuración, el diseño y el inicio automático se mantengan tras actualizar.
- El actualizador acepta ejecutables del repositorio `GermanBartoli/Smooth-German`. Verifica origen, tamaño, SHA-256 e identidad de la versión antes del reemplazo. Conservar la recuperación de la copia previa si falla el arranque.
- Mantener la compilación y las pruebas en Windows, la ejecución manual de los flujos, el control de etiquetas coincidentes y la publicación del ejecutable verificado. Desde 0.6.13, el flujo de publicación también exige que pasen las pruebas enumeradas abajo.

Revisar [identidad](crates/core/src/lib.rs), [instalación](crates/shell/src/install.rs), [origen de descargas](crates/core/src/release.rs), [actualizador](crates/shell/src/update.rs), [integración continua](.github/workflows/ci.yml) y [publicación](.github/workflows/release.yml).

## Pruebas que deben pasar antes de publicar

El flujo lee la primera columna de esta tabla y exige que cada prueba figure como aprobada. Una prueba ausente, ignorada o fallida detiene la publicación. Al renombrarla, actualizar el identificador junto con el código. Los casos de foco, permisos, teclado físico y aspecto visual también requieren las comprobaciones manuales indicadas arriba.

| Prueba de Rust | Área |
| --- | --- |
| `keys::tests::inicio_externo_delega_el_menu_y_conserva_los_atajos` | Inicio externo y menú propio |
| `inicio::pruebas::conserva_los_huecos_y_los_hijos_con_nombres_repetidos` | Inicio externo y menú propio |
| `views::inicio::pruebas::inicio_centrado_sobre_la_barra_y_busqueda_original` | Inicio externo y menú propio |
| `keys::tests::primera_pulsacion_de_windows_despues_de_bloquear` | Inicio externo y menú propio |
| `wins::tests::distingue_inicio_de_una_busqueda_independiente` | Inicio externo y menú propio |
| `layout::tests::conserva_la_barra_de_06_al_actualizar` | Migración del diseño, Inicio, Alt+Tab y cuota de Codex |
| `layout::tests::barra_oculta_llega_al_ultimo_pixel_al_aparecer` | Barra y avisos |
| `overlay::tests::clic_en_el_borde_cubre_inicio_las_apps_y_sus_separaciones` | Barra y avisos |
| `layout::tests::aplicaciones_centradas_y_reloj_junto_al_escritorio` | Barra y avisos |
| `layout::tests::el_reloj_respeta_el_espacio_disponible` | Barra y avisos |
| `overlay::tests::los_avisos_se_abren_sobre_la_campana_aunque_se_mueva_la_barra` | Barra y avisos |
| `state::tests::abrir_apaga_la_campana_sin_borrar_y_un_aviso_nuevo_la_enciende` | Barra y avisos |
| `views::bar::tests::campana_solo_destaca_los_avisos_disponibles` | Barra y avisos |
| `views::switcher::tests::minimized_windows_have_a_picture_too` | Alt+Tab y Win+D |
| `app::tests::mostrar_el_escritorio_conserva_el_orden_de_todas_las_ventanas` | Alt+Tab y Win+D |
| `input::tests::desde_el_escritorio_alt_tab_elige_la_primera_ventana` | Alt+Tab y Win+D |
| `config::tests::win_tab_se_configura_por_separado` | Win+Tab y escritorios |
| `keys::tests::win_tab_abre_una_vez_y_no_elige_al_soltar` | Win+Tab y escritorios |
| `keys::tests::tab_repetido_con_win_avanza_y_mayus_retrocede` | Win+Tab y escritorios |
| `keys::tests::win_tab_respeta_windows_y_los_modificadores` | Win+Tab y escritorios |
| `escritorios::tests::nombres_con_guid_de_windows` | Win+Tab y escritorios |
| `escritorios::tests::cambia_en_orden_y_respeta_el_escritorio_actual` | Win+Tab y escritorios |
| `views::switcher::tests::tareas_con_ventanas_y_escritorios_en_pantallas_pequenas` | Win+Tab y escritorios |
| `state::tests::navegar_no_selecciona_el_mismo_dia_de_otra_semana_o_mes` | Calendario |
| `usage::tests::consulta_codex_sin_chats_activos` | Codex |
| `jobs::codex::pruebas::mover_el_unico_chat_al_archivo_conserva_la_cuota` | Codex |
| `jobs::codex::pruebas::archivar_y_cambiar_de_cuenta` | Codex |
| `jobs::codex::pruebas::consulta_sin_conversaciones_y_con_notificaciones_intermedias` | Codex |
| `release::tests::a_release` | Actualizador |
| `release::tests::not_a_release` | Actualizador |
| `update::tests::a_wrong_file_changes_nothing` | Actualizador |

## Historial propio

Cada fila enlaza el cambio que introdujo o refinó la función. La versión indica la primera publicación que lo incluyó.

| Versión | Commit | Cambio |
| --- | --- | --- |
| 0.6.0 | [`b315a5f`](https://github.com/GermanBartoli/Smooth-German/commit/b315a5fe14aaf10b17fe81c12cb8bebd23817796) | Inicio externo, identidad, instalación y actualizador del fork |
| 0.6.0 | [`625f857`](https://github.com/GermanBartoli/Smooth-German/commit/625f857048c6d4c4db8e8d845e463b0c0f1ca37d) | Verificación del nombre y la versión del ejecutable en Windows |
| 0.6.0 | [`31b3d1d`](https://github.com/GermanBartoli/Smooth-German/commit/31b3d1d7be6bfe7d030a5f93c872198b15d201db) | Integración diaria de versiones estables, pruebas y publicación |
| 0.6.1 | [`d7ad1df`](https://github.com/GermanBartoli/Smooth-German/commit/d7ad1dfe818c183ff65a6f353a7c18f04b9041b8) | Selección por teclado en Alt+Tab, clic en miniaturas y etiquetas coincidentes |
| 0.6.2 | [`0e2fd75`](https://github.com/GermanBartoli/Smooth-German/commit/0e2fd755928588521f1a8964b2398c7aa410e998) | Barra inferior accesible hasta el último píxel |
| 0.6.3 | [`fdcd1e8`](https://github.com/GermanBartoli/Smooth-German/commit/fdcd1e8f46d1a3d15b4024bb3feb374baaf7072c) | Inicio local con carpetas, fondo, búsqueda y primera campana |
| 0.6.4 | [`d0a1dc8`](https://github.com/GermanBartoli/Smooth-German/commit/d0a1dc88e0f776e37518d40719f9f8b46e52b3ed) | Panel sobre la campana, Win+N y punto de color temporal |
| 0.6.5 | [`9cf220b`](https://github.com/GermanBartoli/Smooth-German/commit/9cf220b7a32545ec2ba7e89c6391c50f73b69852) | Avisos vistos sin borrar mensajes y retiro del punto de color |
| 0.6.6 | [`7f538a9`](https://github.com/GermanBartoli/Smooth-German/commit/7f538a9aab3f222d699a170ff29c235fde642f99) | Aplicaciones centradas, reloj a la derecha y campana más suave |
| 0.6.6 | [`3bb0d61`](https://github.com/GermanBartoli/Smooth-German/commit/3bb0d6134eebb989df0f29173d6032e653bc85c1) | Centrado vertical definitivo de la campana con un solo trazo |
| 0.6.7 | [`91dbf1c`](https://github.com/GermanBartoli/Smooth-German/commit/91dbf1c2c4b6fb66c1d307b0d007ec6cab1d6250) | Primera pulsación de Windows después de Win+L |
| 0.6.8 | [`ff48889`](https://github.com/GermanBartoli/Smooth-German/commit/ff48889c3e7e0121008edc287a3fec1aacd945b3) | Vista de tareas propia, búsqueda y escritorios virtuales |
| 0.6.9 | [`e6394f8`](https://github.com/GermanBartoli/Smooth-German/commit/e6394f89c5024c71284c5ea096a9f661db3b8420) | Recorrido circular con Tab y Mayús+Tab, F6 para escritorios |
| 0.6.10 | [`9f4b1ad`](https://github.com/GermanBartoli/Smooth-German/commit/9f4b1ad5b52c3d78acfe49dbc3c01733619ee620) | Navegación del calendario independiente de la selección |
| 0.6.11 | [`9b876c3`](https://github.com/GermanBartoli/Smooth-German/commit/9b876c3b8dd48cb760bf2ff650799fe48853b6e5) | Orden de uso tras Win+D y cuota de Codex independiente de chats abiertos |
| 0.6.11 | [`3fd5d70`](https://github.com/GermanBartoli/Smooth-German/commit/3fd5d704d833a7cf7e04bbc100c8fb238f0b3097) | Detección de Inicio nativo desde aplicaciones elevadas |
| 0.6.12 | [`df28dc0`](https://github.com/GermanBartoli/Smooth-German/commit/df28dc008e9939e87a4866027a1c0dc050eaba2e) | Cierre efectivo de Inicio nativo y devolución del foco a la aplicación |
| 0.6.13 | [`9ae60c7`](https://github.com/GermanBartoli/Smooth-German/commit/9ae60c729946417fc78788b040823e646964da88) | Inventario, reglas del repositorio y comprobación de las pruebas propias en cada publicación. |
| 0.7.1 | [Publicación](https://github.com/GermanBartoli/Smooth-German/releases/tag/v0.7.1) | Integración de las versiones 0.7.0 y 0.7.1, conservación del diseño de la barra y las preferencias de Inicio, notificaciones, calendario, ventanas y Codex. |
