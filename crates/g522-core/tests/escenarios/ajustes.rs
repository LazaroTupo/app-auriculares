//! Pasos de FT-03 · Ajustes de los auriculares.

use cucumber::{given, then, when};
use g522_core::ajustes::Estado;
use g522_core::ecualizador::{con_banda, curva_de};
use g522_core::settings::{Clave, Setting, preset_por_nombre};

use crate::falso::muestra;
use crate::{CarpetaTemporal, Mundo};

// US-08 · Elegir un preset del ecualizador

#[given("los G522 están conectados y la ventana de ajustes está abierta")]
fn conectados_con_la_ventana_abierta(m: &mut Mundo) {
    // Lo que responden los G522 reales al recibir un preset.
    m.falso
        .responder_json(&muestra("g522-preset-aplicar"), true);
}

#[when(regex = r"^elijo el preset (.+)$")]
fn elijo_el_preset(m: &mut Mundo, nombre: String) {
    let preset = preset_por_nombre(&nombre).expect("el preset existe en los G522");
    if m.falso.sin_respuestas() {
        // Lo que responden los G522 reales al recibir un preset.
        m.falso
            .responder_json(&muestra("g522-preset-aplicar"), true);
    }
    m.aplicar(Setting::EqualizerPreset(preset));
}

/// Las opciones de headsetcontrol que tiene que recibir cada ajuste, escritas aquí a mano para
/// no comprobar `Setting::args` consigo mismo.
pub(crate) fn opciones_esperadas(ajuste: Setting) -> Vec<String> {
    let (opcion, valor) = match ajuste {
        Setting::EqualizerPreset(n) => ("-p", n.to_string()),
        // El auricular guarda 10 pasos; headsetcontrol los recibe en la escala 0–128.
        Setting::Sidetone(n) => ("-s", (f32::from(n) * 128.0 / 9.0).round().to_string()),
        Setting::InactiveTime(minutos) => ("-i", minutos.to_string()),
        Setting::Lights(on) => ("-l", u8::from(on).to_string()),
        Setting::VoicePrompts(on) => ("-v", u8::from(on).to_string()),
        Setting::MicMuteLed(on) => ("--microphone-mute-led-brightness", u8::from(on).to_string()),
        Setting::EqualizerCurve(_) | Setting::EqualizerParametric(_) => {
            unreachable!("las curvas y el paramétrico se comprueban filtro a filtro")
        }
    };
    vec![opcion.to_string(), valor]
}

#[then(regex = r"^headsetcontrol recibe el (?:preset|sidetone) correspondiente$")]
fn recibe_lo_elegido(m: &mut Mundo) {
    let elegido = m.elegido.expect("antes hay que elegir algo");
    let esperadas = opciones_esperadas(elegido);
    let llamadas = m.falso.llamadas();
    let ultima = llamadas.last().expect("headsetcontrol no recibió nada");
    assert!(
        ultima.windows(2).any(|w| w == esperadas),
        "esperaba {esperadas:?} en {ultima:?}"
    );
}

#[then(regex = r"^el ecualizador se muestra con (.+) aplicado$")]
fn ecualizador_aplicado(m: &mut Mundo, nombre: String) {
    let preset = preset_por_nombre(&nombre).expect("el preset existe en los G522");
    let ajustes = m.coordinador().ajustes();
    assert_eq!(
        ajustes.valor(Clave::Ecualizador),
        Some(Setting::EqualizerPreset(preset))
    );
    assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Aplicado);
}

// US-09 · Ajustar la curva y guardar curvas propias

/// "+3" o "-1,5" → dB.
fn db(texto: &str) -> f32 {
    texto
        .replace(',', ".")
        .trim_start_matches('+')
        .parse()
        .expect("un número de dB")
}

#[when(regex = r"^subo la banda (\d+) a ([+-]?[\d,]+) dB y suelto el control$")]
fn subo_la_banda(m: &mut Mundo, banda: usize, valor: String) {
    // Lo que responden los G522 reales al recibir una curva.
    m.falso.responder_json(&muestra("g522-curva-aplicar"), true);
    let actual = m.coordinador().ajustes().valor(Clave::Ecualizador);
    let curva = con_banda(curva_de(actual), banda - 1, db(&valor));
    m.aplicar(Setting::EqualizerCurve(curva));
}

#[then(regex = r"^headsetcontrol recibe la curva con ([+-]?[\d,]+) en la primera banda$")]
fn recibe_la_curva(m: &mut Mundo, valor: String) {
    let llamadas = m.falso.llamadas();
    let ultima = llamadas.last().expect("headsetcontrol no recibió nada");
    let posicion = ultima
        .iter()
        .position(|a| a == "-e")
        .expect("headsetcontrol no recibió una curva");
    let primera: f32 = ultima[posicion + 1]
        .split(',')
        .next()
        .and_then(|v| v.parse().ok())
        .expect("la curva empieza por un número");
    assert_eq!(primera, db(&valor), "{ultima:?}");
}

#[then("la curva se muestra aplicada")]
fn curva_aplicada(m: &mut Mundo) {
    let ajustes = m.coordinador().ajustes();
    assert!(matches!(
        ajustes.valor(Clave::Ecualizador),
        Some(Setting::EqualizerCurve(_))
    ));
    assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Aplicado);
}

#[given("la ventana de ajustes está abierta")]
fn ventana_abierta(_m: &mut Mundo) {}

#[when(regex = r"^intento llevar una banda por encima de ([+-]?[\d,]+) dB$")]
fn intento_pasar_del_limite(m: &mut Mundo, limite: String) {
    let actual = m.coordinador().ajustes().valor(Clave::Ecualizador);
    m.curva_editada = Some(con_banda(curva_de(actual), 0, db(&limite) + 1.0));
}

#[then(regex = r"^la banda se queda en ([+-]?[\d,]+) dB$")]
fn la_banda_se_queda(m: &mut Mundo, valor: String) {
    let curva = m.curva_editada.expect("antes hay que mover una banda");
    assert_eq!(curva[0], db(&valor));
}

#[given("he ajustado una curva a mano")]
fn ajustada_a_mano(m: &mut Mundo) {
    m.falso.responder_json(&muestra("g522-curva-aplicar"), true);
    m.aplicar(Setting::EqualizerCurve(con_banda([0.0; 10], 0, 3.0)));
}

// "la guardo" (una curva) o "lo guardo" (un ajuste paramétrico).
#[when(regex = r"^l[ao] guardo con el nombre (.+)$")]
fn la_guardo(m: &mut Mundo, nombre: String) {
    m.coordinador()
        .guardar_curva(&nombre)
        .expect("el nombre es válido");
    m.curva = Some(nombre);
}

#[then(regex = r"^(.+) aparece en la lista de curvas propias$")]
fn aparece_en_la_lista(m: &mut Mundo, nombre: String) {
    let ajustes = m.coordinador().ajustes();
    assert!(
        ajustes.curvas().nombres().contains(&nombre.as_str()),
        "{:?}",
        ajustes.curvas().nombres()
    );
}

#[given(regex = r"^existe la curva propia (.+)$")]
fn existe_la_curva(m: &mut Mundo, nombre: String) {
    m.coordinador()
        .guardar_curva(&nombre)
        .expect("el nombre es válido");
    m.curva = Some(nombre);
}

#[when("la borro")]
fn la_borro(m: &mut Mundo) {
    let nombre = m.curva.clone().expect("antes hay que nombrar una curva");
    m.coordinador().borrar_curva(&nombre);
}

#[then("deja de aparecer en la lista de curvas propias")]
fn deja_de_aparecer(m: &mut Mundo) {
    let nombre = m.curva.clone().expect("antes hay que nombrar una curva");
    let nombres = m.coordinador().ajustes().curvas().nombres().join(", ");
    assert!(!nombres.split(", ").any(|n| n == nombre), "{nombres}");
}

// US-10 · Ajustar el sidetone

/// Una consulta real de los G522 conectados, con el sidetone en el paso `paso` (0–9).
fn consulta_con_sidetone(paso: u8) -> String {
    muestra("g522-success-battery_available").replacen(
        "\"device_level\": 7",
        &format!("\"device_level\": {paso}"),
        1,
    )
}

#[given("los G522 están conectados con el sidetone apagado")]
fn conectados_sin_sidetone(m: &mut Mundo) {
    m.falso.responder_json(&consulta_con_sidetone(0), true);
    m.consultar_bateria();
}

#[when(regex = r"^elijo el nivel (\d) de 9$")]
fn elijo_el_nivel(m: &mut Mundo, nivel: u8) {
    // Lo que responden los G522 reales al recibir el sidetone.
    m.falso
        .responder_json(&muestra("g522-sidetone-aplicar"), true);
    m.aplicar(Setting::Sidetone(nivel));
}

#[then(regex = r"^el sidetone se muestra aplicado en el nivel (\d)$")]
fn sidetone_aplicado(m: &mut Mundo, nivel: u8) {
    let ajustes = m.coordinador().ajustes();
    assert_eq!(
        ajustes.valor(Clave::Sidetone),
        Some(Setting::Sidetone(nivel))
    );
    assert_eq!(ajustes.estado(Clave::Sidetone), Estado::Aplicado);
}

#[given(regex = r"^el sidetone de los G522 está en el nivel (\d)$")]
fn sidetone_en_el_nivel(m: &mut Mundo, nivel: u8) {
    m.falso.responder_json(&consulta_con_sidetone(nivel), true);
}

#[when("abro la ventana de ajustes con los auriculares conectados")]
fn abro_la_ventana(m: &mut Mundo) {
    // La ventana muestra lo que el coordinador apuntó en su última consulta.
    m.consultar_bateria();
}

#[then(regex = r"^el sidetone se muestra en el nivel (\d), leído de los auriculares$")]
fn sidetone_leido(m: &mut Mundo, nivel: u8) {
    let ajustes = m.coordinador().ajustes();
    assert_eq!(
        ajustes.valor(Clave::Sidetone),
        Some(Setting::Sidetone(nivel))
    );
    assert_eq!(ajustes.estado(Clave::Sidetone), Estado::Aplicado);
}

// US-11 · Apagado automático, luces, avisos de voz y LED

/// La respuesta de los G522 a una llamada que aplica estas capacidades: la respuesta real a un
/// preset, con sus `actions` cambiadas.
pub(crate) fn respuesta_con_exito(capacidades: &[&str]) -> String {
    let mut json: serde_json::Value =
        serde_json::from_str(&muestra("g522-preset-aplicar")).expect("la muestra es JSON");
    json["actions"] = capacidades
        .iter()
        .map(|c| {
            serde_json::json!({
                "capability": c,
                "device": "Logitech G522 LIGHTSPEED",
                "status": "success",
            })
        })
        .collect();
    json.to_string()
}

/// Elige un ajuste en la ventana. Si ningún paso anterior preparó otra respuesta, los G522
/// conectados lo aceptan.
pub(crate) fn elegir(m: &mut Mundo, ajuste: Setting) {
    if m.falso.sin_respuestas() {
        m.falso
            .responder_json(&respuesta_con_exito(&[ajuste.capability()]), true);
    }
    m.aplicar(ajuste);
}

/// Si alguna de las últimas `n` llamadas a headsetcontrol llevó estas opciones.
fn recibio(m: &Mundo, opciones: &[String], n: usize) -> bool {
    let llamadas = m.falso.llamadas();
    llamadas
        .iter()
        .rev()
        .take(n)
        .any(|l| l.windows(opciones.len()).any(|w| w == opciones))
}

#[when(regex = r"^fijo el apagado automático en (\d+) minutos$")]
fn fijo_el_apagado(m: &mut Mundo, minutos: u8) {
    elegir(m, Setting::InactiveTime(minutos));
}

#[then(regex = r"^headsetcontrol recibe un tiempo de inactividad de (\d+)$")]
fn recibe_inactividad(m: &mut Mundo, minutos: String) {
    assert!(
        recibio(m, &["-i".into(), minutos], 1),
        "{:?}",
        m.falso.llamadas()
    );
}

#[then("el ajuste se muestra aplicado")]
fn ajuste_aplicado(m: &mut Mundo) {
    let elegido = m.elegido.expect("antes hay que elegir algo");
    let ajustes = m.coordinador().ajustes();
    assert_eq!(ajustes.valor(elegido.clave()), Some(elegido));
    assert_eq!(ajustes.estado(elegido.clave()), Estado::Aplicado);
}

#[when("apago las luces")]
fn apago_las_luces(m: &mut Mundo) {
    elegir(m, Setting::Lights(false));
}

#[then("headsetcontrol recibe la orden de luces apagadas")]
fn recibe_luces_apagadas(m: &mut Mundo) {
    assert!(
        recibio(m, &["-l".into(), "0".into()], 1),
        "{:?}",
        m.falso.llamadas()
    );
}

#[when("desactivo los avisos de voz y enciendo el LED de silencio del micrófono")]
fn voz_y_led(m: &mut Mundo) {
    elegir(m, Setting::VoicePrompts(false));
    elegir(m, Setting::MicMuteLed(true));
}

#[then("headsetcontrol recibe los dos ajustes")]
fn recibe_los_dos(m: &mut Mundo) {
    let ultimos: Vec<Setting> = m.elegidos.iter().rev().take(2).copied().collect();
    for ajuste in ultimos {
        assert!(
            recibio(m, &opciones_esperadas(ajuste), 2),
            "{ajuste:?} en {:?}",
            m.falso.llamadas()
        );
    }
}

#[then("los dos se muestran aplicados")]
fn los_dos_aplicados(m: &mut Mundo) {
    let ultimos: Vec<Setting> = m.elegidos.iter().rev().take(2).copied().collect();
    let ajustes = m.coordinador().ajustes();
    for ajuste in ultimos {
        assert_eq!(ajustes.valor(ajuste.clave()), Some(ajuste));
        assert_eq!(ajustes.estado(ajuste.clave()), Estado::Aplicado);
    }
}

// US-12 · Ver qué está aplicado

#[given("los G522 están apagados")]
fn apagados(m: &mut Mundo) {
    // Lo que responde headsetcontrol con los G522 apagados: ninguna confirmación en `actions`.
    m.falso
        .responder_json(&muestra("g522-partial-battery_unavailable"), true);
}

#[then("el ajuste de luces se muestra pendiente")]
fn luces_pendientes(m: &mut Mundo) {
    let ajustes = m.coordinador().ajustes();
    assert_eq!(ajustes.valor(Clave::Luces), Some(Setting::Lights(false)));
    assert_eq!(ajustes.estado(Clave::Luces), Estado::Pendiente);
}

#[given("es la primera vez que se abre la aplicación")]
fn primera_vez(m: &mut Mundo) {
    m.carpeta = Some(CarpetaTemporal::nueva());
}

#[when("abro la ventana de ajustes")]
fn abro_la_ventana_de_ajustes(m: &mut Mundo) {
    m.coordinador();
}

#[then("todos los ajustes salvo el sidetone se muestran sin aplicar")]
fn todo_sin_aplicar(m: &mut Mundo) {
    let ajustes = m.coordinador().ajustes();
    for clave in [
        Clave::Ecualizador,
        Clave::ApagadoAutomatico,
        Clave::Luces,
        Clave::AvisosDeVoz,
        Clave::LedMicrofono,
    ] {
        assert_eq!(ajustes.estado(clave), Estado::SinAplicar, "{clave:?}");
    }
}

#[given("apliqué el preset Media y el apagado automático en 30 minutos")]
fn aplique_media_y_30(m: &mut Mundo) {
    m.carpeta = Some(CarpetaTemporal::nueva());
    let media = preset_por_nombre("Media").expect("el preset existe en los G522");
    elegir(m, Setting::EqualizerPreset(media));
    elegir(m, Setting::InactiveTime(30));
}

#[when("cierro la aplicación y la vuelvo a abrir")]
fn cierro_y_vuelvo_a_abrir(m: &mut Mundo) {
    m.reabrir();
}

#[then("la ventana muestra el preset Media y el apagado automático en 30 minutos")]
fn muestra_media_y_30(m: &mut Mundo) {
    let media = preset_por_nombre("Media").expect("el preset existe en los G522");
    let ajustes = m.coordinador().ajustes();
    assert_eq!(
        ajustes.valor(Clave::Ecualizador),
        Some(Setting::EqualizerPreset(media))
    );
    assert_eq!(
        ajustes.valor(Clave::ApagadoAutomatico),
        Some(Setting::InactiveTime(30))
    );
}
